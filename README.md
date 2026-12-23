<div align="center">

<img src="docs/screenshots/banner.gif" alt="AR-5RM Radio Mod: firmware, apps, games and CPS, with the radio's screens changing">

**Custom firmware, add-on apps and a PC editor for the Baofeng AR-5RM (NRF board)**

[![Release](https://img.shields.io/github/v/release/Pyrodrifter/AR-5RM-Radio-Mod?include_prereleases&label=release&color=ffb020)](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases)
[![Radio: 5RHNRF](https://img.shields.io/badge/radio-5RHNRF-4a5058)](#check-your-radio-before-flashing)
[![Firmware: Rust](https://img.shields.io/badge/firmware-Rust-4a5058)](#building-from-source)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-4a5058)](LICENSE)

[**Download**](https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases) · [Check your radio](#check-your-radio-before-flashing) · [Apps](#apps) · [Games](#games) · [CPS](#the-cps) · [Install](#install-on-ar-5rm-nrf) · [Keys](#using-the-radio) · [Transmit limits](#transmit-limits) · [Radios](#supported-radios-and-firmware) · [Build](#building-from-source)

</div>

- **A home screen you can read:** big channel names, a real signal meter, and symbols for bandwidth, power and tones.
- **Pick your apps:** nine slots to fill as you like, from texting and spectrum to Solitaire. Seven app folders hold 69 apps in seven slots.
- **15 games**, all in one app or in five smaller packs, including three board games against the radio.
- **Make it yours:** themes, startup pictures, animations and tunes.
- **One offline page to run it all:** the CPS edits channels, installs apps and flashes firmware. It also works with eight other radios and firmwares.

> [!WARNING]
> **Check the hardware ID and back up your radio before flashing.** The tested hardware has no documented
> recovery path back to its factory firmware. A bad flash can brick the radio. Radios that look alike can need
> different firmware.

## On the radio

<div align="center">
<img src="docs/screenshots/radio-screens.png" width="860" alt="Home screens, menu, modes, scan, settings, FM radio, TEXT, spectrum, fox hunt and arcade">
<br><sub>The radio's own screens, drawn by the <a href="UV-5RM%20Custom%20Firmware/source-changes/emulator/README.md">screen emulator</a></sub>
</div>

### UIs

<div align="center">
<img src="docs/screenshots/ui/colors.png" width="860" alt="The Current, Clean, Rounded, Original, Yetifeng and Kestrel home screens in five themes">
</div>

On an AR-5RM, **Apps & firmware** in the CPS has six UIs to flash. Current, Clean and Rounded are
this project's. The others were redrawn for the AR-5RM from other projects:

- **Original**, by [jakegarrett13-afk](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod)
- **Yetifeng**, by [bryceroyal](https://github.com/bryceroyal/Yetifeng5RM) (GPL-3.0)
- **Kestrel**, by [polystirenman](https://github.com/polystirenman/UV-5RM-Kestrel) (GPL-3.0)

They are the same firmware apart from the screens, and every theme works on all of them. All six have
two keys the baseline doesn't: hold **7** for dual watch and hold **9** for screen brightness. Features
that only exist in the other projects' own firmware are not included. The five other UIs have been checked
in the emulator, not yet on a radio.

### Themes

<div align="center">
<img src="docs/screenshots/radio-themes.png" width="860" alt="The same dual watch home screen in four themes">
<br><sub>Night Ops, Recon, Naval and Light. The CPS has 27 to pick from, or make your own.</sub>
</div>

### Startup pictures and animations

<div align="center">
<img src="docs/screenshots/startup-animations.gif" width="760" alt="Startup animations: Liftoff, Campfire, Visitors and Lighthouse">
<br><br>
<img src="docs/screenshots/startup-pictures.png" width="760" alt="Startup pictures: Sunset tower, Carrier, Radar, Night pass, Beacon, City lights, Aurora, Ground station, Terminal and Operator">

<img src="docs/screenshots/startup-animations-3d.gif" width="760" alt="3D startup animations: Blocks, Night drive, Orbit, Power on, Strike and Aero">

<img src="docs/screenshots/startup-animations-3d-2.gif" width="760" alt="More 3D startup animations: Turkey, Pipes, Dolphin and Warp">

<img src="docs/screenshots/startup-animations-3d-3.gif" width="760" alt="Modern and arty startup animations: Silk, Liquid, Ripple, Letters, Mobile, Tiles, Crane, One line, Hologram, Ink and Kaleidoscope">

<img src="docs/screenshots/startup-animations-3d-4.gif" width="760" alt="Art startup animations: Paper sea, Starry, Boogie, Op art, Cut outs, Koi, Threads, Bloom and Stairs">

<img src="docs/screenshots/startup-animations-3d-5.gif" width="760" alt="Art startup animations: Fuji, Pop art, Zen, Jellyfish, Golden tree, Deco, Circles, Lanterns, Whale and Soft clock">

<img src="docs/screenshots/startup-pictures-3d.png" width="760" alt="3D startup pictures: Handheld, Sky island, Vacuum tubes, Dish array, Rover, Table radio, Meadow and Aquarium">

<img src="docs/screenshots/startup-pictures-3d-2.png" width="760" alt="More 3D startup pictures: Eco city, Arcade cabinet, Submarine and Lava lamps">
<br><sub>44 animations and 22 pictures are built into the CPS, or use your own</sub>
</div>

## Apps

The firmware comes with no apps installed. Choose one for each of the nine slots in the CPS. **SETTINGS** always has a
slot, because it holds the radio's own menus.

🧪 means it's new. It passes the simulator and emulator, but has had little or no use on a radio so far.

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/text.png" width="190" alt="The TEXT app"><br><b>TEXT</b><br><sub>Messages of up to 50 characters between radios, with retries and delivery check</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/fm.png" width="190" alt="The FM app"><br><b>FM</b><br><sub>Broadcast FM with presets, a signal meter and an auto-scan</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/chan-mgr.png" width="190" alt="The CHAN MGR app"><br><b>CHAN MGR</b><br><sub>Edit, move and sort channels on the radio</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/search-qt-scan.png" width="190" alt="The SEARCH/QT SCAN app"><br><b>SEARCH/QT SCAN</b><br><sub>Find a nearby signal's frequency, or a channel's tone</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/spectrum.png" width="190" alt="The SPECTRUM app"><br><b>SPECTRUM</b><br><sub>Live band spectrum and waterfall</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/band-sweep.png" width="190" alt="The BAND SWEEP app"><br><b>BAND SWEEP</b><br><sub>Sweep a whole band for activity</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/fox-hunt.png" width="190" alt="The FOX HUNT app"><br><b>FOX HUNT</b><br><sub>Signal meter and rough distance for finding a transmitter</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/rpt-finder.png" width="190" alt="The RPT FINDER app"><br><b>RPT FINDER</b><br><sub>Work out a repeater's input frequency and tone</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/radio-watch.png" width="190" alt="The RADIO WATCH app"><br><b>RADIO WATCH</b><br><sub>Scan named channel lists from the CPS and listen to recent hits</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/satellite-rx.png" width="190" alt="The SATELLITE RX app"><br><b>SATELLITE RX</b><br><sub>Follow an FM satellite downlink, with Doppler correction</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/weather.png" width="190" alt="The WEATHER app"><br><b>WEATHER</b> 🧪<br><sub>Check the seven NOAA channels and play the strongest</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/signal-graph.png" width="190" alt="The SIGNAL GRAPH app"><br><b>SIGNAL GRAPH</b> 🧪<br><sub>Signal strength over time, and A/B antenna comparison</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/sstv.png" width="190" alt="The SSTV app"><br><b>SSTV</b> 🧪<br><sub>Send a picture from the CPS over the air in 37 seconds. Needs a ham license</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/toolbox.png" width="190" alt="The TOOLBOX app"><br><b>TOOLBOX</b> 🧪<br><sub>Timers, a calculator for antennas, power, SWR and horizon, and a US band guide</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/activity-log.png" width="190" alt="The ACTIVITY LOG app"><br><b>ACTIVITY LOG</b> 🧪<br><sub>When a channel was busy, for how long and how strong</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/morse.png" width="190" alt="The MORSE app"><br><b>MORSE</b> 🧪<br><sub>Silent keying practice, and a fox-hunt beacon. The beacon needs a ham license</sub></td>
</tr>
</table>

### App folders: 69 apps in seven slots

<img src="docs/screenshots/apps/field-kit.png" width="190" align="right" alt="The FIELD KIT list, with ten apps">
<img src="docs/screenshots/apps/rx-tools.png" width="190" align="right" alt="The RX TOOLS list, with nine apps">

An app folder takes one slot and opens as a list. Choose an app with the arrows and **Menu**, or press its number
(0 is the tenth). **Exit** goes back to the list. Nothing in these folders transmits or makes a sound of its own.

- **RX TOOLS** 🧪 holds SPECTRUM, BAND SWEEP, FOX HUNT, RPT FINDER, WEATHER, SIGNAL GRAPH and ACTIVITY LOG, the same as
  the separate apps, plus SCANNER and NOISE CHECK. The first seven have been tried on an AR-5RM v0.22.
- **FIELD KIT** 🧪 holds GRID, SUN AND MOON, LIGHT, RADIO TALK, HAM QUIZ, RESISTOR, COUNTER, DICE,
  UNITS and COAX.
- **FUN BOX** 🧪 holds ECHO, REACTION, TIC TAC TOE, CHESS, MAZE, LIFE, SECRET WORD, LANDER, BLACKJACK and SHOW.
- **RADIO LAB** 🧪 holds TOUCH TONES, SOUND SCOPE, SIGNAL SHAPE, CLEAR CHANNEL, KEY FOB, TONE CODES, CALL SIGNS, HORIZON,
  QR CODE and CALCULATOR.
- **GAME ROOM** 🧪 holds PONG, CACTUS RUN, FLAP, ROCKS, BATTLESHIP, FIFTEEN, BOX PUSH, LIGHT TRAILS, DUNGEON and CAVERNS.
- **TRAIL KIT** 🧪 holds CHECK IN, PACE COUNT, CROSS FIX, STORM, SEARCH PLAN, FEELS LIKE, AIR SIGNALS, SEA FLAGS, CPR PACE
  and BIG SIGN.
- **GAME VAULT** 🧪 holds MUNCHER, SKY SHIELD, MINI GOLF, CANNONS, NIGHT DRIVE, FIVE DICE, GEMS, VIDEO POKER, SWITCHES
  and STACKER.

SETTINGS always takes one slot, so all seven folders leave one free for TEXT, FM or another app.

<br clear="right">

These 62 come only in the folders. First RX TOOLS, FIELD KIT and FUN BOX:

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/scanner.png" width="190" alt="The SCANNER app"><br><b>SCANNER</b> 🧪<br><sub>RX TOOLS. Marine, railroad, aircraft, FRS/GMRS, MURS and business channels, ready to scan</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/noise-check.png" width="190" alt="The NOISE CHECK app"><br><b>NOISE CHECK</b> 🧪<br><sub>RX TOOLS. Background noise on six bands, and what changes when you switch something off</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/grid.png" width="190" alt="The GRID app"><br><b>GRID</b> 🧪<br><sub>Distance and direction between two grid squares</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/sun-and-moon.png" width="190" alt="The SUN AND MOON app"><br><b>SUN AND MOON</b> 🧪<br><sub>Sunrise, sunset and the moon for any day</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/light.png" width="190" alt="The LIGHT app"><br><b>LIGHT</b> 🧪<br><sub>The screen as a lamp in white, red, amber or green, plus blink and SOS</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/radio-talk.png" width="190" alt="The RADIO TALK app"><br><b>RADIO TALK</b> 🧪<br><sub>The alphabet, Q codes, signal reports and radio words</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/ham-quiz.png" width="190" alt="The HAM QUIZ app"><br><b>HAM QUIZ</b> 🧪<br><sub>47 practice questions with a score</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/resistor.png" width="190" alt="The RESISTOR app"><br><b>RESISTOR</b> 🧪<br><sub>Color bands to ohms, for four and five bands</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/counter.png" width="190" alt="The COUNTER app"><br><b>COUNTER</b> 🧪<br><sub>Four counters on four keys</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/dice.png" width="190" alt="The DICE app"><br><b>DICE</b> 🧪<br><sub>Up to six dice, from D4 to D100</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/units.png" width="190" alt="The UNITS app"><br><b>UNITS</b> 🧪<br><sub>Miles, feet, inches, degrees, pounds, gallons, PSI and acres to metric, and back</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/coax.png" width="190" alt="The COAX app"><br><b>COAX</b> 🧪<br><sub>What seven common cables lose at 50, 146 and 440 MHz, and how many watts reach the antenna</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/echo.png" width="190" alt="The ECHO app"><br><b>ECHO</b> 🧪<br><sub>Repeat a pattern of lights that gets longer</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/reaction.png" width="190" alt="The REACTION app"><br><b>REACTION</b> 🧪<br><sub>Your reaction time over five tries</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/tic-tac-toe.png" width="190" alt="The TIC TAC TOE app"><br><b>TIC TAC TOE</b> 🧪<br><sub>Against the radio. On HARD it never loses</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/maze.png" width="190" alt="The MAZE app"><br><b>MAZE</b> 🧪<br><sub>A new maze every time, bigger each level</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/life.png" width="190" alt="The LIFE app"><br><b>LIFE</b> 🧪<br><sub>Conway's game of life, with six famous patterns</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/secret-word.png" width="190" alt="The SECRET WORD app"><br><b>SECRET WORD</b> 🧪<br><sub>Guess a radio word before the mast falls</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/lander.png" width="190" alt="The LANDER app"><br><b>LANDER</b> 🧪<br><sub>Land gently on a pad that gets narrower</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/blackjack.png" width="190" alt="The BLACKJACK app"><br><b>BLACKJACK</b> 🧪<br><sub>For play chips, against a dealer</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/show.png" width="190" alt="The SHOW app"><br><b>SHOW</b> 🧪<br><sub>Stars, falling letters, a bouncing sign, plasma and fireworks</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/chess.png" width="190" alt="The CHESS app"><br><b>CHESS</b> 🧪<br><sub>All the rules, three levels, against the radio</sub></td>
</tr>
</table>

**RADIO LAB**

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/touch-tones.png" width="190" alt="The TOUCH TONES app"><br><b>TOUCH TONES</b> 🧪<br><sub>Shows the keys someone presses on another radio while it sends</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/sound-scope.png" width="190" alt="The SOUND SCOPE app"><br><b>SOUND SCOPE</b> 🧪<br><sub>How loud the sound on your channel is, as a moving picture</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/signal-shape.png" width="190" alt="The SIGNAL SHAPE app"><br><b>SIGNAL SHAPE</b> 🧪<br><sub>Where a signal sits around your channel, and how wide it is</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/clear-channel.png" width="190" alt="The CLEAR CHANNEL app"><br><b>CLEAR CHANNEL</b> 🧪<br><sub>Listens to every FRS/GMRS or MURS channel and names the quietest</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/key-fob.png" width="190" alt="The KEY FOB app"><br><b>KEY FOB</b> 🧪<br><sub>Does a remote send, and near which frequency? Measures strength only</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/tone-codes.png" width="190" alt="The TONE CODES app"><br><b>TONE CODES</b> 🧪<br><sub>Privacy codes 1 to 121 as real CTCSS and DCS tones</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/call-signs.png" width="190" alt="The CALL SIGNS app"><br><b>CALL SIGNS</b> 🧪<br><sub>The country of a call sign, and the states of a US one</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/horizon.png" width="190" alt="The HORIZON app"><br><b>HORIZON</b> 🧪<br><sub>How far two antennas can see each other</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/qr-code.png" width="190" alt="The QR CODE app"><br><b>QR CODE</b> 🧪<br><sub>Type a call sign, address or text for a phone to scan</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/calculator.png" width="190" alt="The CALCULATOR app"><br><b>CALCULATOR</b> 🧪<br><sub>Exact to four decimals</sub></td>
</tr>
</table>

**GAME ROOM**

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/pong.png" width="190" alt="The PONG app"><br><b>PONG</b> 🧪<br><sub>Against the radio, first to seven</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/cactus-run.png" width="190" alt="The CACTUS RUN app"><br><b>CACTUS RUN</b> 🧪<br><sub>Jump, and hold for a higher jump</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/flap.png" width="190" alt="The FLAP app"><br><b>FLAP</b> 🧪<br><sub>One key, and gaps that get smaller</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/rocks.png" width="190" alt="The ROCKS app"><br><b>ROCKS</b> 🧪<br><sub>Turn, push and shoot. Big rocks break into smaller ones</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/battleship.png" width="190" alt="The BATTLESHIP app"><br><b>BATTLESHIP</b> 🧪<br><sub>Find the radio's five ships before it finds yours</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/fifteen.png" width="190" alt="The FIFTEEN app"><br><b>FIFTEEN</b> 🧪<br><sub>Slide the numbers into order</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/box-push.png" width="190" alt="The BOX PUSH app"><br><b>BOX PUSH</b> 🧪<br><sub>Ten levels, each checked to be possible</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/light-trails.png" width="190" alt="The LIGHT TRAILS app"><br><b>LIGHT TRAILS</b> 🧪<br><sub>Don't hit a trail. Five rounds win</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/dungeon.png" width="190" alt="The DUNGEON app"><br><b>DUNGEON</b> 🧪<br><sub>A maze from the inside, in 3D, with a map</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/caverns.png" width="190" alt="The CAVERNS app"><br><b>CAVERNS</b> 🧪<br><sub>Eight floors down to the crown. Every step is a turn</sub></td>
</tr>
</table>

**TRAIL KIT**

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/check-in.png" width="190" alt="The CHECK IN app"><br><b>CHECK IN</b> 🧪<br><sub>Nine teams, and whose radio check is late</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/pace-count.png" width="190" alt="The PACE COUNT app"><br><b>PACE COUNT</b> 🧪<br><sub>Ranger beads: one key every 100 meters</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/cross-fix.png" width="190" alt="The CROSS FIX app"><br><b>CROSS FIX</b> 🧪<br><sub>Two bearings from two places give the distance to a signal</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/storm.png" width="190" alt="The STORM app"><br><b>STORM</b> 🧪<br><sub>From flash to thunder: how far, coming closer or not, and when it's safe again</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/search-plan.png" width="190" alt="The SEARCH PLAN app"><br><b>SEARCH PLAN</b> 🧪<br><sub>The chance to find something, from searchers, hours and spacing</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/feels-like.png" width="190" alt="The FEELS LIKE app"><br><b>FEELS LIKE</b> 🧪<br><sub>Wind chill and heat index, with the warnings that belong to them</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/air-signals.png" width="190" alt="The AIR SIGNALS app"><br><b>AIR SIGNALS</b> 🧪<br><sub>The ground signs that aircraft crews know, and what they mean</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/sea-flags.png" width="190" alt="The SEA FLAGS app"><br><b>SEA FLAGS</b> 🧪<br><sub>The 26 signal flags and what each one says</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/cpr-pace.png" width="190" alt="The CPR PACE app"><br><b>CPR PACE</b> 🧪<br><sub>110 pushes a minute, breaths after 30, change places after two minutes</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/big-sign.png" width="190" alt="The BIG SIGN app"><br><b>BIG SIGN</b> 🧪<br><sub>Your words across the whole screen, to read from far away</sub></td>
</tr>
</table>

**GAME VAULT**

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/muncher.png" width="190" alt="The MUNCHER app"><br><b>MUNCHER</b> 🧪<br><sub>Eat every dot. Four ghosts hunt you</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/sky-shield.png" width="190" alt="The SKY SHIELD app"><br><b>SKY SHIELD</b> 🧪<br><sub>Shoot ahead of the rockets and save six towns</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/mini-golf.png" width="190" alt="The MINI GOLF app"><br><b>MINI GOLF</b> 🧪<br><sub>Nine holes with walls, sand and water. Each can be done under par</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/cannons.png" width="190" alt="The CANNONS app"><br><b>CANNONS</b> 🧪<br><sub>Angle, force and wind, against the radio</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/night-drive.png" width="190" alt="The NIGHT DRIVE app"><br><b>NIGHT DRIVE</b> 🧪<br><sub>A dark road, other cars and the clock</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/five-dice.png" width="190" alt="The FIVE DICE app"><br><b>FIVE DICE</b> 🧪<br><sub>Three rolls a turn and thirteen lines to fill</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/gems.png" width="190" alt="The GEMS app"><br><b>GEMS</b> 🧪<br><sub>Swap two to get three alike. Forty swaps</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/video-poker.png" width="190" alt="The VIDEO POKER app"><br><b>VIDEO POKER</b> 🧪<br><sub>Jacks or better, for points only</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/switches.png" width="190" alt="The SWITCHES app"><br><b>SWITCHES</b> 🧪<br><sub>Put out all the lights. Every level can be solved</sub></td>
<td align="center" valign="top" width="25%"><img src="docs/screenshots/apps/stacker.png" width="190" alt="The STACKER app"><br><b>STACKER</b> 🧪<br><sub>Drop each floor on the one below</sub></td>
</tr>
</table>

SUN AND MOON needs your position for the sun times. Set it in the radio's SETTINGS. The HAM QUIZ questions are our own,
not the official exam questions. COAX uses typical figures from [Universal Radio](https://www.universal-radio.com/catalog/cable/coaxperf.html)
and, for LMR-600, [Santa Clara County ARES/RACES](https://scc-ares-races.org/operations/equipment/antenna/cable).

TONE CODES follows [Motorola's Talkabout list](https://www.repeater-builder.com/motorola/pdfs/talkabout-privacy-codes.pdf).
Other brands may number their codes differently. CALL SIGNS follows the
[international prefix table](https://en.wikipedia.org/wiki/ITU_prefix), and a US station may have moved since it got its call.
TOUCH TONES, SOUND SCOPE and KEY FOB use parts of the receiver that we haven't tried on a real radio yet.
KEY FOB doesn't read, store or send a remote's code.

AIR SIGNALS follows [ICAO Annex 12](https://ffac.ch/wp-content/uploads/2019/12/ICAO-Annex-12-Search-and-Rescue-9th-ed.-amd.-19-2024.pdf),
and SEA FLAGS the [international signal flags](https://en.wikipedia.org/wiki/International_maritime_signal_flags).
FEELS LIKE uses the National Weather Service's [heat index](https://www.wpc.ncep.noaa.gov/html/heatindex_equation.shtml) and
[wind chill](https://www.weather.gov/safety/cold-wind-chill-chart) formulas, for U.S. units. STORM counts
[five seconds for a mile](https://www.noaa.gov/jetstream/learning-lesson-determining-distance-to-thunderstorm).
SEARCH PLAN uses the [formula for a random search](https://apps.dtic.mil/sti/pdfs/ADA014558.pdf), so it's an estimate.
CPR PACE keeps the time for people who have learned CPR. It doesn't replace a course or a call to emergency services.

**Also in [`apps/`](UV-5RM%20Custom%20Firmware/apps):** APRS RX (experimental, see below), and the bench tools SCRAMBLE LAB and TX LAB.

<details>
<summary><b>APRS RX bench test</b></summary>
<br>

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

</details>

> [!NOTE]
> The apps and game packs marked 🧪 are new in v0.2.2, and most have only been tested on a PC.
> SCANNER, NOISE CHECK and the folders FIELD KIT, FUN BOX, RADIO LAB, GAME ROOM, TRAIL KIT and GAME VAULT are newer
> than that release. They're in the CPS page here, and have only run on a PC.

## Games

**GAMES** 🧪 holds all 15 in one app and takes two slots. The five packs hold three games each and take one slot each.
All of them save your high scores.

<div align="center">
<img src="docs/screenshots/games.png" width="900" alt="The 15 games: Snake II, Space Impact, Rapid Roll, Blocks, Minesweeper, 2048, Breakout, Invaders, Road Hopper, Four in a Row, Reversi, Checkers, Solitaire, Sudoku and Code Breaker">
</div>

| Pack | Games |
|---|---|
| **GAMES** 🧪 | All 15, from one menu. Uses two slots: GAMES and GAMES DATA |
| **ARCADE** | Snake II, Space Impact, Rapid Roll |
| **PUZZLES** | Blocks, Minesweeper, 2048 |
| **ARCADE 2** 🧪 | Breakout, Invaders, Road Hopper |
| **BOARD GAMES** 🧪 | Four in a Row, Reversi and Checkers against the radio, at three levels |
| **BRAIN GAMES** 🧪 | Solitaire, Sudoku (18 puzzles), Code Breaker |

Keys follow old phones: **2 4 6 8** move, **5** starts, fires,
rotates or opens, **Menu** pauses and **Exit** returns to the game list. Each
game shows its own keys before it starts, and most board and brain games let you pick a level there. High
scores are kept in the last 4 KB of each pack's own slot, so reinstalling a
pack clears them. The games are silent, because the app tone call keys the
transmitter.

GAMES needs its second slot, **GAMES DATA**. Choose GAMES in the CPS and it adds GAMES DATA to a free slot, or
asks you to choose one. Its scores are its own, so it starts without the ones from the packs. It has been
tested in the emulators and on an AR-5RM v0.22.

<details>
<summary><b>Swapping packs from the command line</b></summary>
<br>

`apps/arcade.app`, `apps/arcade 2.app`, `apps/board games.app`, `apps/brain games.app` and
`apps/puzzles.app` each hold a menu and three games, and each takes one app slot. Choose them in the CPS, or swap them in from the command line.
To replace FOX HUNT and RPT FINDER (the
script refuses unless the slot holds the app named, and verifies everything
afterwards):

```powershell
py source-changes\replace_app.py COM3 LOGO.rgb565 64 "FOX HUNT" apps/arcade.app
py source-changes\replace_app.py COM3 LOGO.rgb565 64 "RPT FINDER" apps/puzzles.app
```

`LOGO.rgb565` is only compared afterwards, to confirm the boot logo was left
alone.

</details>

## The CPS

The CPS is the PC program for the radio. Use it in either of two ways:

- **In a browser:** open [AR-5RM_CPS.html](AR-5RM_CPS.html) in Chrome or Edge. It's one
  file and works offline.
- **As a Windows app:** see [Radio Mod CPS for Windows](desktop-cps/README.md).

![The CPS channel list, set to AR-5RM](docs/screenshots/cps-channels.png)

<table>
<tr>
<td align="center" width="50%"><img src="docs/screenshots/cps-apps.png" alt="Choosing an app for each of the nine slots"><br><sub>An app for each slot</sub></td>
<td align="center" width="50%"><img src="docs/screenshots/cps-themes.png" alt="Choosing the four themes on an AR-5RM"><br><sub>Themes</sub></td>
</tr>
<tr>
<td align="center" width="50%"><img src="docs/screenshots/cps-keys.png" alt="Choosing what the side keys do"><br><sub>Side keys</sub></td>
<td align="center" width="50%"><img src="docs/screenshots/cps-uv25.png" alt="UV-25 channels with a Bands column"><br><sub>Set to a UV-25, with its bands</sub></td>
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
| **Scan lists** | Up to six named lists of up to 32 channels for RADIO WATCH, for example `Local: 1, 3, 5-9`. The first write replaces SPECTRUM. |
| **Satellite passes** | Works out passes for the next 48 hours from a location and current orbital elements (TLE), for SATELLITE RX. The first write replaces BAND SWEEP. |
| **SSTV picture** | Fit any image to 160 by 120, add your call sign, and write it to the SSTV app. Install SSTV from **Apps & firmware** first. |
| **Apps & firmware** | Choose an app for each slot, open `.app` files, download firmware for your radio, and flash it. |
| **Updates** | Checks this project's GitHub releases when you ask, and links to the other firmware projects. |

The CPS shows only the pages the chosen radio has.

On the radio, open **RADIO WATCH**, choose a list, and press **Menu** to start
scanning. Press **#** for Recent Activity and **Menu** on a hit to listen.
In **SATELLITE RX**, press **\*** to set the radio's UTC clock, then select a
pass and press **Menu** to track it.

To rebuild the page after a change, run `py source-changes\build_cps.py` from
`UV-5RM Custom Firmware`.

## Supported radios and firmware

> [!IMPORTANT]
> On a real AR-5RM, the CPS's code has read the radio and installed apps correctly. Its
> other writes, its **Flash firmware** button, and everything on the other radios have only
> been tested against simulated radios. Support for the others was written from their
> published source code. **Start by reading the radio and saving a backup.**

The UV-21R project also has its own CPS, already tested on a real UV-21R.

| Choose in the CPS | Firmware | Hardware ID | What the CPS can do |
|---|---|---|---|
| **AR-5RM** | This project | `5RHNRF` | Everything above |
| **UV-21R NRF** | [UV-21R Radio Mod](https://github.com/Pyrodrifter/UV-21R-Radio-Mod), the sister project | `UV21NRF` | Channels, settings, side keys, appearance except animation, startup tone, apps and firmware |
| **UV-5RM** | [UV-5RM Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod) | `5RHNRFB-YP07` | Channels and bands, settings, side keys, startup picture and tone, quick messages, apps and firmware |
| **UV-5RM PLUS** | [UV-5RM PLUS Radio Mod](https://github.com/jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod) | `5RHNRF` | Same as UV-5RM |
| **UV-25** | [UV-25 Radio Mod](https://github.com/jakegarrett13-afk/UV-25-Radio-Mod) | `UV25NRF` | Same as UV-5RM |
| **Yetifeng5RM** | [Yetifeng5RM](https://github.com/bryceroyal/Yetifeng5RM) by bryceroyal | `5RHNRFB-YP07` | Same as UV-5RM without the startup tone, plus its 13 themes and extra settings |
| **Kestrel** | [Kestrel](https://github.com/polystirenman/UV-5RM-Kestrel) by polystirenman | `5RHNRF B` or `5RHNRFB-YP07` | Channels and bands, settings, side keys, firmware and all 16 app slots |
| **UV-5RH PRO** | [UV-5RH PRO Radio Mod](https://github.com/jakegarrett13-afk/UV-5RH-PRO-RADIO-MOD) | See its project | Channels and bands, quick messages. Flash it with its own tool. |
| **UV-5R Mini** | [UV-5R Mini Radio Mod](https://github.com/jakegarrett13-afk/UV-5R_MINI_RADIO_MOD) | `5RMINI NRFB` or `5MINI NRFB` | Channels and bands, quick messages. Flash it with its own tool. |

<details>
<summary><b>Firmware downloads and apps for other radios</b></summary>
<br>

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

</details>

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
| `UV21NRF` | Use the [UV-21R firmware](https://github.com/Pyrodrifter/UV-21R-Radio-Mod) |
| Other identifiers | See [Supported radios](#supported-radios-and-firmware). Anything not listed is unverified. |

<details>
<summary><b>About the AR-5RM NRF build</b></summary>
<br>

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

</details>

## What has been tested

| Status | What |
|---|---|
| **On a real AR-5RM (v0.22), with the baseline firmware** | Flashing with the command-line tool, and transmitting on Low, Mid and High. Channels, settings and calibration stayed the same |
| **On the same radio, with v0.2.0** | SETTINGS, TEXT, CHAN MGR, SEARCH/QT SCAN, SATELLITE RX, SCRAMBLE LAB, ARCADE, TX LAB and FM opening and closing. v0.2.0 is the same firmware limited to Low power |
| **On real AR-5RMs, with earlier builds** | A TEXT ping and acknowledgment, FM and airband receive, broadcast FM and the day/night key |
| **With PTT, into a dummy load** | The airband block, in v0.2.2: the radio refuses to transmit on 136-137 and 225-260 MHz, and an SDR saw nothing there. The check in the finished firmware was also run on 480,000 frequencies from 0 to 1,200 MHz |
| **Simulated radios only** | The apps marked 🧪, the CPS's **Flash firmware** button, and its writes other than installing apps |
| **Not measured** | **Transmit power.** Check it into a dummy load before using it on the air |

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
| [AR-5RM_UI_CURRENT.BF](AR-5RM%20Firmware/AR-5RM_UI_CURRENT.BF) | The baseline with the hold **7** and hold **9** keys. Also in the CPS. Tested on v0.22. |
| [AR-5RM_UI_CLEAN.BF](AR-5RM%20Firmware/AR-5RM_UI_CLEAN.BF), [AR-5RM_UI_ROUNDED.BF](AR-5RM%20Firmware/AR-5RM_UI_ROUNDED.BF), [AR-5RM_UI_ORIGINAL.BF](AR-5RM%20Firmware/AR-5RM_UI_ORIGINAL.BF), [AR-5RM_UI_YETIFENG.BF](AR-5RM%20Firmware/AR-5RM_UI_YETIFENG.BF), [AR-5RM_UI_KESTREL.BF](AR-5RM%20Firmware/AR-5RM_UI_KESTREL.BF) | The same with another UI, also in the CPS. Checked in the emulator, not yet on a radio. |
| [AR-5RM_NRF_CLEAN.BF](AR-5RM%20Firmware/AR-5RM_NRF_CLEAN.BF) | The previous design, in use on v0.21 and v0.22. No airband block |
| [AR-5RM_NRF_ROUNDED.BF](AR-5RM%20Firmware/AR-5RM_NRF_ROUNDED.BF) | The oldest, tested on v0.21 and v0.22. No airband block |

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

> [!NOTE]
> The **Flash firmware** button hasn't been tried on a real radio yet. The command-line steps
> below have.

The apps in this repository match the baseline firmware. On the two older files they
always use the Night Ops colors.

#### If something goes wrong

| Problem | Try this |
|---|---|
| The CPS finds no radio | Turn the radio on to its normal screen, push the plug in fully, and close other programs that use the port. |
| No serial port is listed | Check that the cable's driver is installed, and use Chrome or Edge. |
| Flashing doesn't start | The screen must be black. Turn the radio off and repeat step 4, holding both side buttons before you turn it on. |
| `TX PROHIBITED` when you press PTT | In the SETTINGS app, set `TXINH` to `OFF`. Firmware up to and including v0.2.1 sets it back to `ON` at every start. From v0.2.2 it stays as you left it. If it still says so, the frequency is outside the [transmit limits](#transmit-limits), or the radio has no factory power calibration for it. |

### With the command line

<details>
<summary><b>Back up, flash and install the apps from PowerShell</b></summary>
<br>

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

</details>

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
| Hold **7** | Turn dual watch on or off (the UI files, not the baseline) |
| Hold **8** | Change the power level: Low, Mid or High |
| Hold **9** | Change the screen brightness: full, half, quarter, then an eighth. The radio remembers it (the UI files, not the baseline). |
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

## Transmit limits

| Band | Transmit |
|---|---|
| 137-174 MHz | Yes |
| 220-225 MHz | Yes |
| 400-520 MHz | Yes |
| **Airband**, civil (108-137 MHz) and military (225-400 MHz) | **Never.** Receive only |
| Anything else | No |

Every way to transmit goes through the same check: PTT, VOX, the TX tone key and the apps. No setting
turns it off. `SETTINGS` → `SYSTEM` → `FLOCK`, or **Transmit bands** in the CPS, can only limit it further.

> [!WARNING]
> **Update if you have v0.2.1 or earlier.** Those can transmit on part of the airband once `TXINH` is off:
> 136-137 MHz (civil) and 225-260 MHz (military). v0.2.2 blocks both. Until you update, setting `FLOCK` to
> anything but `UNLOCK` closes the gap.

This is the AR-5RM firmware. The [legacy UV-5RM image](#legacy-uv-5rm-installation) doesn't have the
airband check, so keep its `FLOCK` on one of the band plans, not `UNLOCK`.

## Legal

> [!IMPORTANT]
> You're responsible for what you transmit.

- **`TEXT` transmits on its own.** With the app open, the radio sends a reply automatically to any
  message it receives, so stay on a frequency you're licensed for.
- **Ham bands:** you need a license and must identify with your callsign. `TEXT` doesn't send one,
  so you'd have to identify by voice. Encrypting messages isn't allowed.
- **FRS, GMRS and MURS:** this radio isn't type-accepted for them, so treat those channels as
  receive-only. Rules also vary by country.
- **Power:** output hasn't been measured, and the radio's actual power may differ from its label.

## Building from source

<details>
<summary><b>Build the firmware, simulator and emulator</b></summary>
<br>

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

</details>

## Legacy UV-5RM installation

<details>
<summary><b>Install the older UV-5RM image kept here</b></summary>
<br>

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

</details>

## Changes from upstream

<details>
<summary><b>Merged on December 20, 2026</b></summary>
<br>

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

</details>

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
- The CPS uses satellite.js for pass prediction. See its [MIT license](UV-5RM%20Custom%20Firmware/source-changes/vendor/satellite-LICENSE.md).
- Firmware and project code are licensed under GPL-3.0. See [LICENSE](LICENSE).

Provided as is, with no warranty.
