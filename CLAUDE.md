# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

This repository contains ESP32 embedded development projects. The primary project is `helloworld/`, a bare-metal Rust firmware targeting `xtensa-esp32-none-elf` using `esp-hal`. There is also a `risc-v/` directory for RISC-V architecture study notes.

## Projects

### `helloworld/` — ESP32 bare-metal firmware (Rust)

See `helloworld/CLAUDE.md` for detailed project-specific guidance.

**Quick reference:**
```sh
cd helloworld
cargo build              # build (debug, opt-level="s")
cargo build --release    # build (release, LTO)
cargo run                # flash + serial monitor (device must be connected via USB)
cargo clippy             # lint
cargo check              # type-check without building
```

All cargo commands use the `esp` toolchain channel (Espressif's Xtensa Rust fork) and build `core` from source via `build-std = ["core"]`.

### `risc-v/` — RISC-V study notes

Reference material only, no buildable code.

## Key things to know

- This is a `no_std` / `no_main` embedded environment — there is no standard library, no heap by default, and no OS
- The `esp` Rust toolchain is required (installed via `espup`, not standard `rustup` channels)
- `espflash` CLI tool is required for flashing firmware to the device
- Rust edition 2024, minimum rust version 1.88