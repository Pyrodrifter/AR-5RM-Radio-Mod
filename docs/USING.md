# Using the radio

[Back to the README](../README.md)

Keys, channel groups, FM and TEXT.

![Home screens, menu, modes, scan, settings, FM radio, TEXT, spectrum, fox hunt and arcade](screenshots/radio-screens.png)

![The home screen with each part labelled, and its symbols](screenshots/radio-home.png)

| On the home screen | What it does |
|---|---|
| **Up / Down** | Next channel, or tune in VFO mode |
| Number keys | Type a channel number or a frequency |
| **V/M** | Switch between channels and VFO |
| **A/B** | Switch sides |
| **Menu** | Open the apps |
| **Band** | Choose a channel group. In the list, **Menu** selects one, and holding **Menu** selects it and starts scanning. |
| Hold **#** | Start scanning. **Up** and **Down** set the direction, and **#** (held) or **Exit** stops. |
| Hold **7** | Turn dual watch on or off |
| Hold **8** | Change the power level: Low, Mid or High |
| Hold **9** | Change the screen brightness: full, half, quarter, then an eighth. The radio remembers it. |
| Hold **\*** | Lock or unlock the keys |
| **\*** | Dial DTMF. Hold **Exit** to leave. |
| Side keys | Whatever you set on the CPS's **Side keys** page or in `SETTINGS` → `KEYS` |

![The channel groups, a channel scan, the FM radio and saving a preset](screenshots/radio-scan-fm.png)

The channel groups go by channel number: Marine 1-89, MURS 90-99, FRS 101-122, GMRS 123-199,
PMR446 300-399 and Local from 400. **Custom range** asks for a start and stop frequency.

**FM RADIO:** **Up** and **Down** tune, and holding them seeks the next station. **V/M** switches
between manual tuning and your presets. **Menu** saves a preset. Hold **#** to scan the whole
band and fill the empty presets.

## Listening to the airband

Drawing the screen can be heard as small pops in an AM station. So while one plays, the screen stands still: the signal
meter keeps its last reading, and the RX sign stays lit. Press any key, and it updates for about 3 seconds. Apps still draw while they
are open, so listen from the home screen for the cleanest sound.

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

## Before you transmit

You're responsible for what you transmit. The bands are in the [transmit limits](../README.md#transmit-limits).

- **`TEXT` transmits on its own.** With the app open, the radio replies to any message it receives, so stay on a frequency you're licensed for. Messages aren't encrypted.
- **Ham bands** need a license, and you must identify with your callsign. `TEXT` doesn't send one. Encrypting messages isn't allowed.
- **FRS, GMRS and MURS:** this radio isn't type-accepted for them, so treat them as receive-only. Rules vary by country.
- **Power hasn't been measured.** Check it into a dummy load first.
