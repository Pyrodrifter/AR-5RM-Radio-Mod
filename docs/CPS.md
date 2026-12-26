# The CPS

[Back to the README](../README.md)

The PC program for the radio, page by page, and the other radios it works with.

BaoForge is the CPS, the PC program for the radio. Use it in either of two ways:

- **In a browser:** open [AR-5RM_CPS.html](../AR-5RM_CPS.html) in Chrome or Edge. It's one
  file and works offline.
- **As a Windows app:** see [BaoForge for Windows](https://github.com/Pyrodrifter/Radio-Mod-CPS/blob/main/desktop/README.md).

![The CPS channel list, set to AR-5RM](screenshots/cps-channels.png)

<table>
<tr>
<td align="center" width="50%"><img src="screenshots/cps-apps.png" alt="Choosing an app for each of the nine slots"><br><sub>An app for each slot</sub></td>
<td align="center" width="50%"><img src="screenshots/cps-themes.png" alt="Choosing the four themes on an AR-5RM"><br><sub>Themes</sub></td>
</tr>
<tr>
<td align="center" width="50%"><img src="screenshots/cps-keys.png" alt="Choosing what the side keys do"><br><sub>Side keys</sub></td>
<td align="center" width="50%"><img src="screenshots/cps-uv25.png" alt="UV-25 channels with a Bands column"><br><sub>Set to a UV-25, with its bands</sub></td>
</tr>
</table>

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
| **Radio settings** | Everything the radio's own settings menu changes, except battery calibration and the device ID. **Transmit bands** is the band lock. |
| **Side keys** | Choose what the side keys and the BAND key do. |
| **Appearance** | Startup picture, menu background, themes and startup animation. Twenty-two pictures and forty-four animations are built in, or use your own. Pictures are fitted to the radio's screen. Themes can be edited, saved and shared as files. |
| **Startup tone** | Load a built-in tune, including one made for each of the built-in pictures and animations, import MIDI or RTTTL, or type notes, and hear it first. Up to 48 single notes and rests. |
| **Text messages** | Up to eight drafts for the TEXT app, or the ten quick messages on firmware that has them. Up to 50 plain characters each. |
| **Scan lists** | Up to six named lists of up to 32 channels for RADIO WATCH, for example `Local: 1, 3, 5-9`. On an AR-5RM the first write replaces SPECTRUM. |
| **Satellite passes** | Works out passes for the next 48 hours from a location and current orbital elements (TLE), for SATELLITE RX. On an AR-5RM the first write replaces BAND SWEEP. |
| **SSTV picture** | Fit any image to 160 by 120, add your call sign, and write it to the SSTV app. Install SSTV from **Apps & firmware** first. |
| **Apps & firmware** | Choose an app for each slot, open `.app` files, download firmware for your radio, and flash it. |
| **Updates** | Keeps BaoForge itself up to date, automatically if you switch that on. Checks your radio's project for new firmware, apps and themes, and links to the other firmware projects. |

The CPS shows only the pages the chosen radio has.

On the radio, open **RADIO WATCH**, choose a list, and press **Menu** to start
scanning. Press **#** for Recent Activity and **Menu** on a hit to listen.
In **SATELLITE RX**, press **\*** to set the radio's UTC clock, then select a
pass and press **Menu** to track it.

The page is built from the [BaoForge](https://github.com/Pyrodrifter/Radio-Mod-CPS) project. Make changes there. This
project keeps a copy of the finished page, which is the same file for every radio.

## Supported radios and firmware

> [!IMPORTANT]
> On a real AR-5RM, the CPS's code has read the radio and installed apps correctly. Its
> other writes, its **Flash firmware** button, and everything on the other radios have only
> been tested against simulated radios. Support for the others was written from their
> published source code. **Start by reading the radio and saving a backup.**

The UV-21R has been flashed and programmed with it for real, except for its messages, scan lists, passes and SSTV pictures.

| Choose in the CPS | Firmware | Hardware ID | What the CPS can do |
|---|---|---|---|
| **AR-5RM** | This project | `5RHNRF` | Everything above |
| **UV-21R NRF** | [UV-21R Radio Mod](https://github.com/Pyrodrifter/UV-21R-Radio-Mod), the sister project | `UV21NRF` | Everything above, with its own 21 apps |
| **AR-5RM YP07 (test)** | [YP07 test version](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/tree/yp07/YP07%20Firmware) of this firmware, not tried on a real radio yet | `5RHNRFB-YP07` | Same as the AR-5RM, without the SIGNAL and APRS RX apps |
| **UV-5RM** | [UV-5RM Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) | `5RHNRFB-YP07` | Channels and bands, settings, side keys, startup picture and tone, quick messages, apps and firmware |
| **UV-5RM PLUS** | [UV-5RM PLUS Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod) | `5RHNRF` | Same as UV-5RM |
| **UV-25** | [UV-25 Radio Mod](https://github.com/jakegarrett13-afk/UV-25-Radio-Mod) | `UV25NRF` | Same as UV-5RM |
| **Yetifeng5RM** | [Yetifeng5RM](https://github.com/bryceroyal/Yetifeng5RM) by bryceroyal | `5RHNRFB-YP07` | Same as UV-5RM without the startup tone, plus its 13 themes and extra settings |
| **Kestrel** | [Kestrel](https://github.com/polystirenman/UV-5RM-Kestrel) by polystirenman | `5RHNRF B` or `5RHNRFB-YP07` | Channels and bands, settings, side keys, firmware and all 16 app slots |
| **UV-5RH PRO** | [UV-5RH PRO Radio Mod](https://github.com/jakegarrett13-afk/UV-5RH-PRO-RADIO-MOD) | See its project | Channels and bands, quick messages. Flash it with its own tool. |
| **UV-5R Mini** | [UV-5R Mini Radio Mod](https://github.com/jakegarrett13-afk/UV-5R_MINI_RADIO_MOD) | `5RMINI NRFB` or `5MINI NRFB` | Channels and bands, quick messages. Flash it with its own tool. |

### Firmware downloads and apps for other radios

**Firmware downloads:** the Firmware section of **Apps & firmware** lists what fits the
radio you chose. **Use** downloads a file from its project on GitHub, checks that it's the
exact file the CPS knows, and gets it ready to flash. **Save file** keeps a copy. Firmware
for other radios can be saved but not flashed. The list holds the version current when the
CPS was built, so check the project for a newer one. The PRO and Mini aren't in the list,
because they need their own flashing tools.

![Firmware for the UV-5RM, with Kestrel chosen](screenshots/cps-firmware.png)

The apps built into the CPS are for the AR-5RM and UV-21R. For another radio, open the `.app`
files from its own project. If you open a `.BF` file yourself, the CPS refuses one it knows
is for a different radio, but it can't recognize every file. With factory
firmware in the radio, the CPS can only back it up and flash over it.

![The CPS set to Yetifeng5RM, choosing from its 13 themes](screenshots/cps-yetifeng.png)
