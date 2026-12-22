# Baofeng UV-21R (NRF) — hardware research and firmware port

Written 2026-12-20. **Update, same day:** the user flashed the UV-21R. Its stock application is
gone; the KDH bootloader is untouched and always re-enters flash mode. The probe results in
"Bring-up on hardware" below replace the guesses about the MCU, LCD, keys and NOR. The custom
firmware now receives, and "Pin map" below replaces every pin guess in this document.

Legend: **CONFIRMED** = seen directly (photo, a byte-for-byte comparison, or a protocol reply).
**LIKELY** = strong indirect evidence. **GUESS** = assumed from the AR-5RM and not checked.

## Pin map (2026-12-21, measured on the radio)

| Function | UV-21R | How it was found |
|---|---|---|
| RF chip (ID `4819`) | SCK **PB5**, SDIO **PB6**, LE **PB3** | bus search; receives |
| FM chip (RDA5807, ID `5804`) | SCL **PA4**, SDA **PB6** (shared with the RF chip) | bus search; a station was heard |
| Speaker amp | **PB2**, active high | heard |
| Torch | **PB7**, active high | seen |
| LCD | SCK PB13, MOSI PB15, DC PC15, CS PB12, reset **PB8**, backlight PF7 | search, seen |
| Red / green LED | RF chip **GPIO5 / GPIO4** (REG 0x33), not MCU pins | seen |
| Keypad columns | **PB4, PB10, PB11, PB9** | key log |
| Keypad rows | **PF6** UP DOWN MENU EXIT, **PC13** 1 2 3 \*, **PC14** 4 5 6 0, **PB14** 7 8 9 # | key log |
| Side keys | ground a row: top PC14, middle PB14, bottom PF6 | key log |
| PTT | PA10 | press count |
| Knob switch | **PA15** low = on, high = off | log |
| Power hold | **PA8** | log, see below |
| NOR | PA5/PA6/PA7, CS **PA2**, 2 MB | TEST7 tried the pins one by one: the ID comes back with PA2 low and not with it high |

- **Power off:** with the knob off, PA8 high alone keeps the radio on. In both runs of probe 15 it
  survived PB0 being dropped for 2.5 s and died right after PA8 was dropped. The firmware drops PA8
  after saving. The user confirmed that switching off and on works.
- **VFO, A/B and centre OK keys:** on **PB0**, the fifth keypad line: VFO/MR = row PC13, OK = PC14, A/B = PB14.
  Earlier scans left PB0 out because the bootloader drives it high and it was taken for a power hold.
- **Band switches**, wired as on the UV-K6: receive **PA14** (below 300 MHz) and **PA13** (above), transmit RF
  **GPIO3** (below) and **GPIO2** (above). Everything is off between the two, and PA13/PA14 must be off while
  transmitting. Measured on the radio (mean RSSI, dB): PA14 adds 18-21 at 88-163 MHz, PA13 adds 5-6 at
  430-470 MHz. Firmware up to TEST11 left both at their SWD defaults, so VHF receive was about 20 dB down.
- **AM is faint.** Airband opens the squelch (noise 37-48 with a signal, 47-60 idle, opening at 44 on
  level 3), but the audio is weak. The driver notes the same symptom on the BK4829, fixed there by
  the chip's own AM demodulator. A build that compares six AM setups by ear is ready but untested.
- **Transmit works** on VHF and UHF at low power (TEST12, 2026-12-22, into a dummy load; the user reports
  clean audio on both). PTT must be held 40 ms, because PA10 is also the cable's data line. Output power has
  not been measured.
