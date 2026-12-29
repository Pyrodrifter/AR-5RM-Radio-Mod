# What has been tested

[Back to the README](../README.md)

What has run on a real radio, and what hasn't.

| Status | What |
|---|---|
| **On a real AR-5RM (v0.22), with v0.3.1** | The baseline, which is Reticle: flashing with the command-line tool, a steady airband station without the pops, and transmitting. Channels, settings and apps stayed the same |
| **On the same radio, with the v0.2.2 baseline** | Flashing with the command-line tool, and transmitting on Low, Mid and High. Channels, settings and calibration stayed the same |
| **On the same radio, with v0.2.0** | SETTINGS, TEXT, CHAN MGR, SEARCH/QT SCAN, SATELLITE RX, SCRAMBLE LAB, ARCADE, TX LAB and FM opening and closing. v0.2.0 is the same firmware limited to Low power |
| **On real AR-5RMs, with earlier builds** | A TEXT ping and acknowledgment, FM and airband receive, broadcast FM and the day/night key |
| **With PTT, into a dummy load** | The airband block, in v0.2.2: the radio refuses to transmit on 136-137 and 225-260 MHz, and an SDR saw nothing there. The check in the finished firmware was also run on 480,000 frequencies from 0 to 1,200 MHz |
| **Reported by a user, December 2026** | Receive and transmit on an AR-5RM v0.17. We don't know which build or UI |
| **Simulated only, in v0.3.1** | The other 29 UIs, the faster scanning and dual watch, and the longer battery save. The figures for them come from the simulator |
| **Simulated only, new in v0.4.0** | Fixes: PTT after a visit to an airband channel, the other side's frequency overwritten when saving, busy lock with dual watch, apps sending on a receive-only channel, scanning through 560-740 MHz, the clock during long tasks, and leftovers on the Boarding screen |
| **Simulated only, new in v0.4.0** | Home screens of their own for 25 UIs, a squelch that opens faster and levels that work outside the factory tables. The released files themselves, standard one included, have only run in the simulator. There, their transmit check was run on 480,000 frequencies from 0 to 1,200 MHz, and it blocks the airband |
| **Not released** | The app PROBE, which is only in the source |
| **Flashed on real AR-5RMs (v0.21 and v0.22), in a build before v0.4.0** | Reticle with nine bug fixes, among them narrow channels that were sent wide, side keys under key lock, busy lock and VOX with battery save, and settings lost in a power cut; and a battery icon that doesn't flicker. Flashing worked; using it on the air isn't reported yet |
| **On one real UV-25, not released yet** | The [UV-25 test version](../UV-25%20Firmware) has run on it |
| **Simulated only: other radios** | The [YP07 test version](../YP07%20Firmware) |
| **Not tried on a radio at all** | SIGNAL, DIGITAL and SERIAL |
| **Simulated radios only** | The apps marked 🧪, the CPS's **Flash firmware** and **Back up factory radio** buttons, its writes other than installing apps, and going back to Baofeng's firmware |
| **Not measured** | **Transmit power.** Check it into a dummy load before using it on the air |
