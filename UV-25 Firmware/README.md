# AR-5RM Radio Mod for the UV-25 (test version)

> **So far this has run on one real UV-25.** Everything else was tested in a simulator. There is no known way back to the
> factory firmware, and a bad flash can brick the radio. Flash it at your own risk.

All 30 UIs, the themes, app folders and startup art of the AR-5RM firmware, for the UV-25. How the UV-25 is wired comes from
[UV-25 Radio Mod](https://github.com/jakegarrett13-afk/UV-25-Radio-Mod) by jakegarrett13-afk, who worked it out on a real
one. If you want something that is already in use on this radio, use that one.

## Which radios

Hold **8** while turning the radio on. The screen has to say `UV25NRF`. Don't use these files on any other radio, and don't
use the `AR-5RM_...BF` files on a UV-25: the power switch is wired differently, so the radio would turn itself off.

If the radio chip isn't the one this is for, the screen says `WRONG RF CHIP` and nothing in the radio's memory changes.

## Installing

1. Open [BaoForge on its website](https://pyrodrifter.github.io/Radio-Mod-CPS/app/) in Chrome or Edge, and choose **UV-25 with 30 UIs (test)** at the top. You don't need
   Python. The BaoForge file and Windows app don't have it yet: they are still version 0.3.4.
2. Back up the factory radio first, with **Back up factory radio** on the Firmware page. Keep that file.
3. Pick a UI there and select **Continue to step 3**. Turn the radio off, hold **both side buttons below PTT** and turn it on. The screen stays dark. Flash it.
4. When the normal screen shows, install SETTINGS and the other apps you want.
5. Transmit is on from the first start, so fit an antenna or a dummy load before you press PTT.

SSTV, MORSE, DIGITAL and SERIAL need the versions in `Apps`, which BaoForge installs by itself. The AR-5RM's own would stop
sending at once. All other apps are the same files as on the AR-5RM.

## Keys

| Key | Press | Hold |
|---|---|---|
| Top side key | The function you set for S1 | The one for S1 long |
| Middle side key | Channels or frequency (V/M) | The one for S2 long |
| Bottom side key | Mode menu | Flashlight, or the one for BAND long |
| Exit | Other side (A/B), if nothing is typed | |

In apps, the top key is A/B, or side key 1 when held. The middle one is V/M, or side key 2 when held. `S2-SH` in SETTINGS
has no key on this radio.

PTT works after about a tenth of a second, so that plugging in a headset doesn't transmit.

## What was checked in a simulator

- The radio chip is set up like UV-25 Radio Mod does it, for FM and transmit on VHF and UHF. Five settings follow the AR-5RM
  firmware instead, for squelch, airband audio and automatic frequency control.
- All 30 UIs start, look the same as on the AR-5RM, and turn off with the knob.
- Every key and side key, on the home screen and in ten apps.
- It doesn't transmit on airband, without factory calibration, or because of data on the cable.
- The apps that send by themselves stop when the knob is turned.
- The factory channels, settings and calibration are left as they were.

## If you try it

Check that the picture is the right way up, and that the knob turns the radio off. Then receive on VHF and UHF. Then press PTT
on **Low into a dummy load**. Change a setting, turn the radio off and on, and see if it was kept. Then tell me how it went,
good or bad, where you found this link.

`SHA256.txt` lists the checksums. The source is in this repository; build it with the `uv25` feature.
