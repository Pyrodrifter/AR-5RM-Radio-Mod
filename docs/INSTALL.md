# Installing

[Back to the README](../README.md)

The full instructions, with the CPS or from the command line.

## Check your radio before flashing

Radios that look identical can have different chips. Check the hardware identifier before choosing a firmware image.

1. Turn the radio off, then hold **8** while turning it on.
2. Read the text on the screen, then turn the radio off without pressing anything else.

| Screen says | What to do |
|---|---|
| `5RHNRF` v0.21 or v0.22, on an AR-5RM | [Install on AR-5RM NRF](#install-on-ar-5rm-nrf) |
| `5RHNRF` v0.17, on an AR-5RM | A user reports that receive and transmit work. We haven't tested it ourselves. [Install on AR-5RM NRF](#install-on-ar-5rm-nrf) |
| `5RHNRF` on a UV-5RM PLUS | Use the [PLUS firmware](https://github.com/jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod), not this one |
| `5RHNRF` on a UV-5RM or UV-5RH | Don't use this firmware. BaoForge offers [Beowulf](https://github.com/Pyrodrifter/Radio-Mod-CPS/blob/main/docs/GUIDE.md#beowulf) and Baofeng's own firmware for it |
| `5RHNRFB-YP07` | [Legacy UV-5RM installation](#legacy-uv-5rm-installation), or the [YP07 test version](../YP07%20Firmware) of this firmware, which nobody has run on a real radio yet |
| `UV25NRF` | Use the [UV-25 firmware](https://github.com/jakegarrett13-afk/UV-25-Radio-Mod), or the [UV-25 test version](../UV-25%20Firmware) of this firmware, which has run on one real UV-25 |
| `UV21NRF` | Use the [UV-21R firmware](https://github.com/Pyrodrifter/UV-21R-Radio-Mod) |
| Other identifiers | See [Supported radios](https://github.com/Pyrodrifter/Radio-Mod-CPS/blob/main/docs/GUIDE.md#supported-radios-and-firmware). Anything not listed is unverified. |

### About the AR-5RM NRF build

The `ar5rm-nrf` source feature targets the AR-5RM that identifies itself as
`5RHNRF`. Its FD6818 startup and low-power PA values come from the published
[5RH NRF v0.14 reference image](https://github.com/amoxu/Baofeng-UV-5RM-5RH-RE/tree/main/factory_firmware/NRF_FD6818).
On AR-5RM v0.21 and v0.22, the custom firmware booted and all nine base apps
passed installation read-back. The radios exchanged a TEXT ping and
acknowledgment. FM receive, broadcast FM, and the day/night shortcut were
tested. With the AM squelch update and MONITOR off, the radio played a local
airport's ATIS at SQL 3 and stayed quiet on an empty channel.

The persistence build skips the factory format. On first boot it checks that
the private SPI flash region at `0x1A0000..0x1BA000` is erased, then copies
the stock channel and contact tables there. The firmware uses the private copy
for edits, settings, FM presets, and the skull artwork. The artwork can be
uploaded with `cps_tool.py COM7 logo skull_logo.rgb565`. The full build displays
it on startup and plays the configured tune when boot sound is enabled.
TX is on from the first start and requires a valid low-power calibration byte.
Up to v0.2.1 it was inhibited on every boot. A short press of the upper side key opens FM with the default assignment
and the FM app installed.

## What you need

- A Baofeng programming cable.
- For the CPS: Chrome or Edge, to [run BaoForge on its website](https://pyrodrifter.github.io/Radio-Mod-CPS/app/). Or its Windows app.

The command-line tools below also need:

- A Windows PC. For Linux, see the [Fedora guide](../FEDORA-INSTALLATION.md).
- [Python](https://www.python.org/downloads/), plus the serial library: `py -m pip install pyserial`
- Your cable's port. The commands assume `COM3`, so change it to match yours.

Run them from the `UV-5RM Custom Firmware` folder.

## Install on AR-5RM NRF

| Firmware file | What it is |
|---|---|
| [AR-5RM_NRF_BASELINE.BF](../AR-5RM%20Firmware/AR-5RM_NRF_BASELINE.BF) | The newest release, v0.4.0. The Reticle UI, with no apps installed. Low, Mid and High power. An earlier build with the same bug fixes was flashed to v0.21 and v0.22 radios, this one has only run in a simulator. See [what was tested](TESTED.md) |
| [AR-5RM_UI_CURRENT.BF](../AR-5RM%20Firmware/AR-5RM_UI_CURRENT.BF) | The same file, under its name as a UI |
| [AR-5RM_UI_CLEAN.BF](../AR-5RM%20Firmware/AR-5RM_UI_CLEAN.BF), [AR-5RM_UI_ROUNDED.BF](../AR-5RM%20Firmware/AR-5RM_UI_ROUNDED.BF), [AR-5RM_UI_ORIGINAL.BF](../AR-5RM%20Firmware/AR-5RM_UI_ORIGINAL.BF), [AR-5RM_UI_YETIFENG.BF](../AR-5RM%20Firmware/AR-5RM_UI_YETIFENG.BF), [AR-5RM_UI_KESTREL.BF](../AR-5RM%20Firmware/AR-5RM_UI_KESTREL.BF) | The same with another UI: Glacier, Pebble, Original, Yetifeng and Kestrel, in that order. Also in the CPS. Checked in the emulator, not yet on a radio. |
| [AR-5RM_UI_WHISPER.BF](../AR-5RM%20Firmware/AR-5RM_UI_WHISPER.BF), [AR-5RM_UI_BEACON.BF](../AR-5RM%20Firmware/AR-5RM_UI_BEACON.BF), [AR-5RM_UI_COCKPIT.BF](../AR-5RM%20Firmware/AR-5RM_UI_COCKPIT.BF), [AR-5RM_UI_HALO.BF](../AR-5RM%20Firmware/AR-5RM_UI_HALO.BF), [AR-5RM_UI_RESCUE.BF](../AR-5RM%20Firmware/AR-5RM_UI_RESCUE.BF), [AR-5RM_UI_STARSHIP.BF](../AR-5RM%20Firmware/AR-5RM_UI_STARSHIP.BF), [AR-5RM_UI_DOTBOARD.BF](../AR-5RM%20Firmware/AR-5RM_UI_DOTBOARD.BF), [AR-5RM_UI_MOCHI.BF](../AR-5RM%20Firmware/AR-5RM_UI_MOCHI.BF), [AR-5RM_UI_NIXIE.BF](../AR-5RM%20Firmware/AR-5RM_UI_NIXIE.BF), [AR-5RM_UI_STENCIL.BF](../AR-5RM%20Firmware/AR-5RM_UI_STENCIL.BF), [AR-5RM_UI_TOPO.BF](../AR-5RM%20Firmware/AR-5RM_UI_TOPO.BF), [AR-5RM_UI_DUPLEX.BF](../AR-5RM%20Firmware/AR-5RM_UI_DUPLEX.BF), [AR-5RM_UI_TERMINAL.BF](../AR-5RM%20Firmware/AR-5RM_UI_TERMINAL.BF), [AR-5RM_UI_POSTER.BF](../AR-5RM%20Firmware/AR-5RM_UI_POSTER.BF), [AR-5RM_UI_METRO.BF](../AR-5RM%20Firmware/AR-5RM_UI_METRO.BF), [AR-5RM_UI_BLUEPRINT.BF](../AR-5RM%20Firmware/AR-5RM_UI_BLUEPRINT.BF), [AR-5RM_UI_QUARTZ.BF](../AR-5RM%20Firmware/AR-5RM_UI_QUARTZ.BF), [AR-5RM_UI_CAROUSEL.BF](../AR-5RM%20Firmware/AR-5RM_UI_CAROUSEL.BF), [AR-5RM_UI_QUEST.BF](../AR-5RM%20Firmware/AR-5RM_UI_QUEST.BF), [AR-5RM_UI_BOARDING.BF](../AR-5RM%20Firmware/AR-5RM_UI_BOARDING.BF), [AR-5RM_UI_OUTRUN.BF](../AR-5RM%20Firmware/AR-5RM_UI_OUTRUN.BF), [AR-5RM_UI_COMIC.BF](../AR-5RM%20Firmware/AR-5RM_UI_COMIC.BF), [AR-5RM_UI_CASSETTE.BF](../AR-5RM%20Firmware/AR-5RM_UI_CASSETTE.BF), [AR-5RM_UI_DUSK.BF](../AR-5RM%20Firmware/AR-5RM_UI_DUSK.BF) | The newest UIs. Also in the CPS. Checked in the emulator, not yet on a radio. |
| [AR-5RM_NRF_CLEAN.BF](../AR-5RM%20Firmware/AR-5RM_NRF_CLEAN.BF) | The previous design, in use on v0.21 and v0.22. No airband block |
| [AR-5RM_NRF_ROUNDED.BF](../AR-5RM%20Firmware/AR-5RM_NRF_ROUNDED.BF) | The oldest, tested on v0.21 and v0.22. No airband block |

### With the CPS

The [setup steps](https://github.com/Pyrodrifter/Radio-Mod-CPS#set-up-your-radio) in BaoForge cover all of it: backup, flash mode, flashing, apps and
[what to do if something goes wrong](https://github.com/Pyrodrifter/Radio-Mod-CPS#if-something-goes-wrong). Choose **AR-5RM** at the top.

> [!NOTE]
> The **Flash firmware** button doesn't depend on the firmware in the radio, because it talks to the bootloader. It has
> flashed a real UV-21R, but not a real AR-5RM yet. The command-line steps below have. **Back up factory radio** has only been
> tested against simulated radios. If it fails, use the two `radio_read.py` commands below. BaoForge also offers Baofeng's factory
> firmware V0.22, to go back to. Nobody has tried that on a real radio yet.

The apps in this repository match the baseline firmware. On the two older files they
always use the Night Ops colors.

### With the command line

### Back up, flash and install the apps from PowerShell

These steps use `AR-5RM_NRF_ROUNDED.BF`. For another file, change the name and the
checksum at the end of the flash command. `Get-FileHash` in PowerShell shows it. The [SETTINGS app](../AR-5RM%20Firmware/SETTINGS_AR5RM_DAYNIGHT.app) adds the day/night key. Other supported hardware revisions remain unverified.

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

## Legacy UV-5RM installation

### Install the older UV-5RM image kept here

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

**5. Turn on transmit.** Go to `SETTINGS`, set `FLOCK` to your band plan (this image has no airband check, so not `UNLOCK`), and set `TXINH` to off. Up to v0.2.1 it is off again after every start.

**6. Load channels (optional).** Open the CPS, choose **UV-5RM**, and open your CSV on the
**Channels** page. The tick beside each channel includes it in scans. Your radio should keep
whatever channels it already had.

Optional extras: `set_boot_tune.py` sets a Doom-style start-up riff, and `set_radio2_mario_tune.py`
sets a Super Mario one but only runs on one specific radio, so copy and edit it for yours.
