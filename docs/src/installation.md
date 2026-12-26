---
title: Install Codebreu - macOS, Linux, Windows
description: Download and install Codebreu on Linux or Windows. Covers native packages, AppImage, portable builds, and building from source.
---

# Installing Codebreu

## Download Codebreu

All commands below pull the **latest release** from [GitHub Releases](https://github.com/otzpt/Codebreu/releases). Codebreu does not update itself; see [Update](./update.md).

### Linux

**Any distro**: the install script detects your package manager and installs
the matching package, or the portable tarball under `~/.local` (no root needed)
when there is none:

```sh
curl -fsSL https://raw.githubusercontent.com/otzpt/Codebreu/main/install.sh | sh
```

You can read [`install.sh`](https://github.com/otzpt/Codebreu/blob/main/install.sh)
first. The rest of this section does the same by hand.

**Arch, Manjaro, EndeavourOS, CachyOS** — native package:

```sh
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.pkg.tar.zst
sudo pacman -U Codebreu-x86_64.pkg.tar.zst
```

**Debian, Ubuntu, Mint, Pop!\_OS** — `.deb`:

```sh
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-amd64.deb
sudo apt install ./Codebreu-amd64.deb
```

**Fedora, RHEL, openSUSE** — `.rpm`:

```sh
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.rpm
sudo dnf install ./Codebreu-x86_64.rpm
```

**Any distro** — AppImage, no install needed:

```sh
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.AppImage
chmod +x Codebreu-x86_64.AppImage
./Codebreu-x86_64.AppImage
```

**Portable tarball** — unpack and run:

```sh
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-linux-x86_64.tar.gz
tar -xzf Codebreu-linux-x86_64.tar.gz
./Codebreu-linux-x86_64/codebreu
```

**Void Linux (glibc)**: native `.xbps` package. xbps installs from
repositories, so index the download directory first; there is no `pacman -U`
equivalent. Do not rename the file:

```sh
# The asset name carries the version, so "latest/download" cannot be used here.
ver=1.3.1
curl -LO "https://github.com/otzpt/Codebreu/releases/download/v$ver/codebreu-${ver}_1.x86_64.xbps"
xbps-rindex -a codebreu-*.x86_64.xbps
sudo xbps-install -R "$PWD" codebreu
```

Install a Vulkan driver too. The package cannot depend on one, because Void has
no `vulkan-driver` virtual package and `mesa` ships no ICD: pick
`mesa-vulkan-radeon`, `mesa-vulkan-intel`, `mesa-vulkan-nouveau`, or `nvidia`.

Requirements are glibc ≥ 2.35 (check with `ldd --version`) and a Vulkan-capable
GPU driver (`vulkaninfo --summary`). The **musl** Void variant has no system
glibc and cannot run this at all. See
[the Void Linux guide](./development/voidlinux.md) for building the
package yourself from `packaging/void/template`, and
[the roadmap](https://github.com/otzpt/Codebreu/blob/main/ROADMAP.md) for what is still outstanding.

**Building the Arch package yourself**, from a checkout:

```sh
git clone https://github.com/otzpt/Codebreu.git
cd Codebreu/packaging/arch
makepkg -si                  # from source (long build)
makepkg -si -p PKGBUILD-bin  # or repackage the released binary (fast)
```

Codebreu is not in the official repositories of any distro, so `pacman -S codebreu`
and `apt install codebreu` do not work. The AUR packages are not published yet
either.

See also [runtime dependencies](./linux.md#runtime-dependencies) and
[uninstalling](./uninstall.md).

### Windows

**Installer (.msi)** — installs to `%LOCALAPPDATA%\Programs\Codebreu`, no administrator rights required:

```powershell
irm https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x64.msi -OutFile Codebreu.msi
msiexec /i Codebreu.msi
```

**Portable (.zip)** — unpack and run `codebreu.exe`:

```powershell
irm https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-windows-x86_64.zip -OutFile Codebreu.zip
Expand-Archive Codebreu.zip -DestinationPath Codebreu
.\Codebreu\codebreu.exe
```

### macOS

Not built yet. [`.github/workflows/release.yml`](https://github.com/otzpt/Codebreu/blob/main/.github/workflows/release.yml) only targets Windows and Linux for now — see [ROADMAP.md](https://github.com/otzpt/Codebreu/blob/main/ROADMAP.md). Build from source in the meantime; see the [macOS development docs](./development/macos.md).

### A note on signing

Releases are **not code-signed**. Windows SmartScreen will say "unknown publisher" (_More info → Run anyway_). This is the absence of a paid certificate, not a defect. Every file's checksum is on the release page if you want to verify it.

## System Requirements

### macOS

Codebreu requires macOS 12.0 (Monterey) or later.

| Version            | Codename    | Apple Status   | Codebreu Status      |
| ------------------ | ----------- | -------------- | ------------------- |
| macOS 27.x         | Golden Gate | Supported      | Supported           |
| macOS 26.x         | Tahoe       | Supported      | Supported           |
| macOS 15.x         | Sequoia     | Supported      | Supported           |
| macOS 14.x         | Sonoma      | EOL 2026-09-14 | Supported           |
| macOS 13.x         | Ventura     | EOL 2025-09-15 | Supported           |
| macOS 12.x (12.3+) | Monterey    | EOL 2024-09-16 | Supported           |
| macOS 12.0–12.2    | Monterey    | EOL 2024-09-16 | Partially Supported |

The macOS releases labelled "Partially Supported" (Monterey 12.0–12.2) do not support screen sharing via Collaboration, which connects through Zed Industries' collaboration servers; Codebreu doesn't run its own.
Screen sharing uses [ScreenCaptureKit.framework](https://developer.apple.com/documentation/screencapturekit/), which is available on macOS 12.3 and newer.

Apple support status and EOL dates are from [endoflife.date](https://endoflife.date/macos).

#### Mac Hardware

Codebreu supports machines with Intel (x86_64) or Apple (aarch64) processors that meet the above macOS requirements:

- MacBook Pro (Early 2015 and newer)
- MacBook Air (Early 2015 and newer)
- MacBook (Early 2016 and newer)
- Mac Mini (Late 2014 and newer)
- Mac Pro (Late 2013 or newer)
- iMac (Late 2015 and newer)
- iMac Pro (all models)
- Mac Studio (all models)

### Linux

Codebreu supports 64-bit Intel/AMD (x86_64) and 64-bit Arm (aarch64) processors.

Codebreu requires a Vulkan 1.3 driver and the following desktop portals:

- `org.freedesktop.portal.FileChooser`
- `org.freedesktop.portal.OpenURI`
- `org.freedesktop.portal.Secret` or `org.freedesktop.Secrets`

### Windows

Codebreu supports the following Windows releases:
| Version | Codebreu Status |
| ------------------------- | ------------------- |
| Windows 11, version 22H2 and later | Supported |
| Windows 10, version 1903 and later | Supported |

A 64-bit operating system is required to run Codebreu.

#### Windows Hardware

Codebreu supports machines with x64 (Intel, AMD) or Arm64 (Qualcomm) processors that meet the following requirements:

- Graphics: A GPU that supports DirectX 11 (most PCs from 2012+).
- Driver: Current NVIDIA/AMD/Intel/Qualcomm driver (not the Microsoft Basic Display Adapter).

### FreeBSD

Not yet available as an official download. Can be built [from source](./development/freebsd.md).

### Web

Not supported at this time. See our [Platform Support issue](https://github.com/zed-industries/zed/issues/5391).
