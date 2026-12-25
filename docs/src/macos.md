---
title: Codebreu on macOS
description: "Codebreu doesn't ship prebuilt macOS releases yet. This page covers building from source and what to expect once you do."
---

# Codebreu on macOS

Codebreu doesn't ship prebuilt macOS releases yet — [`.github/workflows/release.yml`](https://github.com/otzpt/Codebreu/blob/main/.github/workflows/release.yml) only builds Windows and Linux for now (it needs a Mac runner and signing setup; see [ROADMAP.md](https://github.com/otzpt/Codebreu/blob/main/ROADMAP.md)). The upstream Zed engine Codebreu is built on supports macOS, so building from source works today.

## Building from Source

See the [macOS development documentation](./development/macos.md) for build instructions. Run the built binary with:

```sh
./target/release/codebreu .
```

## System Requirements

- macOS 12.0 (Monterey) or later
- Apple Silicon (M1/M2/M3/M4) or Intel processor

Codebreu uses Metal for GPU-accelerated rendering, which is available on all supported macOS versions.

## Uninstall

If you built Codebreu from source and want to remove it, delete your build directory and, optionally, your settings and extensions:

```sh
rm -rf ~/.config/codebreu
rm -rf ~/Library/Application\ Support/Codebreu
rm -rf ~/Library/Caches/Codebreu
rm -rf ~/Library/Logs/Codebreu
rm -rf ~/.local/state/Codebreu
```

## Troubleshooting

### GPU or rendering issues

Codebreu uses Metal for rendering. If you experience graphical glitches:

1. Ensure macOS is up to date
2. Restart your Mac to reset the GPU state
3. Check Activity Monitor for GPU pressure from other apps

### High memory or CPU usage

If Codebreu uses more resources than expected:

1. Check for runaway language servers in the terminal output ({#action zed::OpenLog})
2. Try disabling extensions one by one to identify conflicts
3. For large projects, consider using [project settings](./reference/all-settings.md#file-scan-exclusions) to exclude unnecessary folders from indexing

For additional help, see the [Troubleshooting guide](./troubleshooting.md) or [open an issue](https://github.com/otzpt/Codebreu/issues).
