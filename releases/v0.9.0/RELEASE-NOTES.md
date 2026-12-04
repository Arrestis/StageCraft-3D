### What's new in 0.9.0

- **Add sound cues on the fly**: press *Add Sound Cue* (or Ctrl+Shift+A), or just drop sound files on the window. New cues go straight after the selected cue – even while the show is running – and a small window lets you set them up at once. In Show Mode, tick *Live Add Sound (rehearsal)* to allow it; nothing that already exists can be changed.
- **Sound stays on your computer**: WAV, MP3, OGG, FLAC and AIFF play straight from disk through the computer's own sound output. Playing cues show the time gone and the time left.
- **Pop out the Show Player**: *Detach Show Player* puts the whole operator screen in its own window for another monitor, with its own stage view; dock it back any time. The show never stops while it moves, and closing the main window mid-show asks first. Start Stagecraft with `--show-player` to open straight into it.
- **Venue connections**: the Venue tab's new *Show Control & Connections* section picks how the venue's show connects – Local (no network at all), External / Network (OSC), DMX or Custom – with MIDI / MSC, status lights and a *Test Connection* button.
- **DMX out**: lighting cues can now drive real lights over Art-Net, sACN or a USB DMX interface, using the Patch tab's addresses.
- **Custom endpoints**: send raw messages to relay boards, Arduino bridges or projectors over UDP, TCP or a serial port with the new Custom cue.
- **The manual is inside the app** (press F1), rewritten and expanded, and also comes as a PDF with this release.

Ready-to-run versions of **Stagecraft 3D 0.9.0**: nothing to compile. Pick the file for your computer.

### Windows

| Your computer | Installer (recommended) | Portable (no install) | Program only |
| --- | --- | --- | --- |
| Windows 10 / 11, 64-bit (most PCs) | `Stagecraft3D-0.9.0-windows-x64.msi` | `…-windows-x64-portable.zip` | `…-windows-x64.exe` |
| Windows 10 / 11, 32-bit | `Stagecraft3D-0.9.0-windows-x86.msi` | `…-windows-x86-portable.zip` | `…-windows-x86.exe` |
| Windows 10 / 11 on ARM (Snapdragon, Surface Pro X, Copilot+ PCs) | `Stagecraft3D-0.9.0-windows-arm64.msi` | `…-windows-arm64-portable.zip` | `…-windows-arm64.exe` |
| Windows 7, 8 or 8.1, 64-bit | `Stagecraft3D-0.9.0-windows7-x64.msi` | `…-windows7-x64-portable.zip` | `…-windows7-x64.exe` |
| Windows 7, 8 or 8.1, 32-bit | `Stagecraft3D-0.9.0-windows7-x86.msi` | `…-windows7-x86-portable.zip` | `…-windows7-x86.exe` |

Not sure if your Windows is 64-bit? *Settings › System › About › System type* (Windows 7: *Control Panel › System*).
The Windows 7/8 versions draw with OpenGL, so the graphics card driver needs to be installed.

### Mac

| Your computer | Download |
| --- | --- |
| Any Mac, Apple Silicon (M1–M4) or Intel, macOS 11 or later | `Stagecraft3D-0.9.0-macos-universal.dmg` (open it, drag **Stagecraft 3D** to Applications) or `…-macos-universal.zip` |

The Mac files are added by GitHub a few minutes after the release appears. First launch: right-click the app › **Open**.

### Linux (PC = x86_64, ARM = aarch64 such as Raspberry Pi 4/5)

| Distribution | PC (x86_64) | ARM (aarch64) | Install with |
| --- | --- | --- | --- |
| Any distribution | `Stagecraft3D-0.9.0-linux-x86_64.AppImage` | `…-linux-aarch64.AppImage` | `chmod +x` the file, then run it |
| Any distribution | `Stagecraft3D-0.9.0-linux-x86_64.tar.gz` | `…-linux-aarch64.tar.gz` | unpack, run `./stagecraft-3d` |
| Debian, Ubuntu, Mint, Pop!_OS, Raspberry Pi OS | `stagecraft-3d_0.9.0_amd64.deb` | `stagecraft-3d_0.9.0_arm64.deb` | `sudo apt install ./stagecraft-3d_…deb` |
| Fedora, openSUSE, RHEL, Rocky, Alma | `stagecraft-3d-0.9.0-1.x86_64.rpm` | `stagecraft-3d-0.9.0-1.aarch64.rpm` | `sudo dnf install ./stagecraft-3d-…rpm` (openSUSE: `sudo zypper install`) |
| Arch, Manjaro, EndeavourOS | `stagecraft-3d-0.9.0-1-x86_64.pkg.tar.zst` | `stagecraft-3d-0.9.0-1-aarch64.pkg.tar.zst` | `sudo pacman -U stagecraft-3d-…pkg.tar.zst` |

Linux versions need glibc 2.28 or newer (Ubuntu 20.04+, Debian 10+, Fedora 29+ and current Arch).

---
Stagecraft 3D is free software under the GNU GPL v3. The files aren't code-signed: Windows may say
*More info › Run anyway* the first time.
