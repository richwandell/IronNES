//! Cartridge boards differ in how they map their ROM into the console
mod mapper0;
mod mapper2;
mod mapper3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Mirroring {
    Horizontal,
    Vertical,
    FourScreen,
}

pub(crate) trait Mapper {
    /// Offset into PRG ROM for a CPU address in 0x8000..=0xFFFF
    fn prg_addr(&self, addr: u16) -> usize;
    /// Offset into CHR memory for a PPU address in 0x0000..=0x1FFF
    fn chr_addr(&self, addr: u16) -> usize {
        addr as usize
    }
    /// A CPU write into ROM space, which boards use for bank switching
    fn write_register(&mut self, _addr: u16, _data: u8) {}
    fn mirroring(&self) -> Mirroring;
}

pub(crate) fn create_mapper(id: u8, prg_banks: u8, mirroring: Mirroring) -> Result<Box<dyn Mapper>, String> {
    match id {
        0 => Ok(Box::new(mapper0::Mapper0 { prg_banks, mirroring })),
        2 => Ok(Box::new(mapper2::Mapper2 { prg_banks, mirroring, bank: 0 })),
        3 => Ok(Box::new(mapper3::Mapper3 { prg_banks, mirroring, bank: 0 })),
        _ => Err(format!("mapper {} is not supported yet", id)),
    }
}
