use std::cell::RefCell;
use std::rc::Rc;
pub use crate::bus::{advance, clock, mem_peek, reset, system_clock};
pub use crate::controller::{Button, Controller};
pub use crate::cpu::cpu_6502::Cpu;
pub use crate::ppu::Ppu;
pub use crate::state::State;

pub mod display;
mod cpu;
mod ppu;
pub mod cartridge;
mod bus;
mod controller;
mod state;
mod mapper;

pub const COLOR_BLUE: [u8; 4] = [0, 0, 255, 255];
pub const COLOR_WHITE: [u8; 4] = [255, 255, 255, 255];
pub const COLOR_GREEN: [u8; 4] = [0, 255, 0, 255];
pub const COLOR_RED: [u8; 4] = [255, 0, 0, 255];
pub const COLOR_BLACK: [u8; 4] = [0, 0, 0, 255];
pub const COLOR_GRAY: [u8; 4] = [128, 128, 128, 255];
pub const COLOR_MAGENTA: [u8; 4] = [255, 0, 255, 255];
pub const COLOR_YELLOW: [u8; 4] = [255, 255, 0, 255];
pub const COLOR_CYAN: [u8; 4] = [0, 255, 255, 255];


pub fn create_system() -> (Rc<RefCell<Cpu>>, Rc<RefCell<State>>) {
    let cpu_ref = Rc::new(RefCell::new(Cpu::new()));
    let state_ref = Rc::new(RefCell::new(State::new()));

    cpu_ref.borrow_mut().state = Some(state_ref.clone());

    (cpu_ref, state_ref)
}

/// Opens a window and plays the ROM at the given path
pub fn play(rom_path: &str) -> Result<(), String> {
    use crate::display::display::{Game, NesSystem};

    let cartridge = cartridge::Cartridge::load(rom_path)?;
    let (cpu_ref, state_ref) = create_system();

    state_ref.borrow_mut().connect_cartridge(cartridge);
    reset(&mut cpu_ref.borrow_mut());

    let mut game = NesSystem::new(state_ref, cpu_ref, display::EMU_WIDTH, display::EMU_HEIGHT, 0);
    game.start();
    Ok(())
}
