# UV-21R bring-up probe

A small ARMv6-M program for the application slot (0x08001000) that reports over the programming
cable (USART1 PA9/PA10, 115200 8N1). `src/main.rs` is round 3: an automatic search for the FD6818 and
ST7735 pins. Round 1 (register snapshot and key watch) and round 2 (NOR JEDEC ID and an LCD colour
sweep) were not kept as separate files; their helpers are still in `main.rs` and their results are
in `../RESEARCH.md`.

It only reads the chips. It never writes the RF chip or the NOR, and never transmits.

```
cargo +1.99.1 build --release --offline --target thumbv6m-none-eabi --target-dir C:/t/diag-tgt
python "../../UV-5RM Custom Firmware/source-changes/elf2bin.py" C:/t/diag-tgt/thumbv6m-none-eabi/release/uv21diag diag.bin
python "../../UV-5RM Custom Firmware/source-changes/wrap_bf.py" diag.bin DIAG.BF C:/t/ar5rm-references/factory_firmware
```

Build with `RUSTFLAGS="-C link-arg=-Tlink.x"`. Flash it with `flash_bf.py` like any `.BF`, then
listen on the port.
