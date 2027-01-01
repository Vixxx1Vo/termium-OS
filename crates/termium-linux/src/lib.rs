use std::fs;
use std::io;
use std::path::{Component, Path};

use termium_memory::{pressure_level, PressureLevel};

pub trait KernelApi {
    fn kernel_release(&self) -> io::Result<String>;
    fn memory_snapshot(&self) -> io::Result<MemorySnapshot>;
    fn read_sysfs(&self, relative_path: &Path) -> io::Result<String>;
    fn network_interfaces(&self) -> io::Result<Vec<String>>;
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MemorySnapshot {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

impl MemorySnapshot {
    pub fn pressure(&self) -> PressureLevel {
        pressure_level(self.available_bytes, self.total_bytes)
    }

    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.available_bytes)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ProcSysKernel;

impl KernelApi for ProcSysKernel {
    fn kernel_release(&self) -> io::Result<String> {
        fs::read_to_string("/proc/sys/kernel/osrelease").map(|s| s.trim().to_owned())
    }

    fn memory_snapshot(&self) -> io::Result<MemorySnapshot> {
        let contents = fs::read_to_string("/proc/meminfo")?;
        parse_meminfo(&contents).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "MemTotal or MemAvailable missing")
        })
    }

    fn read_sysfs(&self, relative_path: &Path) -> io::Result<String> {
        if relative_path.components().any(|c| !matches!(c, Component::Normal(_))) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "sysfs path must be relative and traversal-free"));
        }
        fs::read_to_string(Path::new("/sys").join(relative_path))
    }

    fn network_interfaces(&self) -> io::Result<Vec<String>> {
        let mut names = fs::read_dir("/sys/class/net")?
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect::<Vec<_>>();
        names.sort();
        Ok(names)
    }
}

pub fn parse_meminfo(input: &str) -> Option<MemorySnapshot> {
    let mut total_kib = None;
    let mut available_kib = None;

    for line in input.lines() {
        let (key, value) = line.split_once(':')?;
        let kib = value.split_whitespace().next()?.parse::<u64>().ok()?;
        match key {
            "MemTotal" => total_kib = Some(kib),
            "MemAvailable" => available_kib = Some(kib),
            _ => {}
        }
    }

    Some(MemorySnapshot {
        total_bytes: total_kib?.checked_mul(1024)?,
        available_bytes: available_kib?.checked_mul(1024)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_linux_meminfo_units() {
        let snapshot = parse_meminfo("MemTotal:       1000 kB\nMemFree: 200 kB\nMemAvailable: 400 kB\n").unwrap();
        assert_eq!(snapshot.total_bytes, 1_024_000);
        assert_eq!(snapshot.available_bytes, 409_600);
        assert_eq!(snapshot.pressure(), PressureLevel::Warning);
    }

    #[test]
    fn rejects_incomplete_meminfo() {
        assert!(parse_meminfo("MemTotal: 1024 kB\n").is_none());
    }

    #[test]
    fn rejects_sysfs_path_traversal() {
        let kernel = ProcSysKernel;
        let result = kernel.read_sysfs(Path::new("../proc/version"));
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }
}
