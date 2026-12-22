use crate::mapper::{Mapper, Mirroring};

/// CNROM: fixed PRG ROM with switchable 8K CHR banks
pub(crate) struct Mapper3 {
    pub(crate) prg_banks: u8,
    pub(crate) mirroring: Mirroring,
    pub(crate) bank: u8,
}

impl Mapper for Mapper3 {
    fn prg_addr(&self, addr: u16) -> usize {
        (addr & if self.prg_banks > 1 { 0x7FFF } else { 0x3FFF }) as usize
    }

    fn chr_addr(&self, addr: u16) -> usize {
        self.bank as usize * 0x2000 + addr as usize
    }

    fn write_register(&mut self, _addr: u16, data: u8) {
        self.bank = data;
    }

    fn mirroring(&self) -> Mirroring {
        self.mirroring
    }
}
