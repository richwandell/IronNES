fn main() {
    if let Err(e) = nes_emulator::play("assets/nestest.nes") {
        eprintln!("{}", e);
    }
}
