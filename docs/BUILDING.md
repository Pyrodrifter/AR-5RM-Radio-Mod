# Building from source

[Back to the README](../README.md)

For developers.

### Build the firmware, simulator and emulator

The [firmware source](../UV-5RM%20Custom%20Firmware/firmware-source/) includes the
firmware and apps. Install [Rust](https://rustup.rs) and the `thumbv7em-none-eabi`
target. Run the commands from `UV-5RM Custom Firmware` and keep `--target-dir`
short to avoid linker path limits on Windows.

```
cargo build --release --manifest-path firmware-source/Cargo.toml --config firmware-source/.cargo/config.toml --target-dir C:/t/fw
py source-changes/elf2bin.py C:/t/fw/thumbv7em-none-eabi/release/bf5rh-fw fw.bin
```

For AR-5RM NRF, use Rust 1.99.1, add `--features ar5rm-nrf,ar5rm-nrf-bench-full-power`
to the Cargo command (`ar5rm-nrf` alone transmits on Low only), and set the size flags in the same PowerShell session before building.

```powershell
$env:RUSTFLAGS = '-C link-arg=-Tlink.x -C link-arg=--icf=all -C llvm-args=-enable-machine-outliner=always'
```

Package the raw binary as a one-region application `.BF`. The wrapper takes
the path to a factory firmware collection and validates its encoder against
at least five `.BF` files in subdirectories of that collection.

```powershell
py source-changes\wrap_bf.py fw.bin fw.BF PATH_TO_FACTORY_IMAGES
```

`source-changes` holds the patches against upstream and the PC tools. `source-changes/simulator` runs
the apps against a simulated radio, with no hardware needed:

```
cargo build --release --manifest-path source-changes/simulator/Cargo.toml --target x86_64-pc-windows-msvc --target-dir C:/t/sim
C:/t/sim/x86_64-pc-windows-msvc/release/sim.exe out-folder skull_logo.rgb565
```

The output folder has to exist. The simulator only checks logic, so it can't prove how a real radio
behaves on the air.

See the [screen emulator guide](../UV-5RM%20Custom%20Firmware/source-changes/emulator/README.md)
for an interactive preview of the radio UI and controls.

## Changes from upstream

### Merged on December 20, 2026

Merged from the upstream UV-5RM project, adapted for the AR-5RM:

- **TEXT Device ID:** set a name under `SETTINGS` → `SYSTEM` → `DEVICE ID` and every message
  you send ends with it, like `ON MY WAY -KYLE`. Your CPS drafts still work.
- **TEXT no longer transmits when opened:** the app loader now clears all of an app's memory.
- **TEXT on a side key:** `SETTINGS` → `KEYS` → `TEXT` opens it; press the key again to go back.
- **DAY/NIGHT key fixed:** it now appears in `KEYS` (it was missing from the Settings app), and
  `NONE` shows only once.
- **Adjacent-channel fix:** AFC is off, so a strong signal 12.5 kHz away no longer comes through,
  and narrow mode uses a tighter filter.
- **No earpiece drilling** while receiving, the radio **receives from power-on**, and leaving
  `SPECTRUM` or `BAND SWEEP` resets the receiver gain.
- **Mic gain** setting and per-channel **scramble** (receive) from the upstream Settings.
- New lab apps **SCRAMBLE LAB** and **TX LAB** (`apps/`), not installed by default.
- About 1 KB of firmware space freed on the AR-5RM build.

The AR-5RM keeps its own AM path, AGC and channel-plan modes (the FD6818 is BK4819-class, and
upstream's PC-defined bands need its channels page). These changes are built and pass the
simulator, but haven't been tested on the air yet.
