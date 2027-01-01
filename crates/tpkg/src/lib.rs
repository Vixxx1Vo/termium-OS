use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageTarget {
    I686, X86_64, X32Abi, Armv7, Aarch64, Riscv32, Riscv64, EspXtensa, EspRiscV,
}

impl PackageTarget {
    pub const fn key(self) -> &'static str {
        match self {
            Self::I686 => "i686",
            Self::X86_64 => "x86_64",
            Self::X32Abi => "x32",
            Self::Armv7 => "armv7",
            Self::Aarch64 => "aarch64",
            Self::Riscv32 => "riscv32",
            Self::Riscv64 => "riscv64",
            Self::EspXtensa => "esp-xtensa",
            Self::EspRiscV => "esp-riscv",
        }
    }
}

pub struct Mirrors<'a> {
    pub i686: &'a str,
    pub x86_64: &'a str,
    pub x32: &'a str,
    pub armv7: &'a str,
    pub aarch64: &'a str,
    pub riscv32: &'a str,
    pub riscv64: &'a str,
    pub esp_xtensa: &'a str,
    pub esp_riscv: &'a str,
}

impl<'a> Mirrors<'a> {
    pub fn endpoint(&self, target: PackageTarget) -> &'a str {
        match target {
            PackageTarget::I686 => self.i686,
            PackageTarget::X86_64 => self.x86_64,
            PackageTarget::X32Abi => self.x32,
            PackageTarget::Armv7 => self.armv7,
            PackageTarget::Aarch64 => self.aarch64,
            PackageTarget::Riscv32 => self.riscv32,
            PackageTarget::Riscv64 => self.riscv64,
            PackageTarget::EspXtensa => self.esp_xtensa,
            PackageTarget::EspRiscV => self.esp_riscv,
        }
    }
}

/// Incremental SHA-256 verifier. Feed network chunks as they arrive; no package-sized buffer is needed.
pub struct StreamVerifier {
    hasher: Sha256,
    expected: [u8; 32],
}

impl StreamVerifier {
    pub fn new(expected: [u8; 32]) -> Self { Self { hasher: Sha256::new(), expected } }
    pub fn update(&mut self, chunk: &[u8]) { self.hasher.update(chunk); }
    pub fn finish(self) -> bool {
        let digest = self.hasher.finalize();
        digest.as_slice() == self.expected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selects_independent_mirrors() {
        let m = Mirrors { i686:"https://i686.invalid", x86_64:"https://x64.invalid", x32:"https://x32.invalid", armv7:"https://armv7.invalid", aarch64:"https://arm64.invalid", riscv32:"https://rv32.invalid", riscv64:"https://rv64.invalid", esp_xtensa:"https://xtensa.invalid", esp_riscv:"https://esprv.invalid" };
        assert_eq!(m.endpoint(PackageTarget::X32Abi), "https://x32.invalid");
    }
    #[test]
    fn verifies_streamed_digest() {
        let expected: [u8;32] = Sha256::digest(b"termium").into();
        let mut v = StreamVerifier::new(expected);
        v.update(b"ter");
        v.update(b"mium");
        assert!(v.finish());
    }
}
