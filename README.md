# AR-5RM Radio Mod

Custom firmware and add-on apps for the Baofeng AR-5RM NRF, and one programming
tool (CPS) for it and the related firmware on the UV-5RM, UV-5RM PLUS, UV-25 and
other radios. Send short radio-to-radio texts, scan saved channels, choose which
apps the radio carries, and change its screens, themes and startup tone from your PC.

![The CPS channel list, set to AR-5RM](docs/screenshots/cps-channels.png)

> **Check the hardware ID and back up your radio before flashing.** The tested
> hardware has no documented recovery path back to its factory firmware. A bad
> flash can brick the radio. Radios that look alike can need different firmware.

This is a fork of [UV-5RM Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod)
by jakegarrett13-afk, which is based on
[bf-5rh-firmware-open](https://github.com/sophiel-meow/bf-5rh-firmware-open).
Packaged versions are on [GitHub Releases](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases).
They can be older than the files in this repository.

**Jump to:** [Screenshots](#screenshots) | [The CPS](#the-cps) |
[Supported radios](#supported-radios-and-firmware) |
[Check your radio](#check-your-radio-before-flashing) |
[Install](#install-on-ar-5rm-nrf) | [Using the radio](#using-the-radio) |
[Using TEXT](#using-text) |
[Build](#building-from-source) | [Credits](#credits-and-license)

## Screenshots

The radio's screens, from the [screen emulator](UV-5RM%20Custom%20Firmware/source-changes/emulator/README.md):

![Home screens, menu, modes, scan, settings, FM radio, TEXT, spectrum, fox hunt and arcade](docs/screenshots/radio-screens.png)

The four themes the AR-5RM starts with, Night Ops, Recon, Naval and Light:

![The same dual-watch home screen in four themes](docs/screenshots/radio-themes.png)

The CPS, with sample data:

| Apps and firmware | Themes |
|---|---|
| ![Choosing an app for each of the nine slots](docs/screenshots/cps-apps.png) | ![Choosing the four themes on an AR-5RM](docs/screenshots/cps-themes.png) |
| **Side keys** | **Set to a UV-25, with its bands** |
| ![Choosing what the side keys do](docs/screenshots/cps-keys.png) | ![UV-25 channels with a Bands column](docs/screenshots/cps-uv25.png) |

## What's new

- **The CPS works with more radios.** Besides the AR-5RM it now knows eight other
  radios and firmwares. See [Supported radios](#supported-radios-and-firmware).
- **A new look for the CPS**, and new pages for radio settings, side keys, apps and updates.
- **Choose your apps.** The baseline firmware comes with none installed. Pick an app for
  each of the nine slots, or leave them empty. SETTINGS is permanent: the CPS adds it if
  it's missing and won't remove it. The same goes for the UV-21R.
- **Startup animations** from a GIF, pictures or a short video.
- **More themes:** make your own, or pick from 20, including 13 adapted from
  [Yetifeng5RM](https://github.com/bryceroyal/Yetifeng5RM).
- **On the radio:** a redesigned home screen with symbols for bandwidth, power and tones,
  a new FM radio screen, and themes that are loaded from the CPS.

The baseline firmware transmits on Low, Mid and High. On December 22, 2026 it was flashed
to an AR-5RM v0.22 with the command-line tool, and all three power levels transmitted. The
output hasn't been measured, so check it into a dummy load first. The channels, settings and
calibration stayed the same.

Nine apps opened and closed normally on v0.2.0, which is the same firmware limited to Low
power: SETTINGS, TEXT, CHAN MGR, SEARCH/QT SCAN, SATELLITE RX, SCRAMBLE LAB, ARCADE, TX LAB
and FM. The other apps haven't been tested on this version yet.

### From upstream (December 20, 2026)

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

## What it adds

| Feature | What it does |
|---|---|
| **TEXT** | Sends messages up to 50 characters, retries delivery, saves messages, and alerts on receipt. Load up to eight reusable drafts from the CPS. |
| **RADIO WATCH** | Scans named lists of saved channels and lets you listen to recent hits. |
| **SATELLITE RX** | Uses a pass plan from the CPS to track an FM downlink with Doppler correction. |
| **WEATHER (not yet tried on a radio)** | Checks the seven NOAA weather channels and plays the strongest. |
| **SIGNAL GRAPH (not yet tried on a radio)** | Draws signal strength over time and compares two readings, for antennas or places. |
| **SSTV (not yet tried on a radio)** | Sends a picture from the CPS over the air in 37 seconds, as Robot 36. Needs an amateur radio license. |
| **APRS RX (experimental)** | Listens for 1200-baud APRS on 144.390 MHz and displays the last valid packet on AR-5RM NRF. Available as a separate app package. |
| **FM RADIO** | Broadcast FM with a tuning scale, a signal meter and an auto-scan that fills empty preset slots. |
| **Channel groups** | Step through and scan only Marine, MURS, FRS, GMRS, PMR446 or local channels, or scan a range you type |
| **BAND SWEEP** | Sweeps a whole band for activity |
| **RPT FINDER** | Works out a repeater's input frequency and tone |
| **FOX HUNT** | Signal meter and rough distance estimate for finding a transmitter |
| **SEARCH/QT SCAN** | Finds a nearby signal's frequency, or the tone on your channel; press 1 to switch |
| **ARCADE** | Old-phone games: Snake II, Space Impact and Rapid Roll, with saved high scores |
| **PUZZLES** | Blocks (falling blocks), Minesweeper and 2048, with saved high scores and best times |
| **Screens and startup tones** | Your own startup picture or animation, menu background, themes and startup tune |

The baseline firmware has none of the apps installed. The CPS adds the ones you want.

### APRS RX bench test

[APRS RX](UV-5RM%20Custom%20Firmware/apps/aprs%20rx.app) is a receive-only add-on
for the `5RHNRF` firmware and the FD6818 RF chip (ID `4819`). It tunes to
144.390 MHz in wide FM, the Region 2 APRS frequency. The app displays the
sender, destination and raw packet information. Use **Up/Down** to read
longer packets and **Exit** to return to the previous channel. [IARU Region 2 band plan](https://www.iaru-r2.org/wp-content/uploads/2020/02/IARU-Region-2-Band-plan.pdf)

Use a standard 1200/2200 Hz Bell 202 packet from a known sender to check RF
reception. **Sync** counts modem sync events. **Packets** advances only for
AX.25 APRS frames that pass the checksum. Compare the displayed call and
payload to the transmitted packet. The modem settings are based on the
[TA1JS BK4819 receiver](https://github.com/bcanata/uv-k5-firmware-ta1js/blob/main/app/aprs_minimal.c).

## The CPS

The CPS is the PC program for the radio. Use it in either of two ways:

- **In a browser:** open [AR-5RM_CPS.html](AR-5RM_CPS.html) in Chrome or Edge. It's one
  file and works offline.
- **As a Windows app:** see [Radio Mod CPS for Windows](desktop-cps/README.md).

1. Connect the programming cable and turn the radio on to its normal screen.
2. Choose your radio at the top, or leave it on **Automatic**.
3. Select **Read radio** and choose the cable's serial port.
4. Make your changes, then write them. The CPS saves a backup before it writes, and
   reads back what it wrote. Firmware is the exception: it can't be backed up or read back.

On every connection the CPS first reads enough to recognize the firmware, and it
won't write if that doesn't match the radio you chose. The AR-5RM and UV-21R answer
alike, and so do the UV-5RM, PLUS and UV-25. **Automatic** can't tell those apart, so
choose the radio yourself before writing apps or firmware.

| Page | What it does |
|---|---|
| **Channels** | Edit channels, change many at once, choose which are scanned, and import or export a CHIRP CSV. On firmware with bands, also edit the bands and which channels are in each. |
| **Radio settings** | Everything the radio's own settings menu changes, except battery calibration, the band lock and the device ID. |
| **Side keys** | Choose what the side keys and the BAND key do. |
| **Appearance** | Startup picture, menu background, themes and startup animation. Ten pictures and four pixel art animations are built in, or use your own. Pictures are fitted to the radio's screen. Themes can be edited, saved and shared as files. |
| **Startup tone** | Load a built-in tune, including one made for each of the built-in pictures and animations, import MIDI or RTTTL, or type notes, and hear it first. Up to 48 single notes and rests. |
| **Text messages** | Up to eight drafts for the TEXT app, or the ten quick messages on firmware that has them. Up to 50 plain characters each. |
| **Scan lists** | Up to six named lists of up to 32 channels for RADIO WATCH, for example `Local: 1, 3, 5-9`. The first write replaces SPECTRUM. |
| **Satellite passes** | Works out passes for the next 48 hours from a location and current orbital elements (TLE), for SATELLITE RX. The first write replaces BAND SWEEP. |
| **SSTV picture** | Fit any image to 160 by 120, add your call sign, and write it to the SSTV app. Install SSTV from **Apps & firmware** first. |
| **Apps & firmware** | Choose an app for each slot, open `.app` files, download firmware for your radio, and flash it. |
| **Updates** | Checks this project's GitHub releases when you ask, and links to the other firmware projects. |

![Startup pictures: Sunset tower, Carrier, Radar, Night pass, Beacon, City lights, Aurora, Ground station, Terminal and Operator](docs/screenshots/startup-pictures.png)

![Startup animations: Liftoff, Campfire, Visitors and Lighthouse](docs/screenshots/startup-animations.gif)

The CPS shows only the pages the chosen radio has.

On the radio, open **RADIO WATCH**, choose a list, and press **Menu** to start
scanning. Press **#** for Recent Activity and **Menu** on a hit to listen.
In **SATELLITE RX**, press **\*** to set the radio's UTC clock, then select a
pass and press **Menu** to track it.

To rebuild the page after a change, run `py source-changes\build_cps.py` from
`UV-5RM Custom Firmware`.

## Supported radios and firmware

> On a real AR-5RM, the CPS's code has read the radio and installed apps correctly. Its
> other writes, its **Flash firmware** button, and everything on the other radios have only
> been tested against simulated radios. Support for the others was written from their
> published source code. **Start by reading the radio and saving a backup.**

| Choose in the CPS | Firmware | Hardware ID | What the CPS can do |
|---|---|---|---|
| **AR-5RM** | This project | `5RHNRF` | Everything above |
| **UV-21R NRF** | A port in progress, not released | UV-21R with the NRF board | Channels, settings, side keys, appearance except animation, startup tone, apps and firmware |
| **UV-5RM** | [UV-5RM Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) | `5RHNRFB-YP07` | Channels and bands, settings, side keys, startup picture and tone, quick messages, apps and firmware |
| **UV-5RM PLUS** | [UV-5RM PLUS Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod) | `5RHNRF` | Same as UV-5RM |
| **UV-25** | [UV-25 Radio Mod](https://github.com/jakegarrett13-afk/UV-25-Radio-Mod) | `UV25NRF` | Same as UV-5RM |
| **Yetifeng5RM** | [Yetifeng5RM](https://github.com/bryceroyal/Yetifeng5RM) by bryceroyal | `5RHNRFB-YP07` | Same as UV-5RM without the startup tone, plus its 13 themes and extra settings |
| **Kestrel** | [Kestrel](https://github.com/polystirenman/UV-5RM-Kestrel) by polystirenman | `5RHNRF B` or `5RHNRFB-YP07` | Channels and bands, settings, side keys, firmware and all 16 app slots |
| **UV-5RH PRO** | [UV-5RH PRO Radio Mod](https://github.com/jakegarrett13-afk/UV-5RH-PRO-RADIO-MOD) | See its project | Channels and bands, quick messages. Flash it with its own tool. |
| **UV-5R Mini** | [UV-5R Mini Radio Mod](https://github.com/jakegarrett13-afk/UV-5R_MINI_RADIO_MOD) | `5RMINI NRFB` or `5MINI NRFB` | Channels and bands, quick messages. Flash it with its own tool. |

**Firmware downloads:** the Firmware section of **Apps & firmware** lists what fits the
radio you chose. **Use** downloads a file from its project on GitHub, checks that it's the
exact file the CPS knows, and gets it ready to flash. **Save file** keeps a copy. Firmware
for other radios can be saved but not flashed. The list holds the version current when the
CPS was built, so check the project for a newer one. The PRO and Mini aren't in the list,
because they need their own flashing tools.

![Firmware for the UV-5RM, with Kestrel chosen](docs/screenshots/cps-firmware.png)

The apps built into the CPS are for the AR-5RM only. For another radio, open the `.app`
files from its own project. If you open a `.BF` file yourself, the CPS refuses one it knows
is for a different radio, but it can't recognize every file. Factory firmware isn't supported.

![The CPS set to Yetifeng5RM, choosing from its 13 themes](docs/screenshots/cps-yetifeng.png)

## Check your radio before flashing

Radios that look identical can have different chips. Check the hardware identifier before choosing a firmware image.

1. Turn the radio off, then hold **8** while turning it on.
2. Read the text on the screen, then turn the radio off without pressing anything else.

| Screen says | What to do |
|---|---|
| `5RHNRF` v0.21 or v0.22, on an AR-5RM | [Install on AR-5RM NRF](#install-on-ar-5rm-nrf) |
| `5RHNRF` on a UV-5RM PLUS | Use the [PLUS firmware](https://github.com/jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod), not this one |
| `5RHNRFB-YP07` | [Legacy UV-5RM installation](#legacy-uv-5rm-installation) |
| `UV25NRF` | Use the [UV-25 firmware](https://github.com/jakegarrett13-afk/UV-25-Radio-Mod) |
| Other identifiers | See [Supported radios](#supported-radios-and-firmware). Anything not listed is unverified. |

### Experimental AR-5RM NRF build

The `ar5rm-nrf` source feature targets the AR-5RM that identifies itself as
`5RHNRF`. Its FD6818 startup and low-power PA values come from the published
[5RH NRF v0.14 reference image](https://github.com/amoxu/Baofeng-UV-5RM-5RH-RE/tree/main/factory_firmware/NRF_FD6818).
On AR-5RM v0.21 and v0.22, the custom firmware booted and all nine base apps
passed installation read-back. The radios exchanged a TEXT ping and
acknowledgment. FM receive, broadcast FM, and the day/night shortcut were
tested. With the AM squelch update and MONITOR off, the radio played ATIS on
132.300 MHz at SQL 3 and stayed quiet on 132.400 MHz.

The persistence build skips the factory format. On first boot it checks that
the private SPI flash region at `0x1A0000..0x1BA000` is erased, then copies
the stock channel and contact tables there. The firmware uses the private copy
for edits, settings, FM presets, and the skull artwork. The artwork can be
uploaded with `cps_tool.py COM7 logo skull_logo.rgb565`. The full build displays
it on startup and plays the configured tune when boot sound is enabled.
TX starts inhibited on every boot and requires a valid low-power calibration
byte. A short press of the upper side key opens FM with the default assignment
and the FM app installed.

## What you need

- A Baofeng programming cable.
- For the CPS: Chrome or Edge, or the Windows app.

The command-line tools below also need:

- A Windows PC. For Linux, see the [Fedora guide](FEDORA-INSTALLATION.md).
- [Python](https://www.python.org/downloads/), plus the serial library: `py -m pip install pyserial`
- Your cable's port. The commands assume `COM3`, so change it to match yours.

Run them from the `UV-5RM Custom Firmware` folder.

## Install on AR-5RM NRF

| Firmware file | What it is |
|---|---|
| [AR-5RM_NRF_BASELINE.BF](AR-5RM%20Firmware/AR-5RM_NRF_BASELINE.BF) | The newest, and the one in the CPS. No apps installed. Low, Mid and High power. Tested on v0.22. |
| [AR-5RM_NRF_CLEAN.BF](AR-5RM%20Firmware/AR-5RM_NRF_CLEAN.BF) | The previous design, in use on v0.21 and v0.22 |
| [AR-5RM_NRF_ROUNDED.BF](AR-5RM%20Firmware/AR-5RM_NRF_ROUNDED.BF) | The oldest, tested on v0.21 and v0.22 |

### With the CPS

**1. Back up a radio that still has factory firmware.** The CPS can't read factory
firmware, so use the two `radio_read.py` commands [below](#with-the-command-line) to save
its channels and calibration. If the radio already runs this project's firmware, connect
with the CPS and use **Save CSV** on the Channels page.

**2. Check the hardware ID.** Hold **8** while turning the radio on. It must read `5RHNRF`,
and the radio must be an AR-5RM. Then turn it off.

**3. Choose the firmware.** Open the [CPS](AR-5RM_CPS.html), choose **AR-5RM** at the top and
open **Apps & firmware**. The baseline is already chosen. Select **Use** for an older one.

![The Firmware section with the AR-5RM baseline chosen and the flashing steps](docs/screenshots/cps-install.png)

**4. Put the radio in flash mode.** With the cable connected, hold both small side buttons
next to PTT, not PTT itself, and turn the radio on. The screen stays black.

**5. Flash it.** Tick the box, select **Flash firmware** and choose the cable's port. It takes
under a minute. Don't touch the radio or the cable until it's done. If it stops partway, go
back to step 4 and flash again.

**6. Add apps.** When the radio shows its normal screen, select **Read slots**. Choose an app
for each slot, or select **Standard nine**, then select **Write apps**. SETTINGS is always
installed: its slot can be updated but not emptied or given to another app. The CPS saves a
backup of every slot it changes.

![Choosing an app for each of the nine slots](docs/screenshots/cps-apps.png)

**7. Make it yours.** Load channels on **Channels**, pick four themes on **Appearance**, and
choose a tune on **Startup tone**. Each page has its own read and write buttons.

![The Startup tone page with a tune loaded](docs/screenshots/cps-tone.png)

The **Flash firmware** button hasn't been tried on a real radio yet. The command-line steps
below have.

The apps in this repository match the baseline firmware. On the two older files they
always use the Night Ops colors.

**If something goes wrong**

| Problem | Try this |
|---|---|
| The CPS finds no radio | Turn the radio on to its normal screen, push the plug in fully, and close other programs that use the port. |
| No serial port is listed | Check that the cable's driver is installed, and use Chrome or Edge. |
| Flashing doesn't start | The screen must be black. Turn the radio off and repeat step 4, holding both side buttons before you turn it on. |
| `TX PROHIBITED` when you press PTT | For safety, the AR-5RM blocks transmit every time it's turned on. In the SETTINGS app, set `TXINH` to `OFF`. You need to do this after each start. If it still says so, the frequency is outside 136-174, 220-260 and 400-520 MHz, or the radio has no factory power calibration for it. |

### With the command line

These steps use `AR-5RM_NRF_ROUNDED.BF`. For another file, change the name and the
checksum at the end of the flash command. `Get-FileHash` in PowerShell shows it. The [SETTINGS app](AR-5RM%20Firmware/SETTINGS_AR5RM_DAYNIGHT.app) adds the day/night key. Other supported hardware revisions remain unverified.

Back up factory channels and calibration while the radio is on normally. From `UV-5RM Custom Firmware`, replace `COM3` with the programming cable's port:

```powershell
mkdir my-backup
py source-changes\radio_read.py COM3 my-backup\factory_memory.img
py source-changes\radio_read.py COM3 my-backup\calibration.img --calibration
```

Then power on while holding both side buttons and check the bootloader with `py source-changes\bootloader_probe.py COM3`. Once it responds, flash the application:

```powershell
py source-changes\flash_bf.py "..\AR-5RM Firmware\AR-5RM_NRF_ROUNDED.BF" COM3 cb85e213682bb96dfa8718642719b8c5714ef204b18c029ff353bd0c1328bf94
```

The bootloader requires an encoded `.BF` image. The bundled image is ready to
flash. To package a build from source, use `source-changes\wrap_bf.py`.

After the radio boots to its main screen and you confirm that it receives, run
the app installer. The `--preserve-stock` option requires verified blank slots
for new apps and checks the TEXT log area before installing TEXT.

```powershell
py source-changes\install_new_apps.py --preserve-stock COM3 - 64 "..\AR-5RM Firmware\SETTINGS_AR5RM_DAYNIGHT.app" apps/text.app apps/chanmgr.app apps/searchqt.app apps/spectrum.app apps/bandsweep.app apps/foxhunt.app apps/rptfinder.app apps/fm.app
```

Use the CPS for the optional Radio Watch and Satellite RX replacements after
installing the base apps. In `FM RADIO`, hold **#** to scan the broadcast band and
fill empty presets. Press **Exit** during the scan to stop and save.

Use **SETTINGS → KEYS** to assign `DAY/NIGHT` to a side key. On the tested
v0.22, holding the lower side button switches between the day theme and the last
of the others you used. Select **CHDISP → NAME** to show a large channel name and smaller
frequency.

### Games

`apps/arcade.app` and `apps/puzzles.app` each hold a menu and three games, and
each takes one app slot. Choose them in the CPS, or swap them in from the command
line. To replace FOX HUNT and RPT FINDER (the
script refuses unless the slot holds the app named, and verifies everything
afterwards):

```powershell
py source-changes\replace_app.py COM3 LOGO.rgb565 64 "FOX HUNT" apps/arcade.app
py source-changes\replace_app.py COM3 LOGO.rgb565 64 "RPT FINDER" apps/puzzles.app
```

`LOGO.rgb565` is only compared afterwards, to confirm the boot logo was left
alone. Keys follow old phones: **2 4 6 8** move, **5** starts, fires,
rotates or opens, **Menu** pauses and **Exit** returns to the game list. High
scores are kept in the last 4 KB of each pack's own slot, so reinstalling a
pack clears them. The games are silent, because the app tone call keys the
transmitter.

## Legacy UV-5RM installation

For the older UV-5RM image kept here. The
[upstream project](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) has the current
UV-5RM firmware and instructions.

**1. Back up the radio.** Flash mode can't read it, so do this first, with the radio on and on
its main screen. This only reads. It may not answer until the radio has been power-cycled, and
the folder has to exist.

```
mkdir my-backup
py source-changes\radio_read.py COM3 my-backup\factory_memory.img
```

**2. Enter flash mode.** Turn the radio off, hold **both side buttons** and turn it on. The screen
stays black. Check that it answers (this doesn't write anything):

```
py source-changes\bootloader_probe.py COM3
```

**3. Flash.** This is the point of no return. It takes under a minute, so don't touch the radio or
the cable. The long number is a checksum, and the tool refuses a file that doesn't match it.

```
py source-changes\flash_bf.py UV-5RM_Custom_Firmware.BF COM3 4340f205430f0741
```

**4. Install the logo and apps.** Wait for the radio to restart to its main screen. This reads
everything back to confirm it.

```
py source-changes\setup_radio.py COM3 skull_logo.rgb565 64 apps
```

**5. Turn on transmit.** It starts off as a safety step. Go to `SETTINGS` and set `TXINH` to off.

**6. Load channels (optional).** Open the CPS, choose **UV-5RM**, and open your CSV on the
**Channels** page. The tick beside each channel includes it in scans. Your radio should keep
whatever channels it already had.

Optional extras: `set_boot_tune.py` sets a Doom-style start-up riff, and `set_radio2_mario_tune.py`
sets a Super Mario one but only runs on one specific radio, so copy and edit it for yours.

## Using the radio

![The home screen with each part labelled, and its symbols](docs/screenshots/radio-home.png)

| On the home screen | What it does |
|---|---|
| **Up / Down** | Next channel, or tune in VFO mode |
| Number keys | Type a channel number or a frequency |
| **V/M** | Switch between channels and VFO |
| **A/B** | Switch sides |
| **Menu** | Open the apps |
| **Band** | Choose a channel group. In the list, **Menu** selects one, and holding **Menu** selects it and starts scanning. |
| Hold **#** | Start scanning. **Up** and **Down** set the direction, and **#** (held) or **Exit** stops. |
| Hold **8** | Change the power level: Low, Mid or High |
| Hold **\*** | Lock or unlock the keys |
| **\*** | Dial DTMF. Hold **Exit** to leave. |
| Side keys | Whatever you set on the CPS's **Side keys** page or in `SETTINGS` → `KEYS` |

![The channel groups, a channel scan, the FM radio and saving a preset](docs/screenshots/radio-scan-fm.png)

The channel groups go by channel number: Marine 1-89, MURS 90-99, FRS 101-122, GMRS 123-199,
PMR446 300-399 and Local from 400. **Custom range** asks for a start and stop frequency.

**FM RADIO:** **Up** and **Down** tune, and holding them seeks the next station. **V/M** switches
between manual tuning and your presets. **Menu** saves a preset. Hold **#** to scan the whole
band and fill the empty presets.

## Using TEXT

Both radios need `TEXT` open, on the same simplex frequency. It uses the frequency the radio was on
when you opened it. Don't use a repeater.

| Key | Action |
|---|---|
| Number keys | Type, flip-phone style; the letters are shown at the top of the screen |
| **Menu** | Send |
| **Exit** | Delete a letter; stops retries while sending; closes the app when nothing is typed |
| Hold **Exit** | Close the app |
| **Up / Down** | Scroll saved messages |
| **\*** | Send a numbered test ping |
| Hold **\*** | Browse uploaded drafts with **Up / Down**. Press **Menu** to load one, then **Menu** again when ready to send. |
| **A/B** | Switch between low (default) and high power |
| Hold **#** twice | Erase all saved messages |

| Mark | Meaning |
|---|---|
| `>` | Sent, waiting for a reply |
| `+` | The other radio confirmed it |
| `!` | Never confirmed. It may still have arrived, since only the reply may have been lost |
| `<` | Received |

**Limits:**
- A radio only receives while `TEXT` is open.
- It's built for two radios; with more, the automatic replies would collide.
- Messages have **no encryption**, and they're stored unencrypted on the radio. Scrambling isn't
  security, so any radio with this app can read them.
- Range and long messages have barely been tested. Most testing was short pings a few feet apart.

## Legal

You're responsible for what you transmit.

- **`TEXT` transmits on its own.** With the app open, the radio sends a reply automatically to any
  message it receives, so stay on a frequency you're licensed for.
- **Ham bands:** you need a license and must identify with your callsign. `TEXT` doesn't send one,
  so you'd have to identify by voice. Encrypting messages isn't allowed.
- **FRS, GMRS and MURS:** this radio isn't type-accepted for them, so treat those channels as
  receive-only. Rules also vary by country.
- **Power:** output hasn't been measured, and the radio's actual power may differ from its label.

## Building from source

The [firmware source](UV-5RM%20Custom%20Firmware/firmware-source/) includes the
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

See the [screen emulator guide](UV-5RM%20Custom%20Firmware/source-changes/emulator/README.md)
for an interactive preview of the radio UI and controls.

## Credits and license

- Firmware base: [bf-5rh-firmware-open](https://github.com/sophiel-meow/bf-5rh-firmware-open)
- Forked from [UV-5RM Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) by
  jakegarrett13-afk, whose UV-25, PLUS, PRO and Mini versions the CPS also supports
- 13 themes adapted from [Yetifeng5RM](https://github.com/bryceroyal/Yetifeng5RM) by bryceroyal
- [Kestrel](https://github.com/polystirenman/UV-5RM-Kestrel) by polystirenman, for its published
  settings and app slot layout
- Modem settings researched from the UV-K5 community's
  [messenger firmware](https://github.com/kamilsss655/uv-k5-firmware-custom)
- The CPS uses satellite.js for pass prediction. See its [MIT license](UV-5RM%20Custom%20Firmware/source-changes/vendor/satellite-LICENSE.md).
- Firmware and project code are licensed under GPL-3.0. See [LICENSE](LICENSE).

Provided as is, with no warranty.
