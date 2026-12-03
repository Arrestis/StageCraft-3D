### What's new in 0.8.0

- **A new show-control engine**, modelled on QLab's way of working and kept separate from the set design: several cue lists (each with its own standby arrow), cue carts, and group cues that play as a timeline, a playlist (with crossfade, loop or shuffle), start the first cue (and step into the group) or pick one at random. Cues have pre-wait, duration, post-wait, auto-continue / auto-follow, armed or disarmed, and a "second trigger" choice. A broken or disarmed cue never stops the show: it keeps its timing.
- **The operator screen** (press *Show*): a big GO, the standby cue and its notes, search and load-to-time at the top; the cue list or cart in the middle with coloured status lights; the Cue Inspector and the Active Cues progress bars on the right; Reset, Pause All, Resume All, PANIC, sound and lighting masters, Override Controls and warnings on the left.
- **Preview and Audition**: try a cue on its own, or hear its sound on the monitor output, without disturbing the show.
- **Show Mode** locks editing during the performance; GO, stop, panic and outside control still work.
- **Live Stage window** for a projector or second screen, with fullscreen and borderless modes.
- **Works with QLab-style controllers**: OSC on port 53000 (UDP and TCP), replies on 53001, simple text commands on 53535, passcodes for View / Edit / Control, and live updates for controllers that ask for them.
- **Light theme** (sun / moon button) for bright rooms.
- **A plain-language PDF manual** is included with this release.

Ready-to-run versions of **Stagecraft 3D 0.8.0**: nothing to compile. Pick the file for your computer.

### Windows

| Your computer | Installer (recommended) | Portable (no install) | Program only |
| --- | --- | --- | --- |
| Windows 10 / 11, 64-bit (most PCs) | `Stagecraft3D-0.8.0-windows-x64.msi` | `…-windows-x64-portable.zip` | `…-windows-x64.exe` |
| Windows 10 / 11, 32-bit | `Stagecraft3D-0.8.0-windows-x86.msi` | `…-windows-x86-portable.zip` | `…-windows-x86.exe` |
| Windows 10 / 11 on ARM (Snapdragon, Surface Pro X, Copilot+ PCs) | `Stagecraft3D-0.8.0-windows-arm64.msi` | `…-windows-arm64-portable.zip` | `…-windows-arm64.exe` |
| Windows 7, 8 or 8.1, 64-bit | `Stagecraft3D-0.8.0-windows7-x64.msi` | `…-windows7-x64-portable.zip` | `…-windows7-x64.exe` |
| Windows 7, 8 or 8.1, 32-bit | `Stagecraft3D-0.8.0-windows7-x86.msi` | `…-windows7-x86-portable.zip` | `…-windows7-x86.exe` |

Not sure if your Windows is 64-bit? *Settings › System › About › System type* (Windows 7: *Control Panel › System*).
The Windows 7/8 versions draw with OpenGL, so the graphics card driver needs to be installed.

### Mac

| Your computer | Download |
| --- | --- |
| Any Mac, Apple Silicon (M1–M4) or Intel, macOS 11 or later | `Stagecraft3D-0.8.0-macos-universal.dmg` (open it, drag **Stagecraft 3D** to Applications) or `…-macos-universal.zip` |

The Mac files are added by GitHub a few minutes after the release appears. First launch: right-click the app › **Open**.

### Linux (PC = x86_64, ARM = aarch64 such as Raspberry Pi 4/5)

| Distribution | PC (x86_64) | ARM (aarch64) | Install with |
| --- | --- | --- | --- |
| Any distribution | `Stagecraft3D-0.8.0-linux-x86_64.AppImage` | `…-linux-aarch64.AppImage` | `chmod +x` the file, then run it |
| Any distribution | `Stagecraft3D-0.8.0-linux-x86_64.tar.gz` | `…-linux-aarch64.tar.gz` | unpack, run `./stagecraft-3d` |
| Debian, Ubuntu, Mint, Pop!_OS, Raspberry Pi OS | `stagecraft-3d_0.8.0_amd64.deb` | `stagecraft-3d_0.8.0_arm64.deb` | `sudo apt install ./stagecraft-3d_…deb` |
| Fedora, openSUSE, RHEL, Rocky, Alma | `stagecraft-3d-0.8.0-1.x86_64.rpm` | `stagecraft-3d-0.8.0-1.aarch64.rpm` | `sudo dnf install ./stagecraft-3d-…rpm` (openSUSE: `sudo zypper install`) |
| Arch, Manjaro, EndeavourOS | `stagecraft-3d-0.8.0-1-x86_64.pkg.tar.zst` | `stagecraft-3d-0.8.0-1-aarch64.pkg.tar.zst` | `sudo pacman -U stagecraft-3d-…pkg.tar.zst` |

Linux versions need glibc 2.28 or newer (Ubuntu 20.04+, Debian 10+, Fedora 29+ and current Arch).

---
Stagecraft 3D is free software under the GNU GPL v3. The files aren't code-signed: Windows may say
*More info › Run anyway* the first time.
