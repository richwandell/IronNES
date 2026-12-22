#[cfg(test)]
mod tests;

use std::fs;

use crate::mapper::{create_mapper, Mapper, Mirroring};

const PRG_BANK: usize = 16 * 1024;
const CHR_BANK: usize = 8 * 1024;

/// A cartridge in the iNES file format
pub struct Cartridge {
    pub(crate) n_mapper_id: u8,
    pub(crate) n_prgbanks: u8,
    v_prg_memory: Vec<u8>,
    v_chr_memory: Vec<u8>,
    prg_ram: Vec<u8>,
    chr_is_ram: bool,
    mapper: Box<dyn Mapper>,
}


impl Cartridge {

    pub fn new(file_path: &str) -> Cartridge {
        Cartridge::load(file_path).unwrap_or_else(|e| panic!("{}: {}", file_path, e))
    }

    pub fn load(file_path: &str) -> Result<Cartridge, String> {
        let bytes = fs::read(file_path).map_err(|e| e.to_string())?;
        Cartridge::from_bytes(&bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Cartridge, String> {
        if bytes.len() < 16 || &bytes[0..4] != b"NES\x1a" {
            return Err("not an iNES ROM".to_string());
        }

        let n_prgbanks = bytes[4];
        let n_chrbanks = bytes[5];
        let flags6 = bytes[6];
        // Some old dumps have junk in the header, which corrupts the upper mapper bits
        let flags7 = if bytes[12..16] == [0; 4] { bytes[7] } else { 0 };
        let n_mapper_id = (flags7 & 0xF0) | (flags6 >> 4);

        let mirroring = if flags6 & 0x08 != 0 {
            Mirroring::FourScreen
        } else if flags6 & 0x01 != 0 {
            Mirroring::Vertical
        } else {
            Mirroring::Horizontal
        };

        // A 512 byte trainer may sit between the header and PRG ROM
        let prg_start = if flags6 & 0x04 != 0 { 16 + 512 } else { 16 };
        let chr_start = prg_start + n_prgbanks as usize * PRG_BANK;
        let chr_end = chr_start + n_chrbanks as usize * CHR_BANK;

        if n_prgbanks == 0 || bytes.len() < chr_end {
            return Err("ROM file is truncated".to_string());
        }

        let chr_is_ram = n_chrbanks == 0;
        let v_chr_memory = if chr_is_ram {
            vec![0; CHR_BANK]
        } else {
            bytes[chr_start..chr_end].to_vec()
        };

        Ok(Cartridge {
            n_mapper_id,
            n_prgbanks,
            v_prg_memory: bytes[prg_start..chr_start].to_vec(),
            v_chr_memory,
            prg_ram: vec![0; 8 * 1024],
            chr_is_ram,
            mapper: create_mapper(n_mapper_id, n_prgbanks, mirroring)?,
        })
    }

    pub(crate) fn cpu_read(&self, addr: u16) -> u8 {
        match addr {
            0x6000..=0x7FFF => self.prg_ram[(addr - 0x6000) as usize],
            0x8000..=0xFFFF => {
                let mapped = self.mapper.prg_addr(addr);
                self.v_prg_memory[mapped % self.v_prg_memory.len()]
            }
            _ => 0,
        }
    }

    pub(crate) fn cpu_write(&mut self, addr: u16, data: u8) {
        match addr {
            0x6000..=0x7FFF => self.prg_ram[(addr - 0x6000) as usize] = data,
            0x8000..=0xFFFF => self.mapper.write_register(addr, data),
            _ => {}
        }
    }

    pub(crate) fn ppu_read(&self, addr: u16) -> u8 {
        self.v_chr_memory[self.mapper.chr_addr(addr) % self.v_chr_memory.len()]
    }

    pub(crate) fn ppu_write(&mut self, addr: u16, data: u8) {
        if self.chr_is_ram {
            let mapped = self.mapper.chr_addr(addr) % self.v_chr_memory.len();
            self.v_chr_memory[mapped] = data;
        }
    }

    pub(crate) fn mirroring(&self) -> Mirroring {
        self.mapper.mirroring()
    }
}
