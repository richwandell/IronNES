use crate::bus::mem_write;
use crate::cartridge::Cartridge;
use crate::controller::Controller;
use crate::ppu::Ppu;

pub struct State {
    pub(crate) cpu_ram: Vec<u8>,
    pub(crate) code_end: usize,
    pub(crate) n_system_clock_counter: usize,
    // CPU cycles left to wait while sprite DMA runs
    pub(crate) dma_stall: u16,
    pub cartridge: Option<Cartridge>,
    pub ppu: Ppu,
    pub controllers: [Controller; 2],
}

impl State {

    pub fn new() -> State {
        State {
            cpu_ram: vec![0; 64 * 1024],
            code_end: 0,
            n_system_clock_counter: 0,
            dma_stall: 0,
            cartridge: None,
            ppu: Ppu::new(),
            controllers: [Controller::default(), Controller::default()],
        }
    }

    pub fn connect_cartridge(&mut self, cartridge: Cartridge) {
        self.cartridge = Some(cartridge);
    }

    /// Loads a raw program into a flat 64K address space (used when there is no cartridge)
    pub fn load(&mut self, code: Vec<u8>, offset: u16) {
        self.code_end = code.len() + offset as usize;

        for (i, item) in code.into_iter().enumerate() {
            mem_write(self, offset.wrapping_add(i as u16), item);
        }

        let offset_bytes = offset.to_be_bytes();
        mem_write(self, 0xFFFC, offset_bytes[1]);
        mem_write(self, 0xFFFD, offset_bytes[0]);
    }
}
