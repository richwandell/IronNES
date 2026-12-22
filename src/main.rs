use std::env;
use std::process;

fn main() {
    let path = match env::args().nth(1) {
        Some(path) => path,
        None => {
            eprintln!("usage: nes_emulator <rom.nes>");
            process::exit(2);
        }
    };

    if let Err(e) = nes_emulator::play(&path) {
        eprintln!("{}: {}", path, e);
        process::exit(1);
    }
}
