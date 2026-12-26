# Packaging & platform builds

Codebreu is a native GPU application. Each platform's artifact must be built on
that platform (or cross-compiled with its SDK) — there is no single machine
that can produce them all. This directory holds the Windows installer; the
other platforms are described here so the work is not lost.

## What a full release looks like

Matching upstream, a complete release publishes:

| Artifact | Platform | Built on |
|---|---|---|
| `Codebreu-x86_64.exe` / `.msi` | Windows x64 | Windows (or Windows CI runner) |
| `Codebreu-aarch64.exe` | Windows ARM64 | Windows, cross-compiled |
| `Codebreu-x86_64.dmg` | macOS Intel | **macOS only** (Apple SDK + signing) |
| `Codebreu-aarch64.dmg` | macOS Apple Silicon | **macOS only** |
| `codebreu-linux-x86_64.tar.gz` | Linux x64 | Linux (Vulkan + wayland/x11 dev libs) |
| `codebreu-linux-aarch64.tar.gz` | Linux ARM64 | Linux, cross-compiled |
| `codebreu-remote-server-*` (6) | per platform | the remote SSH server, per OS/arch |
| `bwrap-linux-*` (2) | Linux | bubblewrap sandbox helper |

**You cannot build the macOS or Linux artifacts on Windows.** A `.dmg` needs a
Mac with the Apple SDK and code-signing; the Linux build needs a Linux system
with GPU development libraries. The correct way to produce all platforms is
**CI** — GitHub Actions provides free macOS, Linux and Windows runners, and a
release workflow builds each artifact on its own runner. (Note macOS runners
bill at ~10x the minute rate.)

Upstream's release workflows were removed from this fork during the licensing
cleanup; a Codebreu release workflow has not yet been written. Until it is,
only the Windows build below is produced locally.

## Windows installer (this directory)

`codebreu.wxs` — a WiX manifest for a **per-user** MSI. It installs to
`%LOCALAPPDATA%\Programs\Codebreu` (no administrator rights) and does not touch
a separately installed Zed. It bundles the editor plus its runtime siblings:
`conpty.dll` and `OpenConsole.exe` (terminal), and `amd_ags_x64.dll` (AMD's
GPU-services redistributable, optional — without it the About screen reports
"Unknown Driver" on AMD GPUs; GPU support itself is unaffected).

What the installer sets up:

- Start Menu and Desktop shortcuts.
- **Explorer context menus** — "Open with Codebreu" on files, folders, folder
  backgrounds and drives. Opening a project is how an editor actually gets
  used, so this is the entry point that matters most.
- **PATH**, so `codebreu .` works from a terminal.
- An Add/Remove Programs entry, with all of the above removed on uninstall.

It deliberately does **not** register file associations. Upstream's Inno Setup
installer writes hundreds of them; claiming file types away from whatever
editor the user already has should be their decision, not the installer's.

### Build it

```powershell
# 1. Build the release binary (produces codebreu.exe)
cargo build --release --package zed --package cli --bin codebreu --bin cli

# 2. Install the WiX tool once
dotnet tool install --global wix

# 3. Build the MSI into Downloads
pwsh packaging/windows/build-msi.ps1 `
    -TargetDir C:\path\to\target `
    -OutFile   $env:USERPROFILE\Downloads\Codebreu-1.3.1-x64.msi
```

Step 2 currently installs WiX v7, which refuses to build anything until its
Open Source Maintenance Fee EULA is accepted (error WIX7015) — free unless
the project clears $10k/year, but acceptance is still required either way.
`build-msi.ps1` already passes `-acceptEula wix7` to `wix build`, so step 3
above needs nothing extra; this is only relevant if you ever invoke `wix`
directly. See https://wixtoolset.org/osmf/.

The script stages the payload onto an ASCII path first, because the repository
may live under a path containing non-ASCII characters that some Windows build
tools mishandle.

### Not code-signed

The MSI is **unsigned**. On first run Windows SmartScreen shows
"unrecognized app" / "unknown publisher" — click *More info → Run anyway*. This
is the absence of a paid code-signing certificate, not a defect. Tell testers
so the warning does not alarm them.

### Install location and upgrades

Per-user, `%LOCALAPPDATA%\Programs\Codebreu`. The `UpgradeCode` in `codebreu.wxs`
is stable, so a newer MSI upgrades an older one in place. It will **not**
replace a differently-packaged install (e.g. the legacy Tauri build) — those
carry a different upgrade code and must be removed manually.
