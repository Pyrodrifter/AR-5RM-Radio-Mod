# Apps and games

[Back to the README](../README.md)

Every app and game, with pictures.

## Apps

The firmware comes with no apps installed. Choose one for each of the nine slots in the CPS. **SETTINGS** always has a
slot, because it holds the radio's own menus.

🧪 means it's new. It passes the simulator and emulator, but has had little or no use on a radio so far.

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/text.png" width="190" alt="The TEXT app"><br><b>TEXT</b><br><sub>Messages of up to 50 characters between radios, with retries and delivery check</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/fm.png" width="190" alt="The FM app"><br><b>FM</b><br><sub>Broadcast FM with presets, a signal meter and an auto-scan</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/chan-mgr.png" width="190" alt="The CHAN MGR app"><br><b>CHAN MGR</b><br><sub>Edit, move and sort channels on the radio</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/search-qt-scan.png" width="190" alt="The SEARCH/QT SCAN app"><br><b>SEARCH/QT SCAN</b><br><sub>Find a nearby signal's frequency, or a channel's tone</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/spectrum.png" width="190" alt="The SPECTRUM app"><br><b>SPECTRUM</b><br><sub>Live band spectrum and waterfall</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/band-sweep.png" width="190" alt="The BAND SWEEP app"><br><b>BAND SWEEP</b><br><sub>Sweep a whole band for activity</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/fox-hunt.png" width="190" alt="The FOX HUNT app"><br><b>FOX HUNT</b><br><sub>Signal meter and rough distance for finding a transmitter</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/rpt-finder.png" width="190" alt="The RPT FINDER app"><br><b>RPT FINDER</b><br><sub>Work out a repeater's input frequency and tone</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/radio-watch.png" width="190" alt="The RADIO WATCH app"><br><b>RADIO WATCH</b><br><sub>Scan named channel lists from the CPS and listen to recent hits</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/satellite-rx.png" width="190" alt="The SATELLITE RX app"><br><b>SATELLITE RX</b><br><sub>Follow an FM satellite downlink, with Doppler correction</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/weather.png" width="190" alt="The WEATHER app"><br><b>WEATHER</b> 🧪<br><sub>Check the seven NOAA channels and play the strongest</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/signal-graph.png" width="190" alt="The SIGNAL GRAPH app"><br><b>SIGNAL GRAPH</b> 🧪<br><sub>Signal strength over time, and A/B antenna comparison</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/sstv.png" width="190" alt="The SSTV app"><br><b>SSTV</b> 🧪<br><sub>Send a picture from the CPS over the air in 37 seconds. Needs a ham license</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/toolbox.png" width="190" alt="The TOOLBOX app"><br><b>TOOLBOX</b> 🧪<br><sub>Timers, a calculator for antennas, power, SWR and horizon, and a US band guide</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/activity-log.png" width="190" alt="The ACTIVITY LOG app"><br><b>ACTIVITY LOG</b> 🧪<br><sub>When a channel was busy, for how long and how strong</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/morse.png" width="190" alt="The MORSE app"><br><b>MORSE</b> 🧪<br><sub>Silent keying practice, and a fox-hunt beacon. The beacon needs a ham license</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/signal.png" width="190" alt="The SIGNAL app"><br><b>SIGNAL</b> 🧪<br><sub>Bass, treble and hiss filters, airband gain, microphone level and power trim</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/digital.png" width="190" alt="The DIGITAL app"><br><b>DIGITAL</b> 🧪<br><sub>Send FT8, WSPR, RTTY, text on a waterfall and APRS, as sound over FM. Needs a ham license</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/serial.png" width="190" alt="The SERIAL app"><br><b>SERIAL</b> 🧪<br><sub>Control the radio from a computer, or connect a GPS. Needs a ham license to send by APRS</sub></td>
</tr>
</table>

### SIGNAL, DIGITAL and SERIAL

New, and **not yet tried on a radio**. They passed on simulated radios, with WSJT-X decoding DIGITAL's FT8 and WSPR and
Hamlib talking to PC CONTROL. SIGNAL and SERIAL need firmware v0.3.1 or newer.

- **SIGNAL:** you hear a change at once, and **Menu** saves it for the whole radio. PTT transmits at Low power, so someone
  else can judge your sound. Power trim above 0 goes past the factory calibration: check it into a dummy load first.
- **DIGITAL:** type your call sign, grid and message first. It sends at Low power, on the US 2 m, 1.25 m and 70 cm ham
  bands only, and only after you press **Menu** twice. FT8 and WSPR here are sound over FM, not the usual SSB. Set the
  radio's clock with **0** at an even minute. FT8 TEXT has no room for a call sign, so identify another way.
- **SERIAL, PC CONTROL:** the radio answers as a Kenwood TS-480 at 115200 baud. To test it: `rigctl -m 2028 -r COM7 -s
  115200 f`, with your own port. The computer can only transmit after you press **Menu** on the radio.
- **SERIAL, GPS:** shows position, speed, height and grid from an NMEA receiver, keeps the position for the other apps, and
  can send it by APRS. Everyone can see an APRS position on public maps.

A GPS or microcontroller without power can hold the radio's transmit line down, because it shares a pin with the cable's
data. Power it before you plug it in, and take it out before you switch it off.

### App folders: 69 apps in seven slots

<img src="screenshots/apps/field-kit.png" width="190" align="right" alt="The FIELD KIT list, with ten apps">
<img src="screenshots/apps/rx-tools.png" width="190" align="right" alt="The RX TOOLS list, with nine apps">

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
<td align="center" valign="top" width="25%"><img src="screenshots/apps/scanner.png" width="190" alt="The SCANNER app"><br><b>SCANNER</b> 🧪<br><sub>RX TOOLS. Marine, railroad, aircraft, FRS/GMRS, MURS and business channels, ready to scan</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/noise-check.png" width="190" alt="The NOISE CHECK app"><br><b>NOISE CHECK</b> 🧪<br><sub>RX TOOLS. Background noise on six bands, and what changes when you switch something off</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/grid.png" width="190" alt="The GRID app"><br><b>GRID</b> 🧪<br><sub>Distance and direction between two grid squares</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/sun-and-moon.png" width="190" alt="The SUN AND MOON app"><br><b>SUN AND MOON</b> 🧪<br><sub>Sunrise, sunset and the moon for any day</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/light.png" width="190" alt="The LIGHT app"><br><b>LIGHT</b> 🧪<br><sub>The screen as a lamp in white, red, amber or green, plus blink and SOS</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/radio-talk.png" width="190" alt="The RADIO TALK app"><br><b>RADIO TALK</b> 🧪<br><sub>The alphabet, Q codes, signal reports and radio words</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/ham-quiz.png" width="190" alt="The HAM QUIZ app"><br><b>HAM QUIZ</b> 🧪<br><sub>47 practice questions with a score</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/resistor.png" width="190" alt="The RESISTOR app"><br><b>RESISTOR</b> 🧪<br><sub>Color bands to ohms, for four and five bands</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/counter.png" width="190" alt="The COUNTER app"><br><b>COUNTER</b> 🧪<br><sub>Four counters on four keys</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/dice.png" width="190" alt="The DICE app"><br><b>DICE</b> 🧪<br><sub>Up to six dice, from D4 to D100</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/units.png" width="190" alt="The UNITS app"><br><b>UNITS</b> 🧪<br><sub>Miles, feet, inches, degrees, pounds, gallons, PSI and acres to metric, and back</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/coax.png" width="190" alt="The COAX app"><br><b>COAX</b> 🧪<br><sub>What seven common cables lose at 50, 146 and 440 MHz, and how many watts reach the antenna</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/echo.png" width="190" alt="The ECHO app"><br><b>ECHO</b> 🧪<br><sub>Repeat a pattern of lights that gets longer</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/reaction.png" width="190" alt="The REACTION app"><br><b>REACTION</b> 🧪<br><sub>Your reaction time over five tries</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/tic-tac-toe.png" width="190" alt="The TIC TAC TOE app"><br><b>TIC TAC TOE</b> 🧪<br><sub>Against the radio. On HARD it never loses</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/maze.png" width="190" alt="The MAZE app"><br><b>MAZE</b> 🧪<br><sub>A new maze every time, bigger each level</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/life.png" width="190" alt="The LIFE app"><br><b>LIFE</b> 🧪<br><sub>Conway's game of life, with six famous patterns</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/secret-word.png" width="190" alt="The SECRET WORD app"><br><b>SECRET WORD</b> 🧪<br><sub>Guess a radio word before the mast falls</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/lander.png" width="190" alt="The LANDER app"><br><b>LANDER</b> 🧪<br><sub>Land gently on a pad that gets narrower</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/blackjack.png" width="190" alt="The BLACKJACK app"><br><b>BLACKJACK</b> 🧪<br><sub>For play chips, against a dealer</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/show.png" width="190" alt="The SHOW app"><br><b>SHOW</b> 🧪<br><sub>Stars, falling letters, a bouncing sign, plasma and fireworks</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/chess.png" width="190" alt="The CHESS app"><br><b>CHESS</b> 🧪<br><sub>All the rules, three levels, against the radio</sub></td>
</tr>
</table>

