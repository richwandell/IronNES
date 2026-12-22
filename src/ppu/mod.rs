//! Picture processing unit (NTSC).
//!
//! A frame is 262 scanlines of 341 dots: 240 visible lines, one idle line,
//! 20 lines of vertical blank and a pre-render line. Scrolling uses the
//! "loopy" v/t/x/w registers.

use image::{Rgba, RgbaImage};

use crate::cartridge::Cartridge;
use crate::display::{EMU_HEIGHT, EMU_WIDTH};
use crate::mapper::Mirroring;

const DOTS_PER_LINE: u16 = 341;
const VBLANK_LINE: u16 = 241;
const PRE_RENDER_LINE: u16 = 261;

// Status register bits
const SPRITE_OVERFLOW: u8 = 0x20;
const SPRITE_ZERO_HIT: u8 = 0x40;
const VBLANK: u8 = 0x80;

#[derive(Clone, Copy, Default)]
struct Sprite {
    x: u8,
    attributes: u8,
    pattern_lo: u8,
    pattern_hi: u8,
    is_zero: bool,
}

pub struct Ppu {
    pub screen: RgbaImage,
    pub frame_complete: bool,
    pallet: Vec<Rgba<u8>>,
    dot: u16,
    scan_line: u16,
    odd_frame: bool,

    // CPU visible registers
    control: u8,
    mask: u8,
    status: u8,
    oam_address: u8,
    open_bus: u8,
    read_buffer: u8,

    // Scrolling
    v: u16,
    t: u16,
    fine_x: u8,
    write_toggle: bool,

    // Memory inside the console
    name_tables: [u8; 4096],
    palette_ram: [u8; 32],
    oam: [u8; 256],

    // Background pipeline
    shift_pattern_lo: u16,
    shift_pattern_hi: u16,
    shift_attrib_lo: u16,
    shift_attrib_hi: u16,

    // Sprites on the current line
    sprites: [Sprite; 8],
    sprite_count: usize,

    nmi_line: bool,
    nmi_pending: bool,
    nmi_delayed: bool,
}

impl Ppu {

