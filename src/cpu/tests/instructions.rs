use crate::{advance, create_system};

#[test]
fn test_wrapping_inc() {
    /*
; Load number 10 into memory location $00
ldx #255
stx $00

; increment $00
inc $00
    */
    let code = vec![0xA2, 0xff, 0x86, 0x00, 0xE6, 0x00];
    let (cpu_ref, state_ref) = create_system();
    state_ref.borrow_mut().load(code, 0);

    let mut cpu = cpu_ref.borrow_mut();
    cpu.reset();
    // The reset sequence, then the three instructions
    for _ in 0..4 {
        let _ = advance(&mut cpu);
    }

    assert_eq!(state_ref.borrow().cpu_ram[0], 0);
}