- **Reference:** the board matches the UV-K6 / K61. Baofeng's vendor source
  ([cnt7/BAOFENG-UV-K6-Firmware](https://github.com/cnt7/BAOFENG-UV-K6-Firmware): `BSP/Board.c`,
  `BSP/BoardFun.c`, `Driver/keyboard.c`, `Driver/DevFD6818.c`) and
  [bf-k61-firmware-aura](https://github.com/sophiel-meow/bf-k61-firmware-aura) give every pin above. Its
  power tables are at the same flash addresses (0xF000 high, 0xF040 mid, 0xF080 low).

## Apps

Apps draw for 160x128. `src/app/portrait.rs` scales their rectangles, text and blits to 128x160 (x by
4/5, y by 5/4, with fonts that fit), and the native list was already portrait. All 19 apps open in
the emulator, which uses the same file. TEXT, SCRAMBLE LAB, TX LAB and APRS RX drive the RF chip's pins
themselves, so they need a UV-21R build: `sh build_apps.sh`. **Do not install their AR-5RM builds.**
No app has been installed on the radio yet.

## Summary

The UV-21R NRF is, as far as the evidence goes, the AR-5RM NRF board in a different case. It has the
same RF chip, the same stock firmware family, the same programming and bootloader protocols, the
same codeplug layout, and the same 1.77" panel, but mounted **portrait (128 wide x 160 tall)**
instead of landscape. It also has two keys the AR-5RM lacks: a **centre key in the arrow cluster**
and a **third side key**. What can't be confirmed without the radio is the MCU part and the GPIO
wiring, because the MCU carries a house marking and the stock firmware cannot be read.

## The unit examined

| Item | Value | Status |
|---|---|---|
| Label | Model UV-21R, FCC ID 2AJGM-UV21R, IC 25962-UV21R, HVIN UV21R, DC 7.4 V | CONFIRMED (user's photo) |
| Battery | BL-21UV, 8.4 V charge limit | CONFIRMED (photo) |
| Stock firmware at power-on | `UV21NRF v0.07` | CONFIRMED (Codex, mailbox #179, 2026-11-07) |
| Main board | silkscreen `BF_UV21_HD_V1.1  2023-12-28`; PCB laminate FCF-4 94V-0, UL E232205, date code 2530 | CONFIRMED (photos) |
| FCC grant | 2023-10-17, grantee PO Fung Electronic (HK), 136–174 and 400–520 MHz; internal photos, schematic, BOM and block diagram are confidential | CONFIRMED ([fccid.io](https://fccid.io/2AJGM-UV21R)) |

Don't confuse this unit with the **"UV-21R V2"** in [speters/BF-UV21R-inside](https://github.com/speters/BF-UV21R-inside).
That board uses an RDA1846 (AT1846-class) RF chip, a different design. The user's board is the
`_HD_` FD6818 ("NRF") variant.

## MCU

- **Package:** LQFP-48. CONFIRMED (photo).
- **Marking:** `S99?A-002` / `2525C`, with no vendor name. The fourth character is unclear in every
  photo and could be N, W or M. It is a house marking, not a catalogue part number. CONFIRMED (photo,
  also `chip-inspect.png` from Codex's session).
- **Part:** an Artery **AT32F421C8T7** (Cortex-M4, 64 KB flash, 16 KB RAM), the AR-5RM's MCU. LIKELY,
  not confirmed. The evidence:
  1. The bootloader speaks the same KDH frame protocol. Holding both side keys at power-on gave the
     reply `AA 01 06 0000 C414 EF`: handshake command 0x01, ACK 0x06, no data, and a CRC-16/XMODEM of
     0xC414, which checks against `crc_hqx(01 06 00 00)`. That is the frame `flash_bf.py` expects.
  2. The stock application runs the same programming protocol (`PROGRAMBFNORMALU`, model reply
     `UV21    +L00000`), and its version string `UV21NRF v0.07` follows the `%sNRF` format in the
     AR-5RM's `5RH_NRF_*.BF` factory images.
  3. The 33,664-byte stock settings image read from the UV-21R differs from the AR-5RM v0.22's in only
     **15 bytes**, and from the v0.21's in 16. The rest, including the factory SEA/AIS marine channel
     list, is byte-for-byte the same, so the codeplug and flash map are the same.
  4. The board has an LQFP-48 MCU in the same place relative to the FD6818 and the SOIC-8 NOR.
- **Flash and RAM:** assumed 64 KB / 16 KB, with a 4 KB KDH bootloader at 0x08000000 and the
  application at 0x08001000 (`memory.x`). GUESS until the MCU's ID is read.

## RF chip

- **FD6818** in QFN, marked `FD6818 / C541?3XA`. CONFIRMED (photos: the board close-ups and Codex's
  `rf-inspect.png`). The firmware's `ar5rm-nrf` FD6818 driver (chip ID 0x4819) applies. That this unit
  reports 0x4819 is a GUESS; only the running firmware can read it.

## Display

- **Size:** 1.77-inch TFT, per Baofeng and the manuals ([baofengradio.com](https://www.baofengradio.com/products/uv-21r),
  [manuals.plus](https://manuals.plus/asin/B0DB1B1PWH)). The UV-5RM/AR-5RM is also sold as 1.77".
- **Same panel, turned 90 degrees:** the user compared the two radios. The AR-5RM shows a polariser
  artefact when held normally and looks right when turned sideways; the UV-21R shows the same
  artefact in the matching orientation. So it is the same 128x160 panel, which the AR-5RM drives as
  160x128 landscape (MADCTL 0x60, MX|MV) and the UV-21R mounts portrait. LIKELY (user's observation).
- **Resolution:** 128x160, RGB565. LIKELY (follows from the above; 1.77" TFTs are almost always 128x160).
- **Controller:** ST7735-compatible, as on the AR-5RM. GUESS; the flex cable's part number would tell.
- **Interface and pins:** SPI on the top FFC (about 14 pins) next to the indicator LEDs. The pin
  assignments are assumed equal to the AR-5RM's: SPI2 SCK PB13, MOSI PB15, CS PB2, RST PB12, DC PB14,
  backlight PA4. GUESS.
- **Orientation:** the port uses MADCTL 0x00. If the picture comes up upside down, use 0xC0; if it is
  mirrored, use 0x40 or 0x80. GUESS.

## Keys, LEDs and I/O

The AR-5RM wiring from `firmware-source/src/board/*.rs`. Every row below is a GUESS for the UV-21R
unless marked otherwise.

| Function | AR-5RM | UV-21R |
|---|---|---|
| Keypad matrix | columns PB8–11 driven low in turn, rows PB3–6 read with pull-ups; phase 0 (no column) reads A/B, V/M, BAND, SIDE1 | same, GUESS |
| Side key 2 | PA15 to ground | GUESS |
| **Centre key (in the arrows)** | none | **exists (user)**; GPIO or matrix position unknown |
| **Side key 3** | none | **exists (user)**; GPIO unknown |
| PTT | PA10 | GUESS; a `RX/PTT` test pad is on the back of the board (photo) |
| TX / RX LEDs | PA13 / PA14 (also the SWD pins) | two small SMD LEDs at the top edge (photo); GPIO GUESS |
| Flashlight | PF7 | 5 mm clear LED at the top (photo); GPIO GUESS |
| Speaker amp enable | PB7, active high | GUESS. The 8-pin amp near the volume knob may be marked TDA2822; the photo is not clear enough |
| Power latch / power key | PF6 / PB0 | GUESS |
| Battery / VOX ADC | PA1 / PA0 analog | GUESS. The three R390 resistors near the battery contacts are visible |
| RF 3-wire bus | SCK PA2, SDIO PA3, LE PC13 | GUESS |
| FM broadcast chip | RDA5807 on a bit-banged bus (SCL PC15) | GUESS. An MSOP-10 on the back may be it; its marking is unreadable |
| SPI NOR | SPI1 PA5/6/7, CS PA8 (wrong, it is PA2) | SOIC-8 next to the MCU (photo). The settings layout matches, so the flash map matches (LIKELY). The NOR's size is unknown |
| Programming cable | Kenwood-style 2-pin, USART | same K-plug; the stock CPS protocol answered on COM7. CONFIRMED |

**Debug header:** five labelled pads on the back, `RST 3V3 DIO CLK GND`. CONFIRMED (photo). This is
almost certainly SWD, which gives a way to read the MCU's identity and, if read protection is off,
dump the stock firmware. Not tried: it needs an SWD probe and the user's go-ahead.

## Bootloader and the `.BF` flow

- **Entry:** hold both side keys while powering on. CONFIRMED (Codex).
- **Protocol:** KDH frames `AA cmd arg len16 data crc16 EF` at 115200 baud. Handshake ACK CONFIRMED;
  the update and package commands have not been tried.
- **`wrap_bf.py`:** its KDHT/RBGI XOR scheme was verified against the five 5RH factory images. No
  UV-21R `.BF` exists to check it against, so whether this bootloader expects the same scrambling is
  a GUESS. It is very likely, since everything else matches.
- **`flash_bf.py`:** its frame handling fits the observed reply. It writes only 0x08001000–0x08010000,
  so the bootloader would survive a bad image. But **without a stock UV-21R image, a bad flash cannot
  be undone** apart from flashing another custom build.
- `flash_bf.py --check-only` on the UV-21R build: passes (see below).

## Stock firmware: where to get it

- **No public download found.** Baofeng's [download area](https://www.baofengradio.com/pages/download)
  has the UV-21R manual and CPS but no firmware. A RadioReference thread
  ([Ver0.12 .hex](https://forums.radioreference.com/threads/baofeng-uv%E2%80%9121-gps-uv%E2%80%9121r-firmware-ver0-12-hex.490324/))
  asks for `UV-21R_Firmware_Ver0.12.hex` as a fix for a scrambled screen; no copy was posted, and the
  site's 503 errors blocked the full thread.
- **CPS:** `BAOFENG_UV-21R_CPS_20240902.zip` contains `T6UV Series EN CPS setup.exe`. It is a
  codeplug tool only. It is saved, unexecuted, in the ignored `backup/uv21r-20261107/`.
- **Other software:** CHIRP has no UV-21R driver; users report the UV-17Pro driver works
  ([CHIRP #10722](https://chirpmyradio.com/issues/10722), [#10581](https://chirp.danplanet.com/issues/10581),
  [WorldwideDX](https://www.worldwidedx.com/threads/baofeng-uv-21r-pro-ht.268040/)). RT Systems sells
  BAO-UV21. Users report firmware V0.08 and V0.11 on HW V01.
- **Backups held** (in ignored `UV-5RM Custom Firmware/backup/uv21r-20261107/`, read 2026-11-07):
  - `stock-settings.img` and its verify read, 33,664 bytes, SHA-256 `8d5ab2cf…3b09502`.
  - `stock-calibration-wire.img`, 448 bytes. Its values differ from both AR-5RMs', as expected for
    per-unit calibration.
  - **No application image.** The only route to one is SWD, if the MCU is not read-protected.

## The port (branch `uv-21r-nrf`)

The cargo feature **`uv21r-nrf`** turns on `ar5rm-nrf` and changes only the display geometry:

| File | Change |
|---|---|
| `firmware-source/Cargo.toml` | `uv21r-nrf = ["ar5rm-nrf"]` |
| `src/drivers/st7735.rs` | `WIDTH`/`HEIGHT` 128x160, MADCTL 0x00 |
| `src/ui/standby.rs` | layout constants moved into a cfg-selected `geom` module. Portrait gets smaller big digits (3-pixel dots), mode/power/tone details that wrap onto two lines, the S-meter value under the bar, a two-line standby panel, taller dual-watch blocks, and the header frequency cut to 3 decimals under dual watch |
| `src/ui/scan.rs` | shorter footer, placed from the bottom of the screen |
| `src/ui/cps.rs` | clears `SCREEN_W`x`SCREEN_H` instead of a hard-coded 160x128 |
| `src/flash_map.rs` | boot logo 128x160 (the same 40,960 bytes) |
| `source-changes/emulator` | feature `uv21r-nrf`: portrait screen, a UV-21R skin, and an OK key in the arrows (sends MENU) |

Everything else that uses `SCREEN_W`/`SCREEN_H` (menus, lists, settings, boot screen) adapts on its
own; portrait lists show more rows.

**Build** (from `UV-5RM Custom Firmware/firmware-source`):

```
RUSTFLAGS="-C link-arg=-Tlink.x -C link-arg=--icf=all -C llvm-args=-enable-machine-outliner=always" \
  cargo +1.99.1 build --release --no-default-features --features uv21r-nrf --target-dir C:/t/u21-uv21
python ../source-changes/elf2bin.py C:/t/u21-uv21/thumbv7em-none-eabi/release/bf5rh-fw uv21r.bin
python ../source-changes/wrap_bf.py uv21r.bin UV21R_NRF_UNTESTED.BF C:/t/ar5rm-references/factory_firmware
python ../source-changes/flash_bf.py --check-only UV21R_NRF_UNTESTED.BF NONE <sha256>
```

| Build | Size | Free of 60 KB |
|---|---|---|
| UV-21R (`uv21r-nrf`) | 60,468 B | 972 B |
| AR-5RM (`ar5rm-nrf`) | 60,444 B | 996 B, **byte-identical to the image built before these changes** |
| UV-5RM (default) | 57,492 B | 3,948 B, **byte-identical to before** |

These sizes are from the committed tree (`1658110`). The uncommitted home-screen symbols in the main
checkout cost about 500 B on the AR-5RM, and would cost about the same on the UV-21R after a merge.

**Preview** (from `UV-5RM Custom Firmware`):

```
cargo +1.99.1 build --release --features uv21r-nrf --manifest-path source-changes/emulator/Cargo.toml --target-dir C:/t/emu-u21
C:/t/emu-u21/release/emu.exe --selftest C:/t/u21-shots
```

`uv21r_home_preview.png` shows, left to right: the home screen in VFO mode, a channel with a signal,
dual watch, dual watch on the purple theme, typing a frequency, the app MENU, and SETTINGS. All
are drawn by the firmware's real `ui/standby.rs` and `ui/list.rs` at 128x160.

## Bring-up on hardware (2026-12-20)

This is the first evening's log. Where it disagrees with "Pin map" above, the pin map is right.

The user chose to flash after the research, since the KDH bootloader cannot be overwritten by an
application flash and always comes back. **Flash mode** is a dark screen with the torch on. Enter
it with a **battery pull** (10 s), then hold both side keys while switching on. Turning the radio
off and on without pulling the battery did not reach the bootloader once custom firmware was
running.

1. The first image (`UV21R_NRF_UNTESTED.BF`, AR-5RM pins) flashed fine but showed nothing:
   PF7 is the backlight here, and the LCD's DC/CS are on other pins.
2. Probes in `UV-21R Port/diag` (ARMv6-M, built separately, flashed with the normal `.BF` flow)
   printed over the cable (USART1 PA9/PA10, 115200):

| Item | Result | Status |
|---|---|---|
| Core | CPUID `410FC241`, Cortex-M4 | CONFIRMED |
| MCU | DEBUG IDCODE `50020100` = AT32F421C8, flash-size register 64 KB | CONFIRMED |
| Bootloader clock / UART | PLL 48 MHz (HICK/2 x12), USART1 PA9/PA10 AF1, BAUDR 417 | CONFIRMED |
| Bootloader key inputs | pulled-up inputs: PA15, PB1, PB14, PC13, PC14, PF6 | CONFIRMED |
| Side keys | top **PC14**, middle **PB14**, bottom **PF6**, active low | CONFIRMED (press counts) |
| PTT | **PA10**, active low (as AR-5RM) | CONFIRMED |
| Centre OK key | not a direct GPIO, so probably in the keypad matrix | LIKELY |
| Backlight | **PF7** drives the LCD and keypad backlight | CONFIRMED (seen blinking) |
| LCD | ST7735S, RDDID `7C89F0`. SCK **PB13**, MOSI **PB15** (SPI2 AF0), **DC PC15**, **CS PB12** | CONFIRMED (automatic search) |
| LCD reset | **PB2** | LIKELY (panel stayed white while PB2 was low; boots fine with it) |
| LCD orientation | MADCTL `0x00` gives an upright 128x160 picture | CONFIRMED (user) |
| SPI NOR | JEDEC `C4 60 15` (16 Mbit, 2 MB) on PA5/PA6/PA7. CS was read as PA8 here, which was wrong: the chip was already selected and kept repeating its ID. It is **PA2** | ID CONFIRMED |
| RF chip bus | no `0x4819` reply on PA2/PA3/PC13, nor on any 3-pin combination of 22 free pins | NOT FOUND |
| FM chip | AR-5RM SCL pin PC15 is the LCD DC here, so its wiring differs | UNKNOWN |
| Torch | not PF7. It is on in flash mode; under custom firmware it blinks, probably PA13 or PA14 (the AR-5RM LED pins) | GUESS |

3. The second image (`UV21R_NRF_TEST2.BF`, SHA-256
   `a6c2106f0bac1680a49f547b0727a2a74ffac4c91535cc0ccb512d9aee91ebaf`) uses those pins. It prints
   `UV21 boot`, `UV21 no RFIC, continuing` and `UV21 main loop` on the cable, and shows the home screen
   upright. The board changes are all behind `uv21r-nrf`, in `board/lcd.rs`, `power.rs`,
   `flashlight.rs`, `fm.rs`, `rf.rs` and `main.rs`:
   - The LCD uses the pins above.
   - PF6 is no longer a power latch. PB0 is held high, as the bootloader leaves it, which is a guess.
   - There is no power-key polling.
   - The flashlight, the FM chip and the RF pin setup are no-ops.

   The AR-5RM and UV-5RM images are still byte-identical.

**The radio cannot receive or transmit on this image.** Do not press PTT: the RF chip is not on the
pins the firmware drives, and the TX path has not been checked on this board.

## Still to do

1. Install the apps and test them on the radio.
2. Fix the faint AM audio.
3. Measure transmit power at low, mid and high.
4. ~~Find the VFO, A/B and centre keys.~~ Done, see the pin map.
5. Check that the AR-5RM calibration layout means the same thing on this board.

### NOR access before TEST7

Up to TEST6 the firmware drove PA8 as the NOR chip select, so it never read or wrote the NOR:
settings were not saved and the factory calibration was not used. TEST7 (2026-12-21) found PA2.

### State on 2026-12-22

- TEST8 is on the radio: new theme, NOR on PA2, nine apps installed, 140 channels verified. The user
  confirmed that apps open and settings survive a restart. Transmit is still locked and untested.
- TEST9 (built, not flashed) turns a hold of the bottom side key into V/M everywhere, apps included.
  Before it, a hold reached apps as "A/B held", which they ignore.
- AM uses the UV-25 mod's setup for the FD6818 since TEST7: its own filter and AGC steps, and the
  calibrated volume instead of a fixed one. Not yet heard on the air.
- Narrow FM: TEST10 (built, not flashed) goes back to the stock filter, 0x4048 (3.75 kHz). 0x2048 is
  only 2.5 kHz on this chip according to the UV-25 mod. The AR-5RM build uses 0x2048 too.
- For the transmit review, the UV-25 mod: refuses to key when the PA calibration byte is 0x00 or 0xFF,
  unkeys if the chip ID stops reading 0x4819 (right after keying, then every 0.5 s), and wants PTT held
  80 ms, because plugging a headset into PA10 keyed the radio. Its Low drive values match ours.
- Lead for the VFO, A/B and OK keys: the pin-pair scan never drove PB0, PB8 or PA9 low. PB0 was left
  out as the power hold, which it is not.
- Apps are linked for an arena at 0x200001D0. The theme's new statics moved it to 0x200001E0, which
  breaks every app; the linker must check that address.
