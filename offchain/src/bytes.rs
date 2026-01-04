use rand::{TryRngCore, rngs::OsRng};

pub fn generate() -> [u8; 32] {
    let mut b = [0u8; 32];
    OsRng.try_fill_bytes(&mut b).unwrap();
    b
}
