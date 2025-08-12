# Rust‑Embedded Starter for the SPC58NN84E7

*A minimal, cross‑platform Rust project targeting an AEC‑Q100 qualified automotive microcontroller.*

----

## 📦 Project Overview

This repository contains a bare‑metal Rust application that runs on the **SPC58NN84E7** (an AEC‑Q100‑qualified automotive MCU).
It replaces the original STM32H7‑based firmware and demonstrates:

- **Cross‑compilation** to a custom ARM‑Cortex‑M target.
- **Hardware‑agnostic abstraction** using a HAL‑like interface.
- **OTA/flash** via OpenOCD/JLink.
- **Unit‑testing** with ```cargo test``` (simulated on the host).

    ### Why this project?

    Automotive developers often need to migrate code from STM32 to a different MCU while keeping the Rust ecosystem. This repo shows how to set up the toolchain, target specification, and basic project layout for such a migration.

----

## ⚙️ Prerequisites

|Component  |Minimum Version    |Install Command|
|:---       |:---               |:---           |
|Rust|1.75+ (nightly recommended)|  |
|Rust Target|(custom spec)|     |
C/C++ Toolchain|GNU Arm Embedded (or vendor toolchain)|(macOS) (Ubuntu)|
|OpenOCD|0.12+| |
|JLink|6.1+ (optional)|Download from Segger website|
|git|any|   |
|Cargo|bundled with Rust|   |

> **Tip:** Create a ```.cargo/config.toml``` to set the default target and runner:

```Toml
[build]
target = "spc58nn84e7"

[target.spc58nn84e7]
runner = "openocd -f interface/jlink.cfg -f target/spc58nn84e7.cfg"

```
----

## 🚀 Building the Firmware

```bash
# Ensure the target spec is installed
rustup target add spc58nn84e7

# Build for release
cargo build --release
```
The binary will be located at:

```target/spc58nn84e7/release/your_project_name```
----

## 🔌 Flashing / Running

The following assumes you’re using OpenOCD with a Segger J-Link interface.
Adjust the ```runner``` in ```.cargo/config.toml``` for your hardware.

```bash
    cargo run
```
or, to flash manually:

```bash
openocd -f interface/jlink.cfg -f target/spc58nn84e7.cfg -c "program target/spc58nn84e7/release/your_project_name verify reset exit"
```

----

## 🧪 Testing

Unit tests run on the host (no MCU required).

```Bash
cargo test
```

### Hardware Tests:
For integration tests that run on the target, use the ```--target flag and a custom test harness (see tests/hardware_tests.rs```).


----

## 📁 Project Structure

```bash
.
├─ .cargo/
│   └─ config.toml          # Default target & runner
├─ targets/
│   └─ spc58nn84e7.json     # Custom LLVM target spec
├─ src/
│   ├─ main.rs              # Entry point
│   ├─ lib.rs               # Public API & HAL abstractions
│   └─ hal/                 # Hardware‑specific modules
├─ tests/
│   └─ integration.rs       # MCU‑side tests
├─ Cargo.toml
└─ README.md
```

----

## 📚 Documentation

- **Target Specification** – see ```targets/spc58nn84e7.json```.
- **HAL Overview** – check the ```hal/``` directory for register abstractions.
- **Linker Script** – ```linker_script.ld``` (adjust memory regions for your board).
- **Toolchain** – ```rust-toolchain.toml``` pins the nightly channel.

----

## 🤝 Contributing

Pull requests are welcome!  
When submitting a PR:

1. **Explain the problem** you’re solving (issue or feature).
2. **Follow the coding style** (use ```rustfmt```, run ```cargo clippy```).
3. **Add or update tests** to cover new functionality.
4. **Update the README** if you add new features or dependencies.

----

## 📄 License

This project is licensed under the MIT License – see the [LICENSE]() file for details.

----

## 📞 Contact

- Project Lead: [Samad Ariyan](samadariyan74@gmail.com)
- GitHub Discussions: [SPC58NN84E7](https://github.com/your-org/spc58nn84e7-rust/discussions).  

Happy hacking!
