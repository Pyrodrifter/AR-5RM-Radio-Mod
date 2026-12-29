# UIs, themes and startup art

[Back to the README](../README.md)

All of these are in [BaoForge](https://pyrodrifter.github.io/Radio-Mod-CPS/app/), the CPS. The pictures show the newest screens: 25 of the UIs got new ones after
v0.3.1. BaoForge on the web has them. The release, the BaoForge file and the Windows app still have the older ones.

## UIs

<div align="center">
<img src="screenshots/ui/colors.png" width="860" alt="The Reticle, Glacier, Pebble, Original, Yetifeng and Kestrel home screens in five themes">
</div>

On an AR-5RM, the **Firmware** page has 30 UIs to flash. Of the six above, Reticle, Glacier and Pebble are
this project's. The others were redrawn for the AR-5RM from other projects:

- **Original**, by [jakegarrett13-afk](https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod)
- **Yetifeng**, by [bryceroyal](https://github.com/bryceroyal/Yetifeng5RM) (GPL-3.0)
- **Kestrel**, by [polystirenman](https://github.com/polystirenman/UV-5RM-Kestrel) (GPL-3.0)

They are the same firmware apart from the screens, and every theme works on all of them. In all of
them, hold **7** is dual watch and hold **9** is screen brightness. Features
that only exist in the other projects' own firmware are not included. Only Reticle has been tried on a
real AR-5RM. The others have been checked in the emulator.

### Twenty-four new ones

<div align="center">
<img src="screenshots/uis-new.png" width="860" alt="The Whisper, Beacon, Cockpit, Halo, Rescue, Starship, Dotboard and Mochi home screens">
<img src="screenshots/uis-new-2.png" width="860" alt="The Nixie, Stencil, Topo, Duplex, Terminal, Poster, Metro and Blueprint home screens">
<img src="screenshots/uis-new-3.png" width="860" alt="The Quartz, Carousel, Quest, Boarding, Outrun, Comic, Cassette and Dusk home screens">
</div>

| UI | What it shows |
|---|---|
| **Whisper** | Almost nothing on the screen: the channel in thin letters, the other side high above it, and a hairline up the edge for the signal |
| **Beacon** | For weak eyes and bright sun: the channel as large as it fits, one word for what is going on, and two big tiles for A and B. The screen turns green when you hear someone and red when you talk |
| **Cockpit** | An aircraft's radio panel: the active and the standby frequency on top, all the details below, and a graph of the last two minutes of signal |
| **Halo** | Your channel inside a ring that fills up with the signal, with small rings for the other side and the battery. Dual watch makes it two rings of the same size |
| **Rescue** | For work in the field: a row for each side, with how long since you last heard someone and the signal in one word |
| **Starship** | A console from a starship's bridge: one side above, the other below, and between them a colored bar for each of the last seconds |
| **Dotboard** | The sign on a bus, in amber dots: the channel is the line and the other side the next stop. Dual watch makes it a departure board |
| **Mochi** | A cat that sleeps while it's quiet and wakes up when it hears someone, with a kitten for the other side. Dual watch brings a second cat. Hearts for signal |
| **Nixie** | The frequency in glowing glass tubes, with a magic eye for the signal and small tubes for the other side. Dual watch lights two full rows |
| **Stencil** | A field crate: the channel and its frequency sprayed on, the other side on a warning placard, and hazard stripes for signal |
| **Topo** | A hiking map with both sides as places on it. The trail between them fills up with the signal |
| **Duplex** | Two radios in one: both sides always at the same size, each on a card with its own meter. The one in use is filled: green when you hear someone, red when you talk |
| **Terminal** | An old computer that keeps a log of who was heard and for how long. Dual watch splits its screen in two |
| **Poster** | One huge channel number in front of a circle that grows with the signal, and the other side printed up the edge. Dual watch folds the sheet in two |
| **Metro** | A train station: your channel on the sign, a line that lights up with the signal, and the other side as its last stop. Dual watch puts up two signs |
| **Blueprint** | A technical drawing of an antenna cut for your channel, with its length in millimeters. The other side is in the title block |
| **Quartz** | A digital watch with three windows: a dial for the signal, a small one for the other side and a large one for your channel. Dual watch makes it two equal ones |
| **Carousel** | A wheel of channels on the left edge: the two before and after yours are always in view. The other side is on a tab |
| **Quest** | A pocket role-playing game: the channel is the enemy, its signal its health, and your battery is yours. Dual watch brings a second enemy |
| **Boarding** | A boarding pass from where you transmit to where you receive, with the signal as the bar code and the other side on the stub. Dual watch gives you two passes |
| **Outrun** | An 80s sunset. The sun rises as the station gets stronger, and the car ahead has the other side on its plate |
| **Comic** | A page from a comic: your channel, the noise it makes, and meanwhile, the other side. Dual watch gives both a panel of the same size |
| **Cassette** | A mixtape: the tape on the reels is the battery, they turn while somebody talks, and the other side is on the spine. Dual watch makes it two tapes |
| **Dusk** | A lake under a moon that gets as full as the signal is strong, with the other side on a boat. With dual watch the sky is A's and the lake B's |

Each has a theme of its own to go with it, and works in any other. Their menus and scan screens match. A home screen
background picture isn't shown. They have only run in the emulator, not on an AR-5RM yet.

<p align="center">
<img src="screenshots/uis-menus.png" alt="The mode menu of the 24 newer UIs, in the same order as the tables above">
<br><sub>The mode menu in each of them, in the same order as above</sub>
</p>

<p align="center">
<img src="screenshots/uis-dual.png" alt="The home screen of the 24 newer UIs with dual watch on, in the same order as the table above">
<br><sub>With dual watch on, most show both sides at the same size</sub>
</p>

## Themes

Every UI has four color schemes of its own, one for each theme place on the radio. The fourth is a light one for daylight.
In BaoForge, open **Firmware**, press a color under a UI to see it, and choose **Use its four colors**. Then open
**Appearance** and choose **Write and verify**. On the radio, switch between them under **THEME** in SETTINGS, or with a key
set to **Day or night theme**. You can also mix: any of the 136 themes works with any UI, and you can make your own.

<p align="center">
<img src="screenshots/uis-colors.png" alt="All 30 UIs, each in its own four color schemes">
<br><sub>All 30 UIs in their four color schemes</sub>
</p>

<div align="center">
<img src="screenshots/radio-themes.png" width="860" alt="The same dual watch home screen in four themes">
<br><sub>Reticle's four: Night Ops, Recon, Naval and Light</sub>
</div>

## Startup pictures and animations

<div align="center">
<img src="screenshots/startup-animations.gif" width="760" alt="Startup animations: Liftoff, Campfire, Visitors and Lighthouse">
<br><br>
<img src="screenshots/startup-pictures.png" width="760" alt="Startup pictures: Sunset tower, Carrier, Radar, Night pass, Beacon, City lights, Aurora, Ground station, Terminal and Operator">

<img src="screenshots/startup-animations-3d.gif" width="760" alt="3D startup animations: Blocks, Night drive, Orbit, Power on, Strike and Aero">

<img src="screenshots/startup-animations-3d-2.gif" width="760" alt="More 3D startup animations: Turkey, Pipes, Dolphin and Warp">

<img src="screenshots/startup-animations-3d-3.gif" width="760" alt="Modern and arty startup animations: Silk, Liquid, Ripple, Letters, Mobile, Tiles, Crane, One line, Hologram, Ink and Kaleidoscope">

<img src="screenshots/startup-animations-3d-4.gif" width="760" alt="Art startup animations: Paper sea, Starry, Boogie, Op art, Cut outs, Koi, Threads, Bloom and Stairs">

<img src="screenshots/startup-animations-3d-5.gif" width="760" alt="Art startup animations: Fuji, Pop art, Zen, Jellyfish, Golden tree, Deco, Circles, Lanterns, Whale and Soft clock">

<img src="screenshots/startup-pictures-3d.png" width="760" alt="3D startup pictures: Handheld, Sky island, Vacuum tubes, Dish array, Rover, Table radio, Meadow and Aquarium">

<img src="screenshots/startup-pictures-3d-2.png" width="760" alt="More 3D startup pictures: Eco city, Arcade cabinet, Submarine and Lava lamps">
<br><sub>44 animations and 22 pictures are built into the CPS, or use your own</sub>
</div>
