# Linux kernel integration

termium-OS uses an upstream Linux kernel; it does not fork or reimplement the kernel.

The initial integration target is **Linux 7.3.11**. The kernel source is intentionally not vendored into this repository. A reproducible image pipeline must pin the upstream stable tag, verify the upstream signature/checksum, select a per-architecture defconfig, and record the exact toolchain.

Kernel release reference: https://www.kernel.org/

The userspace compatibility layer must rely on documented Linux userspace interfaces. It must not depend on private kernel symbols or assume that sysfs is a substitute for USB, Wi-Fi, Bluetooth, audio, or networking protocols.

No bootable ISO is claimed by this scaffold. GRUB and U-Boot image generation will be added only with tested machine configurations and QEMU/board boot tests.
