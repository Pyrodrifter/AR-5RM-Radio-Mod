# AR-5RM NRF — Native Fedora Linux Installation

## Overview

This document supplements the original Windows installation
instructions with a successful native Fedora Linux installation.

The existing Python tools were used without modification.
Windows, Wine, and Python virtual environments were not required.

Test date: December 6, 2026
Contributor: boilerman09
Repository branch: ar-5rm-nrf
Tested commit: f944812
Release tags: v0.1.0 and v0.1.1

## 1. Tested environment

- Acer Chromebook 315 CB315-4H
- Intel Celeron N4500, x86_64
- 4 GB RAM
- Fedora 44 KDE
- Python 3.14.10
- PySerial 3.5 (Fedora RPM)
- Git 2.56.1
- CH340 USB programming cable
- USB vendor/product ID: 1a86:7523
- Serial device: /dev/ttyUSB0
- Baofeng AR-5RM handheld radio

Two AR-5RM radios were available. One was modified while
the second retained its factory firmware for comparison.

The exact hardware revision of the tested radio has not
been independently confirmed.

Post-installation identifiers observed in SETTINGS > SYSTEM:

- VER: UV-5RH
- CHIPID: 0x4819

These identifiers do not independently establish the hardware revision.

## 2. Warnings

Custom firmware installation carries a risk of rendering
the radio inoperable.

The factory memory and calibration backups described here
are not complete factory firmware backups and do not
guarantee restoration to factory firmware.

Confirm hardware compatibility before proceeding.

Do not disconnect the programming cable or interrupt
power during firmware or application writes.

## 3. Fedora prerequisites

Install the required native Fedora packages:

```bash
sudo dnf install git python3 python3-pyserial usbutils
```

Check the installed versions:

```bash
git --version
python3 --version
python3 -c "import serial; print(serial.__version__)"
```

Identify the programming cable:

```bash
lsusb
ls -l /dev/ttyUSB*
groups
```

The tested user account was a member of the dialout group.

If the serial device belongs to dialout and the user
does not have access, add the user to that group:

```bash
sudo usermod -aG dialout "$USER"
```

Log out and back in before continuing.

Do not disable SELinux or the system firewall.

## 4. Obtain the firmware repository

```bash
mkdir -p ~/HamRadio/AR-5RM/Custom-Firmware

cd ~/HamRadio/AR-5RM/Custom-Firmware

git clone --branch ar-5rm-nrf \
  https://github.com/Pyrodrifter/AR-5RM-Radio-Mod.git

cd AR-5RM-Radio-Mod

git checkout f944812
```

This checks out the specific revision used for this test.

## 5. Back up factory memory and calibration

Keep the radio powered on normally.

From the repository root:

```bash
BACKUP="$HOME/HamRadio/AR-5RM/Factory-Backups/Radio-01"

mkdir -p "$BACKUP"

cd "UV-5RM Custom Firmware"

python3 source-changes/radio_read.py \
  /dev/ttyUSB0 "$BACKUP/factory_memory.img"

python3 source-changes/radio_read.py \
  /dev/ttyUSB0 "$BACKUP/calibration.img" --calibration
```

Observed backup sizes:

- Factory memory: 33,664 bytes
- Calibration: 448 bytes

Record and verify backup checksums:

```bash
cd "$BACKUP"

sha256sum factory_memory.img calibration.img > SHA256SUMS

sha256sum -c SHA256SUMS
```

Store these backups outside the public Git repository.

## 6. Verify the firmware image

Return to the repository root:

```bash
cd ~/HamRadio/AR-5RM/Custom-Firmware/AR-5RM-Radio-Mod

sha256sum "AR-5RM Firmware/AR-5RM_NRF_ROUNDED.BF"
```

Expected SHA-256 for the tested image:

```text
cb85e213682bb96dfa8718642719b8c5714ef204b18c029ff353bd0c1328bf94
```

Do not proceed if the checksum differs.

## 7. Verify bootloader communication

Turn the radio off.