**RADIO LAB**

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/touch-tones.png" width="190" alt="The TOUCH TONES app"><br><b>TOUCH TONES</b> 🧪<br><sub>Shows the keys someone presses on another radio while it sends</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/sound-scope.png" width="190" alt="The SOUND SCOPE app"><br><b>SOUND SCOPE</b> 🧪<br><sub>How loud the sound on your channel is, as a moving picture</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/signal-shape.png" width="190" alt="The SIGNAL SHAPE app"><br><b>SIGNAL SHAPE</b> 🧪<br><sub>Where a signal sits around your channel, and how wide it is</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/clear-channel.png" width="190" alt="The CLEAR CHANNEL app"><br><b>CLEAR CHANNEL</b> 🧪<br><sub>Listens to every FRS/GMRS or MURS channel and names the quietest</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/key-fob.png" width="190" alt="The KEY FOB app"><br><b>KEY FOB</b> 🧪<br><sub>Does a remote send, and near which frequency? Measures strength only</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/tone-codes.png" width="190" alt="The TONE CODES app"><br><b>TONE CODES</b> 🧪<br><sub>Privacy codes 1 to 121 as real CTCSS and DCS tones</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/call-signs.png" width="190" alt="The CALL SIGNS app"><br><b>CALL SIGNS</b> 🧪<br><sub>The country of a call sign, and the states of a US one</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/horizon.png" width="190" alt="The HORIZON app"><br><b>HORIZON</b> 🧪<br><sub>How far two antennas can see each other</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/qr-code.png" width="190" alt="The QR CODE app"><br><b>QR CODE</b> 🧪<br><sub>Type a call sign, address or text for a phone to scan</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/calculator.png" width="190" alt="The CALCULATOR app"><br><b>CALCULATOR</b> 🧪<br><sub>Exact to four decimals</sub></td>
</tr>
</table>

**GAME ROOM**

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/pong.png" width="190" alt="The PONG app"><br><b>PONG</b> 🧪<br><sub>Against the radio, first to seven</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/cactus-run.png" width="190" alt="The CACTUS RUN app"><br><b>CACTUS RUN</b> 🧪<br><sub>Jump, and hold for a higher jump</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/flap.png" width="190" alt="The FLAP app"><br><b>FLAP</b> 🧪<br><sub>One key, and gaps that get smaller</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/rocks.png" width="190" alt="The ROCKS app"><br><b>ROCKS</b> 🧪<br><sub>Turn, push and shoot. Big rocks break into smaller ones</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/battleship.png" width="190" alt="The BATTLESHIP app"><br><b>BATTLESHIP</b> 🧪<br><sub>Find the radio's five ships before it finds yours</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/fifteen.png" width="190" alt="The FIFTEEN app"><br><b>FIFTEEN</b> 🧪<br><sub>Slide the numbers into order</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/box-push.png" width="190" alt="The BOX PUSH app"><br><b>BOX PUSH</b> 🧪<br><sub>Ten levels, each checked to be possible</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/light-trails.png" width="190" alt="The LIGHT TRAILS app"><br><b>LIGHT TRAILS</b> 🧪<br><sub>Don't hit a trail. Five rounds win</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/dungeon.png" width="190" alt="The DUNGEON app"><br><b>DUNGEON</b> 🧪<br><sub>A maze from the inside, in 3D, with a map</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/caverns.png" width="190" alt="The CAVERNS app"><br><b>CAVERNS</b> 🧪<br><sub>Eight floors down to the crown. Every step is a turn</sub></td>
</tr>
</table>

**TRAIL KIT**

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/check-in.png" width="190" alt="The CHECK IN app"><br><b>CHECK IN</b> 🧪<br><sub>Nine teams, and whose radio check is late</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/pace-count.png" width="190" alt="The PACE COUNT app"><br><b>PACE COUNT</b> 🧪<br><sub>Ranger beads: one key every 100 meters</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/cross-fix.png" width="190" alt="The CROSS FIX app"><br><b>CROSS FIX</b> 🧪<br><sub>Two bearings from two places give the distance to a signal</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/storm.png" width="190" alt="The STORM app"><br><b>STORM</b> 🧪<br><sub>From flash to thunder: how far, coming closer or not, and when it's safe again</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/search-plan.png" width="190" alt="The SEARCH PLAN app"><br><b>SEARCH PLAN</b> 🧪<br><sub>The chance to find something, from searchers, hours and spacing</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/feels-like.png" width="190" alt="The FEELS LIKE app"><br><b>FEELS LIKE</b> 🧪<br><sub>Wind chill and heat index, with the warnings that belong to them</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/air-signals.png" width="190" alt="The AIR SIGNALS app"><br><b>AIR SIGNALS</b> 🧪<br><sub>The ground signs that aircraft crews know, and what they mean</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/sea-flags.png" width="190" alt="The SEA FLAGS app"><br><b>SEA FLAGS</b> 🧪<br><sub>The 26 signal flags and what each one says</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/cpr-pace.png" width="190" alt="The CPR PACE app"><br><b>CPR PACE</b> 🧪<br><sub>110 pushes a minute, breaths after 30, change places after two minutes</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/big-sign.png" width="190" alt="The BIG SIGN app"><br><b>BIG SIGN</b> 🧪<br><sub>Your words across the whole screen, to read from far away</sub></td>
</tr>
</table>

