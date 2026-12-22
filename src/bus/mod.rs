//! The CPU address space and the master clock that ties the CPU and PPU together.
//!
//! Without a cartridge the address space is a flat 64K of RAM, which the small
//! demo programs rely on. With a cartridge it is the NES memory map.

use crate::cpu::cpu_6502::Cpu;
use crate::state::State;

pub(crate) fn mem_read(state: &mut State, addr: u16) -> u8 {
    let cart = match state.cartridge.as_mut() {
        None => return state.cpu_ram[addr as usize],
        Some(cart) => cart,
    };

    match addr {
        0x0000..=0x1FFF => state.cpu_ram[(addr & 0x07FF) as usize],
        0x2000..=0x3FFF => state.ppu.cpu_read(cart, addr & 0x0007),
        0x4016 => state.controllers[0].read(),
        0x4017 => state.controllers[1].read(),
        // APU and test registers
        0x4000..=0x5FFF => 0,
        0x6000..=0xFFFF => cart.cpu_read(addr),
    }
}

/// Reads memory without the side effects that hardware registers have (for debuggers)
pub fn mem_peek(state: &State, addr: u16) -> u8 {
    let cart = match state.cartridge.as_ref() {
        None => return state.cpu_ram[addr as usize],
        Some(cart) => cart,
    };

    match addr {
        0x0000..=0x1FFF => state.cpu_ram[(addr & 0x07FF) as usize],
        0x6000..=0xFFFF => cart.cpu_read(addr),
        _ => 0,
    }
}

pub(crate) fn mem_write(state: &mut State, addr: u16, data: u8) {
    if state.cartridge.is_none() {
        state.cpu_ram[addr as usize] = data;
        return;
    }

    match addr {
        0x0000..=0x1FFF => state.cpu_ram[(addr & 0x07FF) as usize] = data,
        0x2000..=0x3FFF => {
            if let Some(cart) = state.cartridge.as_mut() {
                state.ppu.cpu_write(cart, addr & 0x0007, data);
            }
        }
        0x4014 => oam_dma(state, data),
        0x4016 => {
            state.controllers[0].write(data);
            state.controllers[1].write(data);
        }
        // APU and test registers
        0x4000..=0x5FFF => {}
        0x6000..=0xFFFF => {
            if let Some(cart) = state.cartridge.as_mut() {
                cart.cpu_write(addr, data);
            }
        }
    }
}

fn oam_dma(state: &mut State, page: u8) {
    for offset in 0..256u16 {
        let value = mem_read(state, ((page as u16) << 8) | offset);
        state.ppu.write_oam(value);
    }
    state.dma_stall = 513;
}

pub fn reset(cpu: &mut Cpu) {
    cpu.reset();
    let mut state = cpu.get_state_mut();
    state.n_system_clock_counter = 0;
    state.dma_stall = 0;
    state.ppu.reset();
}

/// Advances the system by one PPU dot. The CPU runs at a third of that rate.
pub fn clock(cpu: &mut Cpu) -> Result<(), ()> {
    let at_boundary = cpu.cycles == 0;
    let (cpu_turn, stalled, nmi) = {
        let mut state = cpu.get_state_mut();
        let state = &mut *state;
        state.ppu.clock(state.cartridge.as_ref());

        let cpu_turn = state.n_system_clock_counter % 3 == 0;
        state.n_system_clock_counter = state.n_system_clock_counter.wrapping_add(1);

        // DMA and interrupts only take effect between instructions
        let between = cpu_turn && at_boundary;
        let stalled = between && state.dma_stall > 0;
        if stalled {
            state.dma_stall -= 1;
        }
        let nmi = between && !stalled && state.ppu.take_nmi();
        (cpu_turn, stalled, nmi)
    };

    if cpu_turn && !stalled {
        if nmi {
            cpu.nmi();
        }
        cpu.clock()?;
    }
    Ok(())
}

/// Runs until the current CPU instruction has finished
pub fn advance(cpu: &mut Cpu) -> Result<(), ()> {
    loop {
        let cpu_turn = cpu.get_state().n_system_clock_counter % 3 == 0;
        clock(cpu)?;
        if cpu_turn && cpu.cycles == 0 {
            return Ok(());
        }
    }
}

/// Runs until the PPU has finished drawing a frame
pub fn system_clock(cpu: &mut Cpu) -> Result<(), ()> {
    loop {
        clock(cpu)?;
        let mut state = cpu.get_state_mut();
        if state.ppu.frame_complete {
            state.ppu.frame_complete = false;
            return Ok(());
        }
    }
}
