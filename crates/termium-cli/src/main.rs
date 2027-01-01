use std::env;
use termium_core::TINY_RAM_LIMIT;
use termium_linux::{KernelApi, ProcSysKernel};
use termium_memory::TinyArena;

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref().unwrap_or("tfetch") {
        "tfetch" | "fastfetch" => tfetch(),
        "memstat" => memstat(),
        "kernel" => kernel_info(),
        "beep" => {
            let hz = args.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(440);
            let ms = args.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(200);
            if !(20..=20_000).contains(&hz) || ms > 60_000 {
                eprintln!("usage: termium beep <20..20000 Hz> <0..60000 ms>");
                std::process::exit(2);
            }
            println!("beep request validated: {hz} Hz for {ms} ms (no host tone backend configured)");
        }
        other => {
            eprintln!("unknown command: {other}");
            eprintln!("commands: tfetch, memstat, kernel, beep");
            std::process::exit(2);
        }
    }
}

fn tfetch() {
    let kernel = ProcSysKernel;
    let release = kernel.kernel_release().unwrap_or_else(|_| "unavailable".to_owned());
    println!("  /\\_/\\   termium-OS");
    println!(" ( o.o )  Rust CLI prototype");
    println!("  > ^ <   kernel: {release}");
    println!("          tiny budget: {TINY_RAM_LIMIT} bytes (bare-metal only)");
}

fn memstat() {
    let arena = TinyArena::new();
    println!(
        "tiny-24k: limit={} used={} free={}",
        arena.capacity(),
        arena.used(),
        arena.free()
    );

    let kernel = ProcSysKernel;
    match kernel.memory_snapshot() {
        Ok(snapshot) => println!(
            "linux: total={} available={} used={} pressure={:?}",
            snapshot.total_bytes,
            snapshot.available_bytes,
            snapshot.used_bytes(),
            snapshot.pressure()
        ),
        Err(error) => eprintln!("linux memory telemetry unavailable: {error}"),
    }
    println!("linux page compression: not active (userspace telemetry only)");
}

fn kernel_info() {
    let kernel = ProcSysKernel;
    match kernel.kernel_release() {
        Ok(release) => println!("Linux kernel release: {release}"),
        Err(error) => {
            eprintln!("cannot read kernel release: {error}");
            std::process::exit(1);
        }
    }
    match kernel.network_interfaces() {
        Ok(interfaces) => println!("network interfaces: {}", interfaces.join(", ")),
        Err(error) => eprintln!("network interfaces unavailable: {error}"),
    }
}
