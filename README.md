<div align="center">

<img src="docs/screenshots/banner.gif" alt="AR-5RM Radio Mod: firmware, apps, games and CPS, with the radio's screens changing">

**Custom firmware, apps and a PC editor for the Baofeng AR-5RM (NRF board)**

[![Release](https://img.shields.io/github/v/release/Pyrodrifter/AR-5RM-Radio-Mod?include_prereleases&label=release&color=ffb020)](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases)
[![Radio: 5RHNRF](https://img.shields.io/badge/radio-5RHNRF-4a5058)](#check-your-radio-before-flashing)
[![Firmware: Rust](https://img.shields.io/badge/firmware-Rust-4a5058)](docs/BUILDING.md)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-4a5058)](LICENSE)

[![Download](https://img.shields.io/badge/DOWNLOAD-ffb020?style=for-the-badge)](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases) [![Install](https://img.shields.io/badge/INSTALL-20262b?style=for-the-badge)](#install) [![Apps](https://img.shields.io/badge/APPS-20262b?style=for-the-badge)](#apps) [![Looks](https://img.shields.io/badge/LOOKS-20262b?style=for-the-badge)](#make-it-yours) [![Keys](https://img.shields.io/badge/KEYS-20262b?style=for-the-badge)](#keys) [![Guides](https://img.shields.io/badge/GUIDES-20262b?style=for-the-badge)](#guides)

</div>

- **A home screen you can read**, with big channel names and a real signal meter.
- **Nine app slots** to fill as you like. App folders fit up to ten apps in one slot.
- **Your own look:** 30 UIs with four color schemes each, 136 themes, and startup pictures, animations and tunes.
- **One offline page** to edit channels, install apps and flash firmware.

> [!WARNING]
> **Check the hardware ID and back up your radio before flashing.** There is no documented way back to the factory
> firmware, and a bad flash can brick the radio.

## Check your radio before flashing

Radios that look the same can have different chips. Turn the radio off, then hold **8** while turning it on, and read
the screen. Turn it off again without pressing anything else.

| Screen says | What to do |
|---|---|
| `5RHNRF` v0.21 or v0.22, on an AR-5RM | This is the right project |
| `5RHNRF` on a UV-5RM PLUS | Use the [PLUS firmware](https://github.com/jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod), not this one |
| `5RHNRFB-YP07` | Use the [UV-5RM firmware](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) |
| `UV21NRF` | Use the [UV-21R firmware](https://github.com/Pyrodrifter/UV-21R-Radio-Mod) |
| `UV25NRF` | Use the [UV-25 firmware](https://github.com/jakegarrett13-afk/UV-25-Radio-Mod) |
| Anything else | Don't flash it |

## Install

You need a Baofeng programming cable, a PC with Chrome or Edge, and one file. You can start from the factory firmware.

1. **Get the CPS:** open [AR-5RM_CPS.html](AR-5RM_CPS.html), select **Download raw file** at the top right, then open the file in Chrome or Edge.
2. **Choose the firmware:** choose **AR-5RM** at the top and open **Apps & firmware**. The baseline is already chosen, or select **Use this UI** under another look.
3. **Flash mode:** plug in the cable, hold both small side buttons, not PTT, and turn the radio on. The screen stays black.
4. **Flash:** tick the box, select **Flash firmware** and choose the cable's port. Don't touch the radio until it's done.
5. **Add the apps:** when the radio shows its normal screen, select **Read slots**, then **Standard nine** or your own choice, then **Write apps**.

> [!TIP]
> **Still on factory firmware? Save its channels and calibration first.** Turn the radio on normally and select
> **Back up factory radio** on the same page. It doesn't save the factory firmware itself. The button is new and has only been tested against simulated radios,
> so if it fails, use [two Python commands](docs/INSTALL.md#with-the-command-line).

> [!NOTE]
> The CPS has flashed a real UV-21R, but not a real AR-5RM yet. The [command-line tool](docs/INSTALL.md#with-the-command-line) has, and both send the same data.

If flashing stops partway, repeat steps 3 and 4. For anything else, see the [full install guide](docs/INSTALL.md).

## Apps

<table>
<tr>
<td align="center" width="25%"><img src="docs/screenshots/apps/text.png" width="190" alt="The TEXT app"><br><b>TEXT</b><br><sub>Messages between radios</sub></td>
<td align="center" width="25%"><img src="docs/screenshots/apps/spectrum.png" width="190" alt="The SPECTRUM app"><br><b>SPECTRUM</b><br><sub>Live band and waterfall</sub></td>
<td align="center" width="25%"><img src="docs/screenshots/apps/satellite-rx.png" width="190" alt="The SATELLITE RX app"><br><b>SATELLITE RX</b><br><sub>Follow an FM satellite</sub></td>
<td align="center" width="25%"><img src="docs/screenshots/apps/rx-tools.png" width="190" alt="The RX TOOLS folder"><br><b>App folders</b><br><sub>Up to ten apps in one slot</sub></td>
</tr>
</table>

<div align="center">
<img src="docs/screenshots/games.png" width="860" alt="The 15 games">
</div>

There are also apps for FM radio, channel editing, fox hunting, repeater finding, SSTV and Morse, seven folders with
69 apps, and 15 games. Most of the newer ones have only been tested on a PC, and are marked 🧪 in the list.

**[See every app and game](docs/APPS.md)**

## Make it yours

<div align="center">
<img src="docs/screenshots/uis.png" width="700" alt="The Reticle, Glacier, Pebble, Original, Yetifeng and Kestrel home screens">
<br><br>
<img src="docs/screenshots/uis-new.png" width="860" alt="The Whisper, Beacon, Cockpit, Halo, Rescue, Starship, Dotboard and Mochi home screens">
<img src="docs/screenshots/uis-new-2.png" width="860" alt="The Nixie, Stencil, Topo, Duplex, Terminal, Poster, Metro and Blueprint home screens">
<img src="docs/screenshots/uis-new-3.png" width="860" alt="The Quartz, Carousel, Quest, Boarding, Outrun, Comic, Cassette and Dusk home screens">
<br><sub>30 UIs, each in any of the 136 themes. Only Reticle has been tried on a real AR-5RM</sub>
<br><br>
<img src="docs/screenshots/startup-animations-3d-5.gif" width="760" alt="Art startup animations: Fuji, Pop art, Zen, Jellyfish, Golden tree, Deco, Circles, Lanterns, Whale and Soft clock">
<br><sub>10 of the 44 startup animations. There are 22 pictures too, or use your own</sub>
</div>

**[See all the looks and startup art](docs/LOOKS.md)**

## Keys

| On the home screen | What it does |
|---|---|
| **Menu** | Open the apps |
| **Band** | Choose a channel group |
| **V/M** and **A/B** | Channels or frequency, and switch sides |
| Hold **7** | Dual watch on or off (the UI files, not the baseline) |
| Hold **8** | Power: Low, Mid or High |
| Hold **9** | Screen brightness (the UI files, not the baseline) |
| Hold **#** | Scan |
| Hold **\*** | Lock the keys |

The side keys do what you choose in the CPS. More in [Using the radio](docs/USING.md).

## Transmit limits

| Band | Transmit |
|---|---|
| 137-174, 220-225 and 400-520 MHz | Yes |
| **Airband**, civil (108-137 MHz) and military (225-400 MHz) | **Never.** Receive only |
| Anything else | No |

PTT, VOX, the TX tone key and the apps all go through this check, and no setting turns it off.
`SETTINGS` → `SYSTEM` → `FLOCK`, or **Transmit bands** in the CPS, can only limit it further.

> [!WARNING]
> **Update if you have v0.2.1 or earlier.** Once `TXINH` is off, those can transmit on 136-137 MHz (civil airband)
> and 225-260 MHz (military). v0.2.2 blocks both. Until you update, setting `FLOCK` to anything but `UNLOCK` closes the gap. The [legacy UV-5RM image](docs/INSTALL.md#legacy-uv-5rm-installation)
> has no airband check at all, so keep its `FLOCK` on a band plan too.

**You're responsible for what you transmit:**

- **`TEXT` transmits on its own.** With the app open, the radio replies to any message it receives, so stay on a frequency you're licensed for. Messages aren't encrypted.
- **Ham bands** need a license, and you must identify with your callsign. `TEXT` doesn't send one. Encrypting messages isn't allowed.
- **FRS, GMRS and MURS:** this radio isn't type-accepted for them, so treat them as receive-only. Rules vary by country.
- **Power hasn't been measured.** Check it into a dummy load first.

## Supported radios and firmware

The CPS also works with the UV-21R, UV-5RM, UV-5RM PLUS, UV-25, UV-5RH PRO and UV-5R Mini mods, and with Yetifeng5RM
and Kestrel. Most of that has only been tested on simulated radios, so read the radio and save a backup first. See
[what works on each](docs/CPS.md#supported-radios-and-firmware). It's called BaoForge, and its source is in [its own project](https://github.com/Pyrodrifter/Radio-Mod-CPS).

## Guides

<div align="center">
<a href="docs/INSTALL.md"><img src="docs/screenshots/card-install.png" width="32%" alt="Installing: full steps, command line and troubleshooting"></a>
<a href="docs/USING.md"><img src="docs/screenshots/card-using.png" width="32%" alt="Using the radio: keys, channel groups, FM and TEXT"></a>
<a href="docs/CPS.md"><img src="docs/screenshots/card-cps.png" width="32%" alt="The CPS: every page, and the other radios it works with"></a>
<a href="docs/APPS.md"><img src="docs/screenshots/card-apps.png" width="32%" alt="Every app and game, with pictures"></a>
<a href="docs/LOOKS.md"><img src="docs/screenshots/card-looks.png" width="32%" alt="UIs, themes and startup art"></a>
<a href="docs/TESTED.md"><img src="docs/screenshots/card-tested.png" width="32%" alt="What has been tested"></a>
</div>

[Install](docs/INSTALL.md) · [Using it](docs/USING.md) · [The CPS](docs/CPS.md) · [Apps and games](docs/APPS.md) · [Looks](docs/LOOKS.md) · [What has been tested](docs/TESTED.md) · [Building from source](docs/BUILDING.md)

## Credits and license

This is a fork of [UV-5RM Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) by jakegarrett13-afk.

- Firmware base: [bf-5rh-firmware-open](https://github.com/sophiel-meow/bf-5rh-firmware-open)
- Forked from [UV-5RM Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) by
  jakegarrett13-afk, whose UV-25, PLUS, PRO and Mini versions the CPS also supports
- 13 themes adapted from [Yetifeng5RM](https://github.com/bryceroyal/Yetifeng5RM) by bryceroyal
- [Kestrel](https://github.com/polystirenman/UV-5RM-Kestrel) by polystirenman, for its published
  settings and app slot layout
- Modem settings researched from the UV-K5 community's
  [messenger firmware](https://github.com/kamilsss655/uv-k5-firmware-custom)
- The CPS uses satellite.js for pass prediction. See its [MIT license](https://github.com/Pyrodrifter/Radio-Mod-CPS/blob/main/src/vendor/satellite-LICENSE.md).
- Firmware and project code are licensed under GPL-3.0. See [LICENSE](LICENSE).

Provided as is, with no warranty.
