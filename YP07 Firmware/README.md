# AR-5RM Radio Mod for 5RHNRFB-YP07 radios (test version)

> **Nobody has run this on a real YP07 radio yet.** It has only been tested in a simulator. There is no known way back to
> the factory firmware, and a bad flash can brick the radio. Flash it at your own risk.

All 30 UIs, the themes, app folders and startup art of the AR-5RM firmware, for radios with the other radio chip. The chip is
set up the way [UV-5RM Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) by jakegarrett13-afk does it. If
you want something that is already in use on these radios, use that one.

## Which radios

Hold **8** while turning the radio on. The screen has to say `5RHNRFB-YP07`. Don't use these files on a radio that says
`5RHNRF`, and don't use the `AR-5RM_...BF` files on a YP07.

The firmware checks the radio chip when it starts. In the simulator, the wrong file leaves the screen blank and changes
nothing in the radio's memory, so you can go back to flash mode and flash the right one.

## Installing

1. Open [BaoForge on its website](https://pyrodrifter.github.io/Radio-Mod-CPS/app/) in Chrome or Edge, and choose
   **AR-5RM YP07 (test)** at the top.
2. Back up the factory radio first, with **Back up factory radio** on the Firmware page. Keep that file.
3. Pick a UI there, or open a .BF file from this folder, and follow the flashing steps.
4. Install SETTINGS and the other apps you want.
5. Transmit is on from the first start, so fit an antenna or a dummy load before you press PTT.

Coming from Kestrel? Empty its app slots 10 to 16 first. This firmware keeps its channels and settings there.

## Not for this version

- **SIGNAL:** its airband settings are for the AR-5RM's chip.
- **APRS RX:** only runs on the AR-5RM's chip.

## What was checked, all in a simulator

- The chip's settings are the same as UV-5RM Radio Mod's: FM and transmit on VHF and UHF, and airband AM.
- All 30 UIs start, draw, and stay still during airband audio.
- All 39 app files open and close, and PTT works afterwards.
- It doesn't transmit on airband, without factory calibration, or because of data on the cable.
- The factory channels, settings and calibration are left as they were.

## If you try it

First receive on VHF and UHF and listen to an airband channel. Then press PTT on **Low into a dummy load**, and check Mid and
High with a power meter. Then tell me how it went, good or bad, where you found this link.

`SHA256.txt` lists the checksums. The source is in this repository; build it with the `yp07` feature.