    pub fn new() -> Ppu {
        Ppu {
            screen: RgbaImage::from_pixel(EMU_WIDTH, EMU_HEIGHT, Rgba([0, 0, 0, 255])),
            frame_complete: false,
            pallet: create_pallet(),
            dot: 0,
            scan_line: 0,
            odd_frame: false,
            control: 0,
            mask: 0,
            status: 0,
            oam_address: 0,
            open_bus: 0,
            read_buffer: 0,
            v: 0,
            t: 0,
            fine_x: 0,
            write_toggle: false,
            name_tables: [0; 4096],
            palette_ram: [0; 32],
            oam: [0; 256],
            shift_pattern_lo: 0,
            shift_pattern_hi: 0,
            shift_attrib_lo: 0,
            shift_attrib_hi: 0,
            sprites: [Sprite::default(); 8],
            sprite_count: 0,
            nmi_line: false,
            nmi_pending: false,
            nmi_delayed: false,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.dot = 0;
        self.scan_line = 0;
        self.odd_frame = false;
        self.control = 0;
        self.mask = 0;
        self.status = 0;
        self.write_toggle = false;
        self.read_buffer = 0;
        self.t = 0;
        self.fine_x = 0;
        self.sprite_count = 0;
        self.nmi_line = false;
        self.nmi_pending = false;
        self.nmi_delayed = false;
        self.frame_complete = false;
    }

    /// Returns true once for every requested non maskable interrupt
    pub(crate) fn take_nmi(&mut self) -> bool {
        if std::mem::take(&mut self.nmi_delayed) {
            return false;
        }
        std::mem::take(&mut self.nmi_pending)
    }

    // The interrupt fires when (vblank and NMI enabled) goes from false to true
    fn update_nmi(&mut self) {
        let line = self.status & VBLANK != 0 && self.control & 0x80 != 0;
        if line && !self.nmi_line {
            self.nmi_pending = true;
        }
        self.nmi_line = line;
    }

    fn rendering_enabled(&self) -> bool {
        self.mask & 0x18 != 0
    }

    pub(crate) fn cpu_read(&mut self, cart: &Cartridge, register: u16) -> u8 {
        let data = match register {
            // Status
            2 => {
                let data = (self.status & 0xE0) | (self.open_bus & 0x1F);
                self.status &= !VBLANK;
                self.write_toggle = false;
                self.update_nmi();
                data
            }
            // OAM data
            4 => self.oam[self.oam_address as usize],
            // PPU data: reads are delayed by one, except for the palette
            7 => {
                let addr = self.v & 0x3FFF;
                let data = if addr >= 0x3F00 {
                    self.read_buffer = self.read_vram(Some(cart), addr - 0x1000);
                    self.read_vram(Some(cart), addr)
                } else {
                    let buffered = self.read_buffer;
                    self.read_buffer = self.read_vram(Some(cart), addr);
                    buffered
                };
                self.increment_address();
                data
            }
            // Write only registers return whatever was last on the bus
            _ => self.open_bus,
        };
        self.open_bus = data;
        data
    }

    pub(crate) fn cpu_write(&mut self, cart: &mut Cartridge, register: u16, data: u8) {
        self.open_bus = data;
        match register {
            // Control
            0 => {
                self.control = data;
                self.t = (self.t & !0x0C00) | (((data & 0x03) as u16) << 10);
                let was_pending = self.nmi_pending;
                self.update_nmi();
                // Enabling NMI during vblank lets one more instruction run first
                self.nmi_delayed = self.nmi_pending && !was_pending;
            }
            // Mask
            1 => self.mask = data,
            // OAM address
            3 => self.oam_address = data,
            // OAM data
            4 => self.write_oam(data),
            // Scroll
            5 => {
                if !self.write_toggle {
                    self.fine_x = data & 0x07;
                    self.t = (self.t & !0x001F) | (data >> 3) as u16;
                } else {
                    self.t = (self.t & !0x73E0)
                        | (((data & 0x07) as u16) << 12)
                        | (((data & 0xF8) as u16) << 2);
                }
                self.write_toggle = !self.write_toggle;
            }
            // PPU address
            6 => {
                if !self.write_toggle {
                    self.t = (self.t & 0x00FF) | (((data & 0x3F) as u16) << 8);
                } else {
                    self.t = (self.t & 0xFF00) | data as u16;
                    self.v = self.t;
                }
                self.write_toggle = !self.write_toggle;
            }
            // PPU data
            7 => {
                self.write_vram(cart, self.v & 0x3FFF, data);
                self.increment_address();
            }
            _ => {}
        }
    }

    pub(crate) fn write_oam(&mut self, data: u8) {
        // Three bits of the attribute byte don't exist in hardware
        let data = if self.oam_address & 0x03 == 2 { data & 0xE3 } else { data };
        self.oam[self.oam_address as usize] = data;
        self.oam_address = self.oam_address.wrapping_add(1);
    }

    fn increment_address(&mut self) {
        let step = if self.control & 0x04 != 0 { 32 } else { 1 };
        self.v = self.v.wrapping_add(step) & 0x7FFF;
    }

    fn name_table_index(cart: Option<&Cartridge>, addr: u16) -> usize {
        let addr = (addr & 0x0FFF) as usize;
        match cart.map(|c| c.mirroring()) {
            Some(Mirroring::Horizontal) => ((addr >> 1) & 0x400) | (addr & 0x3FF),
            Some(Mirroring::FourScreen) => addr,
            _ => addr & 0x7FF,
        }
    }

    fn palette_index(addr: u16) -> usize {
        let index = (addr & 0x1F) as usize;
        // The sprite palettes share their first colour with the background ones
        if index & 0x13 == 0x10 { index & 0x0F } else { index }
    }

    fn read_vram(&self, cart: Option<&Cartridge>, addr: u16) -> u8 {
        match addr & 0x3FFF {
            0x0000..=0x1FFF => cart.map_or(0, |c| c.ppu_read(addr)),
            0x2000..=0x3EFF => self.name_tables[Ppu::name_table_index(cart, addr)],
            _ => self.palette_ram[Ppu::palette_index(addr)],
        }
    }

    fn write_vram(&mut self, cart: &mut Cartridge, addr: u16, data: u8) {
        match addr & 0x3FFF {
            0x0000..=0x1FFF => cart.ppu_write(addr, data),
            0x2000..=0x3EFF => {
                let index = Ppu::name_table_index(Some(cart), addr);
                self.name_tables[index] = data;
            }
            _ => self.palette_ram[Ppu::palette_index(addr)] = data & 0x3F,
        }
    }

    pub(crate) fn clock(&mut self, cart: Option<&Cartridge>) {
        let visible = self.scan_line < EMU_HEIGHT as u16;
        let pre_render = self.scan_line == PRE_RENDER_LINE;

        if visible && self.dot >= 1 && self.dot <= EMU_WIDTH as u16 {
            self.draw_pixel();
        }

        if (visible || pre_render) && self.rendering_enabled() {
            self.background_step(cart);

            if self.dot == 257 {
                self.evaluate_sprites(cart);
            }
            if pre_render && (280..=304).contains(&self.dot) {
                // Copy the vertical scroll bits
                self.v = (self.v & !0x7BE0) | (self.t & 0x7BE0);
            }
        }

        if self.dot == 1 {
            if self.scan_line == VBLANK_LINE {
                self.status |= VBLANK;
                self.frame_complete = true;
                self.update_nmi();
            } else if pre_render {
                self.status &= !(VBLANK | SPRITE_ZERO_HIT | SPRITE_OVERFLOW);
                self.sprite_count = 0;
                self.update_nmi();
            }
        }

        // Odd frames are one dot shorter while rendering
        if pre_render && self.dot == 339 && self.odd_frame && self.rendering_enabled() {
            self.dot += 1;
        }

        self.dot += 1;
        if self.dot >= DOTS_PER_LINE {
            self.dot = 0;
            self.scan_line += 1;
            if self.scan_line > PRE_RENDER_LINE {
                self.scan_line = 0;
                self.odd_frame = !self.odd_frame;
            }
        }
    }

    fn background_step(&mut self, cart: Option<&Cartridge>) {
        if (1..=256).contains(&self.dot) || (321..=336).contains(&self.dot) {
            self.shift_pattern_lo <<= 1;
            self.shift_pattern_hi <<= 1;
            self.shift_attrib_lo <<= 1;
            self.shift_attrib_hi <<= 1;

            if self.dot % 8 == 0 {
                self.load_tile(cart);
                self.increment_x();
            }
        }

        if self.dot == 256 {
            self.increment_y();
        }
        if self.dot == 257 {
            // Copy the horizontal scroll bits
            self.v = (self.v & !0x041F) | (self.t & 0x041F);
        }
    }

    // Loads the tile at v into the low byte of the shift registers
    fn load_tile(&mut self, cart: Option<&Cartridge>) {
        let tile = self.read_vram(cart, 0x2000 | (self.v & 0x0FFF)) as u16;
        let attribute_addr = 0x23C0 | (self.v & 0x0C00) | ((self.v >> 4) & 0x38) | ((self.v >> 2) & 0x07);
        let shift = ((self.v >> 4) & 0x04) | (self.v & 0x02);
        let palette = (self.read_vram(cart, attribute_addr) >> shift) & 0x03;

        let table = ((self.control & 0x10) as u16) << 8;
        let addr = table | (tile << 4) | ((self.v >> 12) & 0x07);
        self.shift_pattern_lo |= self.read_vram(cart, addr) as u16;
        self.shift_pattern_hi |= self.read_vram(cart, addr + 8) as u16;
        self.shift_attrib_lo |= if palette & 0x01 != 0 { 0xFF } else { 0 };
        self.shift_attrib_hi |= if palette & 0x02 != 0 { 0xFF } else { 0 };
    }

    fn increment_x(&mut self) {
        if self.v & 0x001F == 31 {
            self.v &= !0x001F;
            self.v ^= 0x0400;
        } else {
            self.v += 1;
        }
    }

    fn increment_y(&mut self) {
        if self.v & 0x7000 != 0x7000 {
            self.v += 0x1000;
            return;
        }
        self.v &= !0x7000;
        let mut y = (self.v & 0x03E0) >> 5;
        if y == 29 {
            y = 0;
            self.v ^= 0x0800;
        } else if y == 31 {
            y = 0;
        } else {
            y += 1;
        }
        self.v = (self.v & !0x03E0) | (y << 5);
    }

    // Finds the sprites for the next line and fetches their patterns
    fn evaluate_sprites(&mut self, cart: Option<&Cartridge>) {
        self.sprite_count = 0;
        if self.scan_line == PRE_RENDER_LINE {
            return;
        }

        let height: u16 = if self.control & 0x20 != 0 { 16 } else { 8 };

        for n in 0..64 {
            let entry = &self.oam[n * 4..n * 4 + 4];
            let (y, tile, attributes, x) = (entry[0] as u16, entry[1] as u16, entry[2], entry[3]);

            let mut row = self.scan_line.wrapping_sub(y);
            if row >= height {
                continue;
            }
            if self.sprite_count == 8 {
                self.status |= SPRITE_OVERFLOW;
                break;
            }
            if attributes & 0x80 != 0 {
                row = height - 1 - row;
            }

            let addr = if height == 8 {
                (((self.control & 0x08) as u16) << 9) | (tile << 4) | row
            } else {
                // Tall sprites pick their pattern table with bit 0 of the tile number
                let tile_index = (tile & 0xFE) + row / 8;
                ((tile & 0x01) << 12) | (tile_index << 4) | (row & 0x07)
            };

            let mut pattern_lo = self.read_vram(cart, addr);
            let mut pattern_hi = self.read_vram(cart, addr + 8);
            if attributes & 0x40 != 0 {
                pattern_lo = pattern_lo.reverse_bits();
                pattern_hi = pattern_hi.reverse_bits();
            }

            self.sprites[self.sprite_count] = Sprite { x, attributes, pattern_lo, pattern_hi, is_zero: n == 0 };
            self.sprite_count += 1;
        }
    }

    fn draw_pixel(&mut self) {
        let x = self.dot - 1;

        let mut bg_pixel = 0;
        let mut bg_palette = 0;
        if self.mask & 0x08 != 0 && (x >= 8 || self.mask & 0x02 != 0) {
            let bit = 0x8000 >> self.fine_x;
            bg_pixel = ((self.shift_pattern_lo & bit != 0) as u16)
                | (((self.shift_pattern_hi & bit != 0) as u16) << 1);
            bg_palette = ((self.shift_attrib_lo & bit != 0) as u16)
                | (((self.shift_attrib_hi & bit != 0) as u16) << 1);
        }

        let mut color = if bg_pixel == 0 { 0 } else { (bg_palette << 2) | bg_pixel };

        if self.mask & 0x10 != 0 && (x >= 8 || self.mask & 0x04 != 0) {
            // The first opaque sprite wins, even if it is behind the background
            for sprite in &self.sprites[..self.sprite_count] {
                let offset = x.wrapping_sub(sprite.x as u16);
                if offset >= 8 {
                    continue;
                }
                let bit = 0x80u8 >> offset;
                let pixel = ((sprite.pattern_lo & bit != 0) as u16)
                    | (((sprite.pattern_hi & bit != 0) as u16) << 1);
                if pixel == 0 {
                    continue;
                }
                if sprite.is_zero && bg_pixel != 0 && x != 255 {
                    self.status |= SPRITE_ZERO_HIT;
                }
                if bg_pixel == 0 || sprite.attributes & 0x20 == 0 {
                    color = 0x10 | (((sprite.attributes & 0x03) as u16) << 2) | pixel;
                }
                break;
            }
        }

        // With rendering off, pointing v at the palette shows that colour
        if !self.rendering_enabled() && self.v & 0x3F00 == 0x3F00 {
            color = self.v & 0x1F;
        }

        let mut value = self.palette_ram[Ppu::palette_index(color)];
        if self.mask & 0x01 != 0 {
            value &= 0x30;
        }
        self.screen.put_pixel(x as u32, self.scan_line as u32, self.pallet[value as usize]);
    }
}

fn create_pallet() -> Vec<Rgba<u8>> {
    vec![
        image::Rgba([84, 84, 84, 255]),
        image::Rgba([0, 30, 116, 255]),
        image::Rgba([8, 16, 144, 255]),
        image::Rgba([48, 0, 136, 255]),
        image::Rgba([68, 0, 100, 255]),
        image::Rgba([92, 0, 48, 255]),
        image::Rgba([84, 4, 0, 255]),
        image::Rgba([60, 24, 0, 255]),
        image::Rgba([32, 42, 0, 255]),
        image::Rgba([8, 58, 0, 255]),
        image::Rgba([0, 64, 0, 255]),
        image::Rgba([0, 60, 0, 255]),
        image::Rgba([0, 50, 60, 255]),
        image::Rgba([0, 0, 0, 255]),
        image::Rgba([0, 0, 0, 255]),
        image::Rgba([0, 0, 0, 255]),
    
        image::Rgba([152, 150, 152, 255]),
        image::Rgba([8, 76, 196, 255]),
        image::Rgba([48, 50, 236, 255]),
        image::Rgba([92, 30, 228, 255]),
        image::Rgba([136, 20, 176, 255]),
        image::Rgba([160, 20, 100, 255]),
        image::Rgba([152, 34, 32, 255]),
        image::Rgba([120, 60, 0, 255]),
        image::Rgba([84, 90, 0, 255]),
        image::Rgba([40, 114, 0, 255]),
        image::Rgba([8, 124, 0, 255]),
        image::Rgba([0, 118, 40, 255]),
        image::Rgba([0, 102, 120, 255]),
        image::Rgba([0, 0, 0, 255]),
        image::Rgba([0, 0, 0, 255]),
        image::Rgba([0, 0, 0, 255]),
    
        image::Rgba([236, 238, 236, 255]),
        image::Rgba([76, 154, 236, 255]),
        image::Rgba([120, 124, 236, 255]),
        image::Rgba([176, 98, 236, 255]),
        image::Rgba([228, 84, 236, 255]),
        image::Rgba([236, 88, 180, 255]),
        image::Rgba([236, 106, 100, 255]),
        image::Rgba([212, 136, 32, 255]),
        image::Rgba([160, 170, 0, 255]),
        image::Rgba([116, 196, 0, 255]),
        image::Rgba([76, 208, 32, 255]),
        image::Rgba([56, 204, 108, 255]),
        image::Rgba([56, 180, 204, 255]),
        image::Rgba([60, 60, 60, 255]),
        image::Rgba([0, 0, 0, 255]),
        image::Rgba([0, 0, 0, 255]),
    
        image::Rgba([236, 238, 236, 255]),
        image::Rgba([168, 204, 236, 255]),
        image::Rgba([188, 188, 236, 255]),
        image::Rgba([212, 178, 236, 255]),
        image::Rgba([236, 174, 236, 255]),
        image::Rgba([236, 174, 212, 255]),
        image::Rgba([236, 180, 176, 255]),
        image::Rgba([228, 196, 144, 255]),
        image::Rgba([204, 210, 120, 255]),
        image::Rgba([180, 222, 120, 255]),
        image::Rgba([168, 226, 144, 255]),
        image::Rgba([152, 226, 180, 255]),
        image::Rgba([160, 214, 228, 255]),
        image::Rgba([160, 162, 160, 255]),
        image::Rgba([0, 0, 0, 255]),
        image::Rgba([0, 0, 0, 255])
    ]
}
