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

use std::fs::File;
use std::process::{Child, Command, ExitStatus, Stdio};
use termium_core::{Pipeline, SimpleCommand};

pub enum PipelineExecution {
    Foreground(Vec<ExitStatus>),
    Background(Vec<Child>),
}

/// Spawn a parsed pipeline without invoking a shell. Arguments are passed directly to exec,
/// so metacharacters cannot trigger shell expansion or command substitution.
pub fn execute_pipeline(pipeline: &Pipeline) -> io::Result<PipelineExecution> {
    let mut children: Vec<Child> = Vec::with_capacity(pipeline.commands.len());

    for (index, stage) in pipeline.commands.iter().enumerate() {
        let is_first = index == 0;
        let is_last = index + 1 == pipeline.commands.len();
        let program = stage.program().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "pipeline stage has no program")
        })?;

        let mut command = Command::new(program);
        for argument in stage.args.iter().skip(1) {
            command.arg(argument);
        }

        if is_first {
            if let Some(path) = &stage.stdin {
                command.stdin(Stdio::from(File::open(path.as_str())?));
            }
        } else {
            let previous = children.last_mut().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "missing previous pipeline process")
            })?;
            let stdout = previous.stdout.take().ok_or_else(|| {
                io::Error::new(io::ErrorKind::BrokenPipe, "previous process has no piped stdout")
            })?;
            command.stdin(Stdio::from(stdout));
        }

        if is_last {
            if let Some(path) = &stage.stdout {
                command.stdout(Stdio::from(File::create(path.as_str())?));
            }
        } else {
            command.stdout(Stdio::piped());
        }

        children.push(command.spawn()?);
    }

    if pipeline.background {
        Ok(PipelineExecution::Background(children))
    } else {
        let mut statuses = Vec::with_capacity(children.len());
        for mut child in children {
            statuses.push(child.wait()?);
        }
        Ok(PipelineExecution::Foreground(statuses))
    }
}

pub fn wait_background(mut children: Vec<Child>) -> io::Result<Vec<ExitStatus>> {
    let mut statuses = Vec::with_capacity(children.len());
    for child in &mut children {
        statuses.push(child.wait()?);
    }
    Ok(statuses)
}

/// Utility for callers that construct commands programmatically.
pub fn simple_command(program: &str, arguments: &[&str]) -> io::Result<SimpleCommand> {
    let mut args = heapless::Vec::new();
    let mut first = heapless::String::new();
    first.push_str(program).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "program name too long"))?;
    args.push(first).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too many arguments"))?;
    for argument in arguments {
        let mut value = heapless::String::new();
        value.push_str(argument).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "argument too long"))?;
        args.push(value).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too many arguments"))?;
    }
    Ok(SimpleCommand { args, stdin: None, stdout: None })
}
