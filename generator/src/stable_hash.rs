// A hash of `text` that will never change, for seeding random draws. The standard library's hashes
// may change between Rust releases, which would change every draw that they seed. This one is
// FNV-1a, a widely used hash that takes just a few lines to write out.
pub fn stable_hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}
