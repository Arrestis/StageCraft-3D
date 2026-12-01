### What's new in 0.6.0

- **Add new theatre**: a four-step wizard for any venue. Start from a preset or a blank stage, type the measurements in, or paste the venue's technical specification and press *Read measurements* so the app fills in the opening, depth, wings, grid, fly lines, seats, pit and revolve for you (metres, millimetres or feet). *Look up online* opens a web search for the venue's specs in your browser. Nothing else needs the internet.
- **My venues**: theatres you add or save are kept on your computer and listed in the Venue tab. Save just the dimensions, or the whole rig (fly lines, lights, rigging and patch). Share venues as `.venue.json` files with *Import* and *Export*.
- **Add rigging** (Lights tab): FOH bars, LX bars, truss spans, side booms, floor stands, truss towers, motorised winches and masking legs and borders. Drag them into place (Shift-drag to trim), nudge with the arrow keys, turn with Q / E, and set their length, height and drop. A winch can carry a bar or truss and fly it in and out.
- **Fixture library**: profile / ellipsoidal, Fresnel, PAR, cyc flood, LED wash, moving head spot and beam, haze machine and PA speaker. Clamp them to any bar, boom, truss or stand. Each one has a DMX channel, universe and address, a Lee gel, a gobo that shows on the stage in the preview, and focus notes. Running the hazer makes beams stand out.
- **Patch tab**: every fixture's channel and DMX address in one list, with overlapping addresses flagged, automatic patching, and CSV export and import for ETC Eos, ChamSys MagicQ, QLC+ or your paperwork.
- Projects now save as `.stagecraft` files (older `.json` projects still open).

Ready-to-run versions of **Stagecraft 3D 0.6.0**: nothing to compile. Pick the file for your computer.

### Windows

| Your computer | Installer (recommended) | Portable (no install) | Program only |
| --- | --- | --- | --- |
| Windows 10 / 11, 64-bit (most PCs) | `Stagecraft3D-0.6.0-windows-x64.msi` | `…-windows-x64-portable.zip` | `…-windows-x64.exe` |
| Windows 10 / 11, 32-bit | `Stagecraft3D-0.6.0-windows-x86.msi` | `…-windows-x86-portable.zip` | `…-windows-x86.exe` |
| Windows 10 / 11 on ARM (Snapdragon, Surface Pro X, Copilot+ PCs) | `Stagecraft3D-0.6.0-windows-arm64.msi` | `…-windows-arm64-portable.zip` | `…-windows-arm64.exe` |
| Windows 7, 8 or 8.1, 64-bit | `Stagecraft3D-0.6.0-windows7-x64.msi` | `…-windows7-x64-portable.zip` | `…-windows7-x64.exe` |
| Windows 7, 8 or 8.1, 32-bit | `Stagecraft3D-0.6.0-windows7-x86.msi` | `…-windows7-x86-portable.zip` | `…-windows7-x86.exe` |

Not sure if your Windows is 64-bit? *Settings › System › About › System type* (Windows 7: *Control Panel › System*).
The Windows 7/8 versions draw with OpenGL, so the graphics card driver needs to be installed.

### Mac

| Your computer | Download |
| --- | --- |
| Any Mac, Apple Silicon (M1–M4) or Intel, macOS 11 or later | `Stagecraft3D-0.6.0-macos-universal.dmg` (open it, drag **Stagecraft 3D** to Applications) or `…-macos-universal.zip` |

The Mac files are added by GitHub a few minutes after the release appears. First launch: right-click the app › **Open**.

### Linux (PC = x86_64, ARM = aarch64 such as Raspberry Pi 4/5)

| Distribution | PC (x86_64) | ARM (aarch64) | Install with |
| --- | --- | --- | --- |
| Any distribution | `Stagecraft3D-0.6.0-linux-x86_64.AppImage` | `…-linux-aarch64.AppImage` | `chmod +x` the file, then run it |
| Any distribution | `Stagecraft3D-0.6.0-linux-x86_64.tar.gz` | `…-linux-aarch64.tar.gz` | unpack, run `./stagecraft-3d` |
| Debian, Ubuntu, Mint, Pop!_OS, Raspberry Pi OS | `stagecraft-3d_0.6.0_amd64.deb` | `stagecraft-3d_0.6.0_arm64.deb` | `sudo apt install ./stagecraft-3d_…deb` |
| Fedora, openSUSE, RHEL, Rocky, Alma | `stagecraft-3d-0.6.0-1.x86_64.rpm` | `stagecraft-3d-0.6.0-1.aarch64.rpm` | `sudo dnf install ./stagecraft-3d-…rpm` (openSUSE: `sudo zypper install`) |
| Arch, Manjaro, EndeavourOS | `stagecraft-3d-0.6.0-1-x86_64.pkg.tar.zst` | `stagecraft-3d-0.6.0-1-aarch64.pkg.tar.zst` | `sudo pacman -U stagecraft-3d-…pkg.tar.zst` |

Linux versions need glibc 2.28 or newer (Ubuntu 20.04+, Debian 10+, Fedora 29+ and current Arch).

---
Stagecraft 3D is free software under the GNU GPL v3. The files aren't code-signed: Windows may say
*More info › Run anyway* the first time.
