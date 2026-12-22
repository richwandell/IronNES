use crate::mapper::{Mapper, Mirroring};

/// NROM: 16K or 32K of fixed PRG ROM and 8K of CHR
pub(crate) struct Mapper0 {
    pub(crate) prg_banks: u8,
    pub(crate) mirroring: Mirroring,
}

impl Mapper for Mapper0 {
    fn prg_addr(&self, addr: u16) -> usize {
        // A single 16K bank is mirrored into the upper half
        (addr & if self.prg_banks > 1 { 0x7FFF } else { 0x3FFF }) as usize
    }

    fn mirroring(&self) -> Mirroring {
        self.mirroring
    }
}
