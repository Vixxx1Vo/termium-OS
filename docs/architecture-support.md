# Architecture support policy

A target is not considered supported merely because a Rust target triple exists.

| Family | Build class | Current status |
|---|---|---|
| i686 / x86 | Linux userspace | core cross-check configured |
| x86_64 | Linux userspace | host and cross-check configured |
| x32 | x86-64 ILP32 ABI | package target model only; ABI toolchain/link tests required |
| ARMv7 | Linux userspace | core cross-check configured |
| AArch64 / ARMv8-A | Linux userspace | core cross-check configured |
| RISC-V 32-bit | bare metal | core cross-check configured |
| RISC-V 64-bit | Linux userspace | core cross-check configured |
| ESP32 / ESP32-S2 / ESP32-S3 | Espressif toolchain | HAL interface only; board ports required |
| ESP8266 / ESP8285 / ESP32-C* / ESP32-H* / ESP32-P4 / ESP32-S31 | Espressif toolchain | per-chip validation required |
| UTM SE iPhone 12 | emulated x86 guest | image and serial boot profile not yet implemented |

The ESP family spans Xtensa and RISC-V cores; it is not one target architecture. The x32 ABI runs on x86-64-capable CPUs and is not equivalent to 32-bit i686.
