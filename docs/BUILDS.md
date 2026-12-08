# Builds, previous versions and compatibility

Every version of Stagecraft 3D that has been released stays available. Nothing in the build or
release tools deletes or overwrites an earlier version.

## Where earlier versions live

| Where | What | Kept by |
|---|---|---|
| Git tags `v0.4.0` … `v0.10.0` | The exact source of each version | Tags are never moved or deleted |
| `releases/v<version>/` in the repository | The finished Windows and Linux files of that version, plus `RELEASE-NOTES.md` | `packaging/stage-release.ps1` refuses to write into a folder that already has files (use `-Force` only for a version that was never pushed) |
| GitHub Releases | Every published version with all its downloads (Windows, Linux, Mac, PDF manual) | `publish-release.yml` skips tags that already have a release; `release.yml` and `macos.yml` only add files to their own tag |
| `dist/` on the build PC | Files from local builds (not in git) | Build scripts only add files named with the current version |

## List, inspect or rebuild an earlier version

```
powershell -ExecutionPolicy Bypass -File scripts\previous-builds.ps1 list
powershell -ExecutionPolicy Bypass -File scripts\previous-builds.ps1 inspect v0.9.0
powershell -ExecutionPolicy Bypass -File scripts\previous-builds.ps1 rebuild v0.9.0
scripts/previous-builds.sh list | inspect <tag> | rebuild <tag>     # macOS / Linux
```

- **list**: every tag with its date and how many ready-made files are in `releases/`, plus the
  releases published on GitHub.
- **inspect**: the tag's commit, its files in `releases/` and its CHANGELOG section.
- **rebuild**: checks the tag out with `git worktree` into `../.builds/<tag>/` and builds it
  there with `cargo build --release`. Your working copy is not touched. Remove the folder later
  with `git worktree remove ../.builds/<tag>`.

Plain git works too: `git tag`, `git checkout v0.9.0` (then `git checkout main` to come back).

## Build targets

| Platform | Files | Built by |
|---|---|---|
| Windows 10/11 64-bit, 32-bit, ARM64 | `.msi`, portable `.zip`, `.exe` | `packaging/build-windows.ps1` (this PC) |
| Windows 7/8/8.1 64-bit, 32-bit | `.msi`, portable `.zip`, `.exe` (OpenGL only) | `packaging/build-windows.ps1` |
| Linux x86_64 and aarch64 | AppImage, `.tar.gz`, `.deb`, `.rpm`, `.pkg.tar.zst` | `packaging/build-linux-from-windows.ps1` (Zig) or `build-linux.sh` |
| macOS universal (Intel + Apple Silicon) | `.dmg`, `.zip` | `packaging/build-macos.sh` on GitHub's Mac (`macos.yml`) |

`packaging\build-all.ps1` builds Windows and Linux, then stages `releases\v<version>\`.

## macOS 10.15.7 (Catalina) and later

Audit of every place the minimum macOS version is set (since 0.10.0):

| File | Setting |
|---|---|
| `packaging/macos/Info.plist` | `LSMinimumSystemVersion` = **10.15** (was 11.0: that caused "The application requires macOS 11.0 or later" on Catalina) |
| `.cargo/config.toml` | `[env] MACOSX_DEPLOYMENT_TARGET = "10.15"` |
| `packaging/build-macos.sh` | `export MACOSX_DEPLOYMENT_TARGET=10.15`, then checks the Intel program's minimum with `otool` and stops if it is newer than 10.15 |
| `.github/workflows/macos.yml` | `MACOSX_DEPLOYMENT_TARGET: "10.15"` for the Mac build job |
| `Cargo.toml` / `build.rs` | No macOS version settings |

There is no Tauri or other bundler config: the app is a native Rust (eframe/egui, OpenGL)
program, and its `.app` is put together by `build-macos.sh`.

Rust's `x86_64-apple-darwin` target supports macOS 10.12 and up, and the app's own libraries
(eframe/winit with OpenGL, rfd, symphonia, and the app's own CoreAudio/CoreMIDI code) don't
need macOS 11. Apple Silicon Macs always start at macOS 11, so the arm64 half of the
universal app is 11.0 by nature. That is expected and doesn't affect Intel Macs on 10.15.

## Versions

One version number for every crate: `[workspace.package] version` in `Cargo.toml`.
`scripts/bump-version.ps1 patch|minor|major|1.2.3 [-Pre beta.1]` (or `.sh`) changes it everywhere
(Cargo.toml, Cargo.lock, the Windows resource file) and adds a CHANGELOG section.
`scripts/check.ps1` runs every test, a release build and the PDF manual, all offline.

## Publishing

See `RELEASING.md`. In short: bump the version, run `packaging\build-all.ps1`, commit and push
(GitHub Desktop or `git push`), and GitHub creates the release from `releases/v<version>/` and
adds the Mac build. Or tag and push (`git tag v0.10.0 && git push origin v0.10.0`) to let
`release.yml` build everything on GitHub.
