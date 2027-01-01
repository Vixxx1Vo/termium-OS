#![cfg_attr(not(feature = "std"), no_std)]

pub const ARENA_BYTES: usize = 24_576;

pub struct TinyArena {
    storage: [u8; ARENA_BYTES],
    used: usize,
}

impl TinyArena {
    pub const fn new() -> Self { Self { storage: [0; ARENA_BYTES], used: 0 } }
    pub const fn capacity(&self) -> usize { self.storage.len() }
    pub const fn used(&self) -> usize { self.used }
    pub const fn free(&self) -> usize { self.capacity() - self.used }
    pub fn reserve(&mut self, bytes: usize) -> Result<&mut [u8], ArenaError> {
        let end = self.used.checked_add(bytes).ok_or(ArenaError::OutOfMemory)?;
        if end > ARENA_BYTES { return Err(ArenaError::OutOfMemory); }
        let start = self.used;
        self.used = end;
        Ok(&mut self.storage[start..end])
    }
    pub fn reset(&mut self) { self.used = 0; }
}
impl Default for TinyArena { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArenaError { OutOfMemory }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PressureLevel { Normal, Warning, Critical }

pub fn pressure_level(available_bytes: u64, total_bytes: u64) -> PressureLevel {
    if total_bytes == 0 { return PressureLevel::Critical; }
    let percent = available_bytes.saturating_mul(100) / total_bytes;
    if percent < 5 { PressureLevel::Critical }
    else if percent < 15 { PressureLevel::Warning }
    else { PressureLevel::Normal }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hard_limit_is_enforced() {
        let mut arena = TinyArena::new();
        assert_eq!(arena.reserve(ARENA_BYTES).unwrap().len(), ARENA_BYTES);
        assert_eq!(arena.reserve(1), Err(ArenaError::OutOfMemory));
    }
    #[test]
    fn pressure_thresholds() {
        assert_eq!(pressure_level(4, 100), PressureLevel::Critical);
        assert_eq!(pressure_level(10, 100), PressureLevel::Warning);
        assert_eq!(pressure_level(30, 100), PressureLevel::Normal);
    }
}
