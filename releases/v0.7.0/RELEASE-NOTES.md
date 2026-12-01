### What's new in 0.7.0

- **Show control**: press *Show* (top left) to open the cue stack. A QLab-style cue list with a big **GO** button (or the Space bar), **P** to pause and **Esc** to panic. Every cue has a pre-wait, a fade or move time, a post-wait, and can auto-continue or auto-follow into the next cue.
- **Cue types**: sound (WAV, MP3, OGG, FLAC, with volume, pan, trims, loops and fades, to a Stereo FOH or Stage Monitor output), fade (volume and pitch), stage (scene changes, fly bars, curtains, revolve, lifts and winches gliding over time), lighting looks with timed crossfades, groups, stops and network messages.
- **Cue cart**: a grid of coloured pads for spot effects such as doorbells and thunder.
- **Works with your other show software over the local network (no internet needed)**: Art-Net and sACN from a lighting desk or PC software (ETC Eos / Nomad, ChamSys MagicQ, grandMA3 onPC, QLC+, Lightkey, Daslight) drive the 3D lights live, including moving-head pan and tilt. OSC cues control QLab, Eos, MultiPlay, SCS or Companion, and incoming OSC can fire Stagecraft cues, scenes and fly moves. MIDI notes and controllers and MIDI Show Control can trigger cues too.
- **Network I/O tab**: your computer's network addresses, incoming DMX universes, a message monitor, a test ping, a test cue and test tones.
- The sample production now comes with a short cue list to try.

Ready-to-run versions of **Stagecraft 3D 0.7.0**: nothing to compile. Pick the file for your computer.

### Windows

| Your computer | Installer (recommended) | Portable (no install) | Program only |
| --- | --- | --- | --- |
| Windows 10 / 11, 64-bit (most PCs) | `Stagecraft3D-0.7.0-windows-x64.msi` | `…-windows-x64-portable.zip` | `…-windows-x64.exe` |
| Windows 10 / 11, 32-bit | `Stagecraft3D-0.7.0-windows-x86.msi` | `…-windows-x86-portable.zip` | `…-windows-x86.exe` |
| Windows 10 / 11 on ARM (Snapdragon, Surface Pro X, Copilot+ PCs) | `Stagecraft3D-0.7.0-windows-arm64.msi` | `…-windows-arm64-portable.zip` | `…-windows-arm64.exe` |
| Windows 7, 8 or 8.1, 64-bit | `Stagecraft3D-0.7.0-windows7-x64.msi` | `…-windows7-x64-portable.zip` | `…-windows7-x64.exe` |
| Windows 7, 8 or 8.1, 32-bit | `Stagecraft3D-0.7.0-windows7-x86.msi` | `…-windows7-x86-portable.zip` | `…-windows7-x86.exe` |

Not sure if your Windows is 64-bit? *Settings › System › About › System type* (Windows 7: *Control Panel › System*).
The Windows 7/8 versions draw with OpenGL, so the graphics card driver needs to be installed.

### Mac

| Your computer | Download |
| --- | --- |
| Any Mac, Apple Silicon (M1–M4) or Intel, macOS 11 or later | `Stagecraft3D-0.7.0-macos-universal.dmg` (open it, drag **Stagecraft 3D** to Applications) or `…-macos-universal.zip` |

The Mac files are added by GitHub a few minutes after the release appears. First launch: right-click the app › **Open**.

### Linux (PC = x86_64, ARM = aarch64 such as Raspberry Pi 4/5)

| Distribution | PC (x86_64) | ARM (aarch64) | Install with |
| --- | --- | --- | --- |
| Any distribution | `Stagecraft3D-0.7.0-linux-x86_64.AppImage` | `…-linux-aarch64.AppImage` | `chmod +x` the file, then run it |
| Any distribution | `Stagecraft3D-0.7.0-linux-x86_64.tar.gz` | `…-linux-aarch64.tar.gz` | unpack, run `./stagecraft-3d` |
| Debian, Ubuntu, Mint, Pop!_OS, Raspberry Pi OS | `stagecraft-3d_0.7.0_amd64.deb` | `stagecraft-3d_0.7.0_arm64.deb` | `sudo apt install ./stagecraft-3d_…deb` |
| Fedora, openSUSE, RHEL, Rocky, Alma | `stagecraft-3d-0.7.0-1.x86_64.rpm` | `stagecraft-3d-0.7.0-1.aarch64.rpm` | `sudo dnf install ./stagecraft-3d-…rpm` (openSUSE: `sudo zypper install`) |
| Arch, Manjaro, EndeavourOS | `stagecraft-3d-0.7.0-1-x86_64.pkg.tar.zst` | `stagecraft-3d-0.7.0-1-aarch64.pkg.tar.zst` | `sudo pacman -U stagecraft-3d-…pkg.tar.zst` |

Linux versions need glibc 2.28 or newer (Ubuntu 20.04+, Debian 10+, Fedora 29+ and current Arch).

---
Stagecraft 3D is free software under the GNU GPL v3. The files aren't code-signed: Windows may say
*More info › Run anyway* the first time.
