use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

const MAX_BUFFERED_SAMPLES: usize = 8192; // ~90ms stereo ceiling to prevent lag

/// Thread-safe (`Send + Sync`) handle for pushing audio samples from the worker thread.
#[derive(Clone)]
pub struct AudioProducer {
    beep_active: Arc<AtomicBool>,
    ring: Arc<Mutex<VecDeque<f32>>>,
    sample_rate: u32,
}

impl AudioProducer {
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn set_beep(&self, active: bool) {
        self.beep_active.store(active, Ordering::Relaxed);
    }

    pub fn push_samples(&self, samples: &[f32]) {
        if samples.is_empty() {
            return;
        }
        if let Ok(mut buf) = self.ring.lock() {
            if buf.len() + samples.len() > MAX_BUFFERED_SAMPLES {
                let overflow = (buf.len() + samples.len()) - MAX_BUFFERED_SAMPLES;
                let drain_len = overflow.min(buf.len());
                buf.drain(..drain_len);
            }
            buf.extend(samples.iter().copied());
        }
    }
}

pub struct AudioOut {
    _stream: Option<Stream>,
    beep_active: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
    volume_bits: Arc<AtomicU32>,
    ring: Arc<Mutex<VecDeque<f32>>>,
    sample_rate: u32,
}

impl AudioOut {
    pub fn new() -> Self {
        let beep_active = Arc::new(AtomicBool::new(false));
        let muted = Arc::new(AtomicBool::new(false));
        let volume_bits = Arc::new(AtomicU32::new(0.75_f32.to_bits()));
        let ring = Arc::new(Mutex::new(VecDeque::with_capacity(MAX_BUFFERED_SAMPLES)));
        let mut sample_rate = 44_100;

        let stream = Self::init_stream(
            Arc::clone(&beep_active),
            Arc::clone(&muted),
            Arc::clone(&volume_bits),
            Arc::clone(&ring),
            &mut sample_rate,
        );

        Self {
            _stream: stream,
            beep_active,
            muted,
            volume_bits,
            ring,
            sample_rate,
        }
    }

    pub fn producer(&self) -> AudioProducer {
        AudioProducer {
            beep_active: Arc::clone(&self.beep_active),
            ring: Arc::clone(&self.ring),
            sample_rate: self.sample_rate,
        }
    }

    pub fn set_volume(&self, volume: f32) {
        self.volume_bits
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn set_muted(&self, muted: bool) {
        self.muted.store(muted, Ordering::Relaxed);
    }

    pub fn clear(&self) {
        self.beep_active.store(false, Ordering::Relaxed);
        if let Ok(mut buf) = self.ring.lock() {
            buf.clear();
        }
    }

    fn init_stream(
        beep_active: Arc<AtomicBool>,
        muted: Arc<AtomicBool>,
        volume_bits: Arc<AtomicU32>,
        ring: Arc<Mutex<VecDeque<f32>>>,
        out_sample_rate: &mut u32,
    ) -> Option<Stream> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let supported = device.default_output_config().ok()?;
        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.into();

        *out_sample_rate = config.sample_rate.0;
        let sample_rate = config.sample_rate.0 as f32;
        let channels = config.channels as usize;
        let freq = 440.0_f32;
        let base_beep_gain = 0.16_f32;
        let mut phase = 0.0_f32;
        let mut last_stereo = (0.0_f32, 0.0_f32);

        let mut next_frame = move || -> (f32, f32) {
            let gain = if muted.load(Ordering::Relaxed) {
                0.0
            } else {
                f32::from_bits(volume_bits.load(Ordering::Relaxed))
            };

            if beep_active.load(Ordering::Relaxed) {
                phase = (phase + freq / sample_rate) % 1.0;
                let s = if phase < 0.5 {
                    base_beep_gain * gain
                } else {
                    -base_beep_gain * gain
                };
                return (s, s);
            }
            phase = 0.0;

            if let Ok(mut buf) = ring.try_lock() {
                if buf.len() >= 2 {
                    let l = buf.pop_front().unwrap_or(0.0);
                    let r = buf.pop_front().unwrap_or(0.0);
                    last_stereo = (l, r);
                    return (l * gain, r * gain);
                }
            }
            // Gently decay on brief underruns to avoid audible clicks
            last_stereo.0 *= 0.95;
            last_stereo.1 *= 0.95;
            (last_stereo.0 * gain, last_stereo.1 * gain)
        };

        let err_fn = |err| eprintln!("Audio stream error: {}", err);

        let stream = match sample_format {
            SampleFormat::F32 => device
                .build_output_stream(
                    &config,
                    move |data: &mut [f32], _| {
                        for frame in data.chunks_mut(channels) {
                            let (l, r) = next_frame();
                            for (ch, sample) in frame.iter_mut().enumerate() {
                                *sample = if ch == 0 { l } else { r };
                            }
                        }
                    },
                    err_fn,
                    None,
                )
                .ok()?,
            SampleFormat::I16 => device
                .build_output_stream(
                    &config,
                    move |data: &mut [i16], _| {
                        for frame in data.chunks_mut(channels) {
                            let (l, r) = next_frame();
                            for (ch, sample) in frame.iter_mut().enumerate() {
                                let v = if ch == 0 { l } else { r };
                                *sample = (v.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                            }
                        }
                    },
                    err_fn,
                    None,
                )
                .ok()?,
            SampleFormat::U16 => device
                .build_output_stream(
                    &config,
                    move |data: &mut [u16], _| {
                        for frame in data.chunks_mut(channels) {
                            let (l, r) = next_frame();
                            for (ch, sample) in frame.iter_mut().enumerate() {
                                let v = if ch == 0 { l } else { r };
                                *sample =
                                    ((v.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32) as u16;
                            }
                        }
                    },
                    err_fn,
                    None,
                )
                .ok()?,
            _ => return None,
        };

        stream.play().ok()?;
        Some(stream)
    }
}
