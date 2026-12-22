use std::env;
use std::process;

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "assets/kong.nes".to_string());

    if let Err(e) = nes_emulator::play(&path) {
        eprintln!("{}: {}", path, e);
        process::exit(1);
    }
}
