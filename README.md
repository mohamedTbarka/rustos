# Tiny Rust OS (x86_64)

A minimal x86_64 kernel that prints text to the VGA text buffer. Built in Rust `no_std` with a custom target and booted via QEMU.

## Prerequisites
- Rust nightly toolchain (with `rust-src` and `llvm-tools-preview` components)
- `bootimage` cargo subcommand
- QEMU (e.g., `qemu-system-x86_64`)

## Setup

```bash
# 1) Ensure you have Rust installed
curl https://sh.rustup.rs -sSf | sh

# 2) Use nightly and install components (this repo pins nightly via rust-toolchain.toml)
rustup toolchain install nightly --component rust-src --component llvm-tools-preview

# 3) Install bootimage (builds a bootable disk image)
cargo install bootimage

# 4) Install QEMU (Linux Debian/Ubuntu example)
sudo apt-get update && sudo apt-get install -y qemu-system-x86
```

## Build & Run

```bash
# Build a bootable image
cargo bootimage

# Run in QEMU (uses .cargo/config runner)
cargo run
```

You should see `Hello, OS World!` in a QEMU window.

## Project Layout
- `src/main.rs`: Kernel entry point (`_start`) and minimal VGA text output.
- `x86_64-blog_os.json`: Custom target specification for `no_std` kernel.
- `.cargo/config.toml`: Instructs Cargo to build for our custom target and use `bootimage` as runner.
- `rust-toolchain.toml`: Pins nightly and required components.
- `Cargo.toml`: Crate configuration and dependencies.
