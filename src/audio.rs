use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct AudioOut {
    _stream: Option<Stream>,
    beep_active: Arc<AtomicBool>,
}

impl AudioOut {
    pub fn new() -> Self {
        let beep_active = Arc::new(AtomicBool::new(false));
        let stream = Self::init_stream(Arc::clone(&beep_active));
        Self {
            _stream: stream,
            beep_active,
        }
    }

    pub fn set_beep(&self, active: bool) {
        self.beep_active.store(active, Ordering::Relaxed);
    }

    fn init_stream(beep_active: Arc<AtomicBool>) -> Option<Stream> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let supported = device.default_output_config().ok()?;
        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.into();

        let sample_rate = config.sample_rate.0 as f32;
        let channels = config.channels as usize;
        let freq = 440.0_f32;
        let volume = 0.12_f32;
        let mut phase = 0.0_f32;

        let mut next_sample = move || -> f32 {
            if !beep_active.load(Ordering::Relaxed) {
                phase = 0.0;
                return 0.0;
            }
            phase = (phase + freq / sample_rate) % 1.0;
            if phase < 0.5 {
                volume
            } else {
                -volume
            }
        };

        let err_fn = |err| eprintln!("Audio stream error: {}", err);

        let stream = match sample_format {
            SampleFormat::F32 => device
                .build_output_stream(
                    &config,
                    move |data: &mut [f32], _| {
                        for frame in data.chunks_mut(channels) {
                            let s = next_sample();
                            for sample in frame.iter_mut() {
                                *sample = s;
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
                            let s = (next_sample() * i16::MAX as f32) as i16;
                            for sample in frame.iter_mut() {
                                *sample = s;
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
                            let s = ((next_sample() * 0.5 + 0.5) * u16::MAX as f32) as u16;
                            for sample in frame.iter_mut() {
                                *sample = s;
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
