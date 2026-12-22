use crate::mapper::{Mapper, Mirroring};

/// UxROM: a switchable 16K bank at 0x8000 and the last bank fixed at 0xC000
pub(crate) struct Mapper2 {
    pub(crate) prg_banks: u8,
    pub(crate) mirroring: Mirroring,
    pub(crate) bank: u8,
}

impl Mapper for Mapper2 {
    fn prg_addr(&self, addr: u16) -> usize {
        let bank = if addr < 0xC000 { self.bank } else { self.prg_banks - 1 };
        bank as usize * 0x4000 + (addr & 0x3FFF) as usize
    }

    fn write_register(&mut self, _addr: u16, data: u8) {
        self.bank = data % self.prg_banks;
    }

    fn mirroring(&self) -> Mirroring {
        self.mirroring
    }
}