Hold both side buttons while powering on the radio.

From the repository root:

```bash
python3 "UV-5RM Custom Firmware/source-changes/bootloader_probe.py" \
  /dev/ttyUSB0
```

The tested radio returned a valid bootloader
acknowledgment.

Do not proceed unless the bootloader responds correctly.

## 8. Flash the application firmware

From the repository root:

```bash
python3 "UV-5RM Custom Firmware/source-changes/flash_bf.py" \
  "AR-5RM Firmware/AR-5RM_NRF_ROUNDED.BF" \
  /dev/ttyUSB0 \
  cb85e213682bb96dfa8718642719b8c5714ef204b18c029ff353bd0c1328bf94
```

Observed results:

- Application image: 61,280 bytes
- Transfer: 60 of 60 packets
- Transfer time: approximately 7.5 seconds
- Restart acknowledged
- Radio restarted successfully
- Display and physical controls operational
- Analog voice reception confirmed

## 9. Install the base applications

Wait until the radio has restarted normally.

```bash
cd "$HOME/HamRadio/AR-5RM/Custom-Firmware/AR-5RM-Radio-Mod/UV-5RM Custom Firmware"

python3 source-changes/install_new_apps.py \
  --preserve-stock /dev/ttyUSB0 - 64 \
  "../AR-5RM Firmware/SETTINGS_AR5RM_DAYNIGHT.app" \
  apps/text.app \
  apps/chanmgr.app \
  apps/searchqt.app \
  apps/spectrum.app \
  apps/bandsweep.app \
  apps/foxhunt.app \
  apps/rptfinder.app \
  apps/fm.app
```

All nine application slots were initially empty.

| Slot | Application | Bytes | Result |
| --- | --- | ---: | --- |
| 0 | SETTINGS | 20580 | Verified |
| 1 | TEXT | 7786 | Verified |
| 2 | CHAN MGR | 7808 | Verified |
| 3 | SEARCH/QT SCAN | 3484 | Verified |
| 4 | SPECTRUM | 6200 | Verified |
| 5 | BAND SWEEP | 6716 | Verified |
| 6 | FOX HUNT | 5024 | Verified |
| 7 | RPT FINDER | 5260 | Verified |
| 8 | FM | 3800 | Verified |

All nine applications were written and verified by
the installer. The radio restarted successfully.

## 10. Initial functional testing

The channel manager displayed 307 existing channels.

Analog voice reception from the unmodified AR-5RM
was successful.

Transmit was initially inhibited, as intended.

After setting SETTINGS > RADIO > TXINH to OFF,
analog voice transmission was successful.

The FCC HAM frequency lock was retained.

Transmit only on frequencies and modes authorized
by the operator's license.

## 11. Outstanding observations

The DAY/NIGHT key assignment described in the
original README was not observed in the available
key assignment options during initial testing.

The matching SETTINGS application was installed
and verified. Further investigation is required.

Application installation verification does not
constitute comprehensive functional testing.

The following remain unverified:

- Native Linux CPS operation
- TEXT messaging interoperability and range
- Radio Watch and Satellite RX
- Complete RF performance
- Factory firmware restoration
- Native Linux firmware compilation
- Native Linux application compilation

## 12. Proposed additional development

- Assign installed applications to programmable keys,
  particularly TEXT, SPECTRUM and BAND SWEEP.
- Investigate the DAY/NIGHT assignment discrepancy.
- Evaluate native Linux CPS compatibility.
- Evaluate the TEXT messaging protocol and range.
- Test the simulator and screen emulator under Linux.
- Document native Linux firmware and application builds.

## Conclusion

The AR-5RM NRF firmware and all nine base applications
were successfully installed using native Fedora Linux
and the existing repository Python tools.

Initial analog voice transmit and receive testing
was successful.

This represents one successful installation on one
physical radio, not a general hardware compatibility
certification.

## Acknowledgments

Thanks to Pyrodrifter and the upstream firmware
and application developers for making this project
available to the amateur radio community.
