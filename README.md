<div align="center">

<img src="docs/screenshots/banner.gif" alt="AR-5RM Radio Mod: 30 UIs, apps, games and CPS, with the radio's screens changing style">

**Custom firmware, apps and a PC editor for the Baofeng AR-5RM (NRF board)**

[![Release](https://img.shields.io/github/v/release/Pyrodrifter/AR-5RM-Radio-Mod?include_prereleases&label=release&color=ffb020)](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases)
[![Radio: 5RHNRF](https://img.shields.io/badge/radio-5RHNRF-4a5058)](#check-your-radio-before-flashing)
[![Firmware: Rust](https://img.shields.io/badge/firmware-Rust-4a5058)](docs/BUILDING.md)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-4a5058)](LICENSE)

[![Download](https://img.shields.io/badge/DOWNLOAD-ffb020?style=for-the-badge)](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases) [![Install](https://img.shields.io/badge/INSTALL-20262b?style=for-the-badge)](#install) [![Looks](https://img.shields.io/badge/LOOKS-20262b?style=for-the-badge)](#pick-your-look) [![Apps](https://img.shields.io/badge/APPS-20262b?style=for-the-badge)](#apps) [![Keys](https://img.shields.io/badge/KEYS-20262b?style=for-the-badge)](#keys) [![Guides](https://img.shields.io/badge/GUIDES-20262b?style=for-the-badge)](#guides)

<table>
<tr>
<td align="center" width="25%"><h3>30</h3><sub>UIs, each with its own menus</sub></td>
<td align="center" width="25%"><h3>136</h3><sub>themes</sub></td>
<td align="center" width="25%"><h3>66</h3><sub>startup pictures and animations</sub></td>
<td align="center" width="25%"><h3>9</h3><sub>app slots, up to ten apps in each</sub></td>
</tr>
</table>

</div>

## Pick your look

<div align="center">
<img src="docs/screenshots/looks.gif" width="860" alt="All 30 home screens in a grid, changing through their four color schemes">
<br><sub>Every UI has its own menus and four color schemes. Only Reticle has been tried on a real AR-5RM</sub>
<br><br>
<img src="docs/screenshots/startup-animations-3d-5.gif" width="760" alt="Art startup animations: Fuji, Pop art, Zen, Jellyfish, Golden tree, Deco, Circles, Lanterns, Whale and Soft clock">
<br><sub>10 of the 44 startup animations. There are 22 pictures too, or use your own</sub>
</div>

**[See every look](docs/LOOKS.md)**

## Check your radio before flashing

Radios that look the same can have different chips. Turn the radio off, then hold **8** while turning it on, and read
the screen. **`5RHNRF` v0.21 or v0.22 on an AR-5RM is the right one.** A user reports that v0.17 works too. Turn it off again without pressing anything else.

<details>
<summary><b>Mine says something else</b></summary>
<br>

| Screen says | What to do |
|---|---|
| `5RHNRF` v0.21 or v0.22, on an AR-5RM | This is the right project |
| `5RHNRF` v0.17, on an AR-5RM | A user reports that receive and transmit work. We haven't tested it ourselves |
| `5RHNRF` on a UV-5RM PLUS | Use the [PLUS firmware](https://github.com/jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod), not this one |
| `5RHNRFB-YP07` | Use the [UV-5RM firmware](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod), or try the [YP07 test version](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/tree/yp07/YP07%20Firmware) of this one. **Nobody has run the test version on a real radio yet** |
| `UV21NRF` | Use the [UV-21R firmware](https://github.com/Pyrodrifter/UV-21R-Radio-Mod) |
| `UV25NRF` | Use the [UV-25 firmware](https://github.com/jakegarrett13-afk/UV-25-Radio-Mod) |
| Anything else | Don't flash it |

</details>

> [!WARNING]
> **Back up your radio before flashing.** There is no documented way back to the factory firmware, and a bad flash can
> brick the radio.

## Install

You need a Baofeng programming cable and a PC with Chrome or Edge. You can start from the factory firmware.

1. **Get the CPS:** open [AR-5RM_CPS.html](AR-5RM_CPS.html), select **Download raw file** at the top right, then open the file. Choose **AR-5RM** at the top.
2. **Back up:** on factory firmware, turn the radio on normally, open **Apps & firmware** and select **Back up factory radio**. It saves the channels and calibration, not the firmware.
3. **Choose the firmware:** the Reticle look is already chosen, or select **Use this UI** under another one.
4. **Flash mode:** plug in the cable, hold both small side buttons, not PTT, and turn the radio on. The screen stays black.
5. **Flash:** tick the box, select **Flash firmware** and choose the cable's port. Don't touch the radio until it's done.
6. **Add the apps:** on the normal screen, select **Read slots**, then **Standard nine** or your own choice, then **Write apps**.

If flashing stops partway, repeat steps 4 and 5. For anything else, see the [full install guide](docs/INSTALL.md).

<details>
<summary><b>What has been tried on a real radio</b></summary>
<br>

- **Flashing from the CPS:** on a UV-21R, but not on an AR-5RM yet. The [command-line tool](docs/INSTALL.md#with-the-command-line) has flashed one, and both send the same data.
- **Back up factory radio:** only on simulated radios. If it fails, use [two Python commands](docs/INSTALL.md#with-the-command-line).

</details>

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

There are also apps for FM radio, channel editing, fox hunting, repeater finding, SSTV, Morse, FT8, APRS, GPS and control
from a computer, and seven folders with 69 apps. Most of the newer ones have only been tested on a PC, and are marked 🧪 in the list.

**[See every app and game](docs/APPS.md)**

## Keys

| On the home screen | What it does |
|---|---|
| **Menu** and **Band** | Open the apps, or choose a channel group |
| **V/M** and **A/B** | Channels or frequency, and switch sides |
| Hold **7**, **8** or **9** | Dual watch, power, screen brightness |
| Hold **#** or **\*** | Scan, or lock the keys |
| **Side keys** | Whatever you choose in the CPS |

More in [Using the radio](docs/USING.md).

## Transmit limits

| Band | Transmit |
|---|---|
| 137-174, 220-225 and 400-520 MHz | Yes |
| **Airband**, civil (108-137 MHz) and military (225-400 MHz) | **Never.** Receive only |
| Anything else | No |

PTT, VOX, the TX tone key and the apps all go through this check, and no setting turns it off.

**You're responsible for what you transmit.** `TEXT` also transmits on its own: with the app open, the radio replies to
any message it receives. Read [Before you transmit](docs/USING.md#before-you-transmit) first.

> [!WARNING]
> **Update if you have v0.2.1 or earlier.** Once `TXINH` is off, those can transmit on 136-137 MHz (civil airband)
> and 225-260 MHz (military). Until you update, setting `FLOCK` to anything but `UNLOCK` closes the gap. The
> [legacy UV-5RM image](docs/INSTALL.md#legacy-uv-5rm-installation) has no airband check at all, so keep its `FLOCK` on a band plan too.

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

The CPS is called [BaoForge](https://github.com/Pyrodrifter/Radio-Mod-CPS). It [works with other radios too](docs/CPS.md#supported-radios-and-firmware), and there's a Windows app.

## Credits and license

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
