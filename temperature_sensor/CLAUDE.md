# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

Bare-metal Rust firmware for the ESP32 microcontroller using `esp-hal`. Targets `xtensa-esp32-none-elf` (no_std, no_main). Uses the `esp` Rust toolchain (Xtensa fork), not stable/nightly.

## Commands

**Build:**
```sh
cargo build
cargo build --release
```

**Flash and monitor (requires device connected via USB):**
```sh
cargo run
```
This invokes `espflash flash --monitor --chip esp32` automatically via `.cargo/config.toml`.

**Lint:**
```sh
cargo clippy
```

**Check without building:**
```sh
cargo check
```

## Architecture

- `src/bin/main.rs` — entry point, annotated with `#[main]` (from `esp-hal`), runs in a `loop {}` forever (`-> !`)
- `src/lib.rs` — library root (`#![no_std]`), currently minimal
- `build.rs` — links `linkall.x` and installs an error-handling script to give friendly hints for common linker errors (missing defmt, esp-alloc, etc.)

### Key constraints

- `#![no_std]` and `#![no_main]` throughout — no standard library
- `clippy::mem_forget` and `clippy::large_stack_frames` are denied; esp-hal types must not be forgotten (they hold DMA buffers, etc.)
- Stack size threshold is 1024 bytes (enforced by `.clippy.toml`)
- `opt-level = "s"` in both dev and release profiles (debug builds are too slow otherwise)
- `esp_bootloader_esp_idf::esp_app_desc!()` macro is required for the esp-idf bootloader app descriptor
- `build-std = ["core"]` in `.cargo/config.toml` — `core` is compiled from source since no prebuilt sysroot exists for Xtensa

### Toolchain

The `esp` channel (`rust-toolchain.toml`) is the Espressif fork of Rust with Xtensa target support. Standard `rustup` channels do not support `xtensa-esp32-none-elf`. Rust edition is 2024 (requires rust ≥1.88).

### Async runtime

Uses `esp-rtos` as the async executor. The entry point is `#[main] async fn main() -> !`. This enables `.await` on async peripheral drivers (e.g., I2C, SPI).

### Logging

Serial output uses `esp-println` with the `log` crate facade. The logger is initialized via `esp_println::logger::init_logger_from_env()`, so log level is controlled by the `ESP_LOG` env var at runtime. Use `log::info!`, `log::debug!`, etc. — not `println!`.

### Dependencies

- `esp-hal ~1.0` — hardware abstraction layer for ESP32 peripherals
- `esp-rtos` — async executor / RTOS integration (provides `#[main]` macro for async entry)
- `esp-bootloader-esp-idf 0.4.0` — app descriptor for esp-idf bootloader compatibility
- `critical-section 1.2` — portable critical section primitives
- `esp-println 0.14` — UART serial output, bridges `log` crate to ESP32 serial
- `log 0.4` — logging facade (use this for all output)
- `ssd1306 0.10` (async feature) — driver for SSD1306 OLED displays over I2C
- `embedded-graphics 0.8` — 2D graphics primitives for embedded displays
