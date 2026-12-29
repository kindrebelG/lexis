//! Short names for texts, the same on every run and every host.

/// FNV-1a: a short, stable name for some text. Not a security hash.
pub fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}
