mod bus_io;
mod cgb_io;
mod dma;
mod sram;
mod state;

use crate::consoles::gameboy::apu::Apu;
use crate::consoles::gameboy::timer::Timer;
use cgb_io::CgbIoState;

pub struct CgbMemoryBus {
    pub(super) rom: Vec<u8>,
    pub(super) rom_bank: usize,
    pub(super) ram_bank: usize,
    pub(super) ram_enabled: bool,

    pub cgb_mode: bool,
    pub vram: [[u8; 0x2000]; 2],
    pub vbk: usize,
    pub(super) wram: [[u8; 0x1000]; 8],
    pub(super) svbk: usize,
    pub(super) eram: [[u8; 0x2000]; 16],
    pub eram_dirty: bool,

    pub(super) oam: [u8; 0xA0],
    pub io: [u8; 0x80],
    pub(super) hram: [u8; 0x7F],
    pub ie: u8,
    pub keys: [bool; 16],

    pub cgb: CgbIoState,
    pub timer: Timer,
    pub apu: Apu,
}

impl CgbMemoryBus {
    pub fn new() -> Self {
        let mut io = [0; 0x80];
        io[0x40] = 0x91;
        io[0x47] = 0xFC;
        io[0x48] = 0xFF;
        io[0x49] = 0xFF;

        Self {
            rom: vec![0; 0x8000],
            rom_bank: 1,
            ram_bank: 0,
            ram_enabled: false,
            cgb_mode: true,
            vram: [[0; 0x2000]; 2],
            vbk: 0,
            wram: [[0; 0x1000]; 8],
            svbk: 1,
            eram: [[0; 0x2000]; 16],
            eram_dirty: false,
            oam: [0; 0xA0],
            io,
            hram: [0; 0x7F],
            ie: 0,
            keys: [false; 16],
            cgb: CgbIoState::new(),
            timer: Timer::new(),
            apu: Apu::new(),
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom = data.to_vec();
        self.rom_bank = 1;
        self.ram_bank = 0;
        self.ram_enabled = false;
        self.vbk = 0;
        self.svbk = 1;
        for bank in &mut self.eram {
            bank.fill(0);
        }
        self.eram_dirty = false;
        self.cgb.reset_on_load();

        let cgb_flag = self.rom.get(0x0143).copied().unwrap_or(0);
        self.cgb_mode = (cgb_flag & 0x80) != 0;
    }

    pub fn is_double_speed(&self) -> bool {
        self.cgb.double_speed
    }

    pub fn perform_speed_switch(&mut self) -> bool {
        self.cgb.perform_speed_switch()
    }

    pub fn read_word(&self, addr: u16) -> u16 {
        let lo = self.read_byte(addr) as u16;
        let hi = self.read_byte(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn write_word(&mut self, addr: u16, val: u16) {
        self.write_byte(addr, (val & 0xFF) as u8);
        self.write_byte(addr.wrapping_add(1), (val >> 8) as u8);
    }

    pub fn read_oam(&self, idx: usize) -> u8 {
        self.oam[idx]
    }
}
