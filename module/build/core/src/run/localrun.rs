//! Local Run: run the project on real devices with the Flutter SDK installed on this computer.
//! Steps and wording follow the original's Local Run (RunnerDialog: Setup Flutter, Flutter Doctor,
//! Code Export, Configure IDE, run on devices; see MECHANICS.md).


/// FNV-1a over the Podfile's bytes, as hex (the original's hash function isn't readable; estimated).
pub fn podfile_hash(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}
