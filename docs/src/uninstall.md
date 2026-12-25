---
title: Uninstall
description: "This guide covers how to uninstall Codebreu on different operating systems."
---

# Uninstall

This guide covers how to uninstall Codebreu on different operating systems. See [Installation](./installation.md) for how Codebreu is packaged on each platform.

## Linux

### Arch, Manjaro, EndeavourOS, CachyOS

```sh
sudo pacman -R codebreu
```

### Debian, Ubuntu, Mint, Pop!\_OS

```sh
sudo apt remove codebreu
```

### AppImage or portable tarball

These are self-contained — delete the `.AppImage` file or the extracted tarball directory.

### Removing User Data (Optional)

To completely remove Codebreu's configuration, data, and cache:

```sh
rm -rf ~/.config/codebreu
rm -rf ~/.local/share/codebreu
rm -rf ~/.cache/codebreu
rm -rf ~/.local/state/codebreu
```

(Or the equivalents under `$XDG_CONFIG_HOME`, `$XDG_DATA_HOME`, `$XDG_CACHE_HOME`, `$XDG_STATE_HOME` if you've customized those.)

## Windows

### Standard Installation

1. Quit Codebreu if it's running
2. Open Settings (Windows key + I)
3. Go to "Apps" > "Installed apps" (or "Apps & features" on Windows 10)
4. Search for "Codebreu"
5. Click the three dots menu next to Codebreu and select "Uninstall"
6. Follow the prompts to complete the uninstallation

Alternatively, you can:

1. Open the Start menu
2. Right-click on Codebreu
3. Select "Uninstall"

### Portable (.zip)

Delete the extracted folder — nothing else was installed.

### Removing User Data (Optional)

To completely remove all Codebreu configuration files and data:

1. Press `Windows key + R` to open Run
2. Type `%APPDATA%` and press Enter
3. Delete the `Codebreu` folder if it exists
4. Press `Windows key + R` again, type `%LOCALAPPDATA%` and press Enter
5. Delete the `Codebreu` folder if it exists

## macOS

Codebreu doesn't ship prebuilt macOS releases yet (see [Installation](./installation.md)). If you built it from source, quit the app and remove:

```sh
rm -rf ~/.config/codebreu
rm -rf ~/Library/Application\ Support/Codebreu
rm -rf ~/Library/Caches/Codebreu
rm -rf ~/Library/Logs/Codebreu
rm -rf ~/.local/state/Codebreu
```

## Troubleshooting

If you encounter issues during uninstallation:

- **macOS/Windows**: Ensure Codebreu is completely quit before attempting to uninstall. Check Activity Monitor (macOS) or Task Manager (Windows) for any running Codebreu processes.
- **All platforms**: If you want to start fresh while keeping Codebreu installed, you can delete the configuration directories instead of uninstalling the application entirely.

For additional help, see the [Linux-specific documentation](./linux.md) or [open an issue](https://github.com/otzpt/Codebreu/issues).
