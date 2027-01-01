# termium-OS

Rust-based CLI operating-system project with two separate execution domains:

- **Linux userspace**: statically linkable userspace tools running on upstream Linux.
- **Bare-metal runtime**: a `no_std`, allocation-free core for embedded targets.

> Status: early prototype. Build targets are not proof of board-level support; a target is supported only when its HAL and hardware tests exist.

## Design contract

- `tiny-24k` limits the core's statically accounted runtime state to 24,576 bytes. It does not cap Linux kernel memory or total host RAM.
- Linux is not reimplemented. Linux adapters use procfs, sysfs, netlink, ioctl and device nodes.
- `x32` is the x86-64 ILP32 ABI, not a CPU architecture and not a synonym for i686.
- Embedded HALs are target-gated. Unsupported operations return errors.
- The memory crate provides bounded accounting and a userspace pressure-policy model; it does not claim XNU kernel page-compression parity.

## Workspace

- `termium-core`: fixed-capacity parser and command representation plus a small allocation-free shell lexer.
- `termium-cli`: host CLI prototype (`tfetch`, `memstat`, `kernel`, `beep` validation).
- `termium-linux`: safe procfs/sysfs adapter behind a `KernelApi` trait.
- `tpkg`: architecture-aware repository selection and streaming SHA-256 verification.
- `termium-hal`: small platform-neutral peripheral traits.
- `termium-memory`: 24 KiB arena accounting and Linux pressure policy model.

## Quick start

```sh
cargo test --workspace
cargo run -p termium-cli -- tfetch
cargo run -p termium-cli -- memstat
cargo run -p termium-cli -- kernel
just test
```

For embedded targets, install the relevant Rust target and build the no-default-features core. Rust target availability does not imply a complete board support package.

## Kernel policy

The Linux image builder must consume an independently pinned upstream kernel source tree and configuration. It never fabricates a kernel version string. Release support is declared only after reproducible build and boot tests.

## Package security

SHA-256 checks integrity against a trusted manifest; it does not authenticate a publisher. Production repositories must additionally sign metadata and enforce HTTPS.

## License

Apache-2.0. Third-party dependencies retain their own licenses.
