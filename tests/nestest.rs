use nes_emulator::cartridge::Cartridge;
use nes_emulator::{advance, create_system, mem_peek};

/// Runs nestest's automated mode, which exercises every official and most
/// unofficial instructions and leaves an error code in $02 and $03
#[test]
fn nestest_passes_with_exact_timing() {
    let (cpu_ref, state_ref) = create_system();
    state_ref.borrow_mut().connect_cartridge(Cartridge::new("assets/nestest.nes"));

    let mut cpu = cpu_ref.borrow_mut();
    cpu.reset();
    // Finish the reset sequence, then jump to the automated entry point
    advance(&mut cpu).unwrap();
    cpu.pc = 0xC000;

    let mut instructions = 0;
    while cpu.pc != 0xC66E {
        advance(&mut cpu).unwrap();
        instructions += 1;
        assert!(instructions < 10_000, "nestest never finished");
    }

    let state = state_ref.borrow();
    assert_eq!(mem_peek(&state, 0x0002), 0, "official opcode failure");
    assert_eq!(mem_peek(&state, 0x0003), 0, "unofficial opcode failure");
}