**GAME VAULT**

<table>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/muncher.png" width="190" alt="The MUNCHER app"><br><b>MUNCHER</b> 🧪<br><sub>Eat every dot. Four ghosts hunt you</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/sky-shield.png" width="190" alt="The SKY SHIELD app"><br><b>SKY SHIELD</b> 🧪<br><sub>Shoot ahead of the rockets and save six towns</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/mini-golf.png" width="190" alt="The MINI GOLF app"><br><b>MINI GOLF</b> 🧪<br><sub>Nine holes with walls, sand and water. Each can be done under par</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/cannons.png" width="190" alt="The CANNONS app"><br><b>CANNONS</b> 🧪<br><sub>Angle, force and wind, against the radio</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/night-drive.png" width="190" alt="The NIGHT DRIVE app"><br><b>NIGHT DRIVE</b> 🧪<br><sub>A dark road, other cars and the clock</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/five-dice.png" width="190" alt="The FIVE DICE app"><br><b>FIVE DICE</b> 🧪<br><sub>Three rolls a turn and thirteen lines to fill</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/gems.png" width="190" alt="The GEMS app"><br><b>GEMS</b> 🧪<br><sub>Swap two to get three alike. Forty swaps</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/video-poker.png" width="190" alt="The VIDEO POKER app"><br><b>VIDEO POKER</b> 🧪<br><sub>Jacks or better, for points only</sub></td>
</tr>
<tr>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/switches.png" width="190" alt="The SWITCHES app"><br><b>SWITCHES</b> 🧪<br><sub>Put out all the lights. Every level can be solved</sub></td>
<td align="center" valign="top" width="25%"><img src="screenshots/apps/stacker.png" width="190" alt="The STACKER app"><br><b>STACKER</b> 🧪<br><sub>Drop each floor on the one below</sub></td>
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

**Also in [`apps/`](../UV-5RM%20Custom%20Firmware/apps):** APRS RX (experimental, see below), and the bench tools SCRAMBLE LAB and TX LAB.

### APRS RX bench test

[APRS RX](../UV-5RM%20Custom%20Firmware/apps/aprs%20rx.app) is a receive-only add-on
for the `5RHNRF` firmware and the FD6818 RF chip (ID `4819`). It tunes to
144.390 MHz in wide FM, the Region 2 APRS frequency. The app displays the
sender, destination and raw packet information. Use **Up/Down** to read
longer packets and **Exit** to return to the previous channel. [IARU Region 2 band plan](https://www.iaru-r2.org/wp-content/uploads/2020/02/IARU-Region-2-Band-plan.pdf)

Use a standard 1200/2200 Hz Bell 202 packet from a known sender to check RF
reception. **Sync** counts modem sync events. **Packets** advances only for
AX.25 APRS frames that pass the checksum. Compare the displayed call and
payload to the transmitted packet. The modem settings are based on the
[TA1JS BK4819 receiver](https://github.com/bcanata/uv-k5-firmware-ta1js/blob/main/app/aprs_minimal.c).

> [!NOTE]
> The apps and game packs marked 🧪 are new in v0.2.2, and most have only been tested on a PC.
> SCANNER, NOISE CHECK and the folders FIELD KIT, FUN BOX, RADIO LAB, GAME ROOM, TRAIL KIT and GAME VAULT are newer
> than that release. They're in the CPS page here, and have only run on a PC.

## Games

**GAMES** 🧪 holds all 15 in one app and takes two slots. The five packs hold three games each and take one slot each.
All of them save your high scores.

<div align="center">
<img src="screenshots/games.png" width="900" alt="The 15 games: Snake II, Space Impact, Rapid Roll, Blocks, Minesweeper, 2048, Breakout, Invaders, Road Hopper, Four in a Row, Reversi, Checkers, Solitaire, Sudoku and Code Breaker">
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

### Swapping packs from the command line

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
