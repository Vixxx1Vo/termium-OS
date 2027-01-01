use std::env;
use termium_core::TINY_RAM_LIMIT;
use termium_memory::TinyArena;

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref().unwrap_or("tfetch") {
        "tfetch" | "fastfetch" => tfetch(),
        "memstat" => memstat(),
        "beep" => {
            let hz = args.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(440);
            let ms = args.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(200);
            if !(20..=20_000).contains(&hz) || ms > 60_000 {
                eprintln!("usage: termium beep <20..20000 Hz> <0..60000 ms>");
                std::process::exit(2);
            }
            println!("beep request validated: {hz} Hz for {ms} ms (host backend not enabled)");
        }
        other => {
            eprintln!("unknown command: {other}");
            eprintln!("commands: tfetch, memstat, beep");
            std::process::exit(2);
        }
    }
}

fn tfetch() {
    println!("  /\\_/\\   termium-OS");
    println!(" ( o.o )  Rust CLI prototype");
    println!("  > ^ <   profile: host");
    println!("          tiny budget: {TINY_RAM_LIMIT} bytes (bare-metal only)");
}

fn memstat() {
    let arena = TinyArena::new();
    println!("tiny-24k: limit={} used={} free={}", arena.capacity(), arena.used(), arena.free());
    println!("linux-pressure: userspace policy model; kernel page compression not active");
}
