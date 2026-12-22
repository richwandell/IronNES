use crate::cartridge::Cartridge;

#[test]
fn test_read_cartridge_header() {
    let cart = Cartridge::new("assets/nestest.nes");

    assert_eq!(cart.n_mapper_id, 0);
    assert_eq!(cart.n_prgbanks, 1);
}

#[test]
fn test_rejects_bad_files() {
    assert!(Cartridge::from_bytes(b"hello").is_err());
    assert!(Cartridge::from_bytes(b"NES\x1a\x01\x01\0\0\0\0\0\0\0\0\0\0").is_err());
}
