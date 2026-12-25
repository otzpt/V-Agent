---
title: Codebreu on Windows
description: "Install Codebreu on Windows via the .msi installer or the portable .zip, both from GitHub Releases."
---

# Codebreu on Windows

## Installing Codebreu

See [Installation](./installation.md) for the `.msi` installer and portable `.zip` download commands, both from [GitHub Releases](https://github.com/otzpt/Codebreu/releases). There is no preview or nightly channel; every release is a single stable build, and Codebreu does not auto-update (see [Update](./update.md)).

You can also build Codebreu from source, see [these docs](./development/windows.md) for instructions.

Codebreu isn't available via winget or any other package manager yet.

## Uninstall

- Installed via installer: Use `Settings` → `Apps` → `Installed apps`, search for Codebreu, and click Uninstall.
- Built from source: Remove the build output directory you created (e.g., your target/install folder).

Your settings and extensions live in your user profile. When uninstalling, you can choose to keep or remove them.

## Remote Development (SSH)

Codebreu supports remote development on Windows through both SSH and WSL. You can connect to remote servers via SSH or work with files inside WSL distributions directly from Codebreu.

For detailed instructions on setting up and using remote development features, including SSH configuration, WSL setup, and troubleshooting, see the [Remote Development documentation](./remote-development.md).

## Troubleshooting

### Codebreu fails to start or shows a blank window

- Check that your hardware and operating system version are compatible with Codebreu. See our [installation guide](./installation.md) for more information.
- Update your GPU drivers from your GPU vendor (Intel/AMD/NVIDIA/Qualcomm).
- Ensure hardware acceleration is enabled in Windows and not blocked by third‑party software.
- Try launching Codebreu with no extensions or custom settings to isolate conflicts.

### Terminal issues

If activation scripts don’t run, update to the latest version and verify your shell profile files are not exiting early. For Git operations, confirm Git Bash or PowerShell is available and on PATH.

### SSH remoting problems

When prompted for credentials, use the graphical askpass dialog. If it doesn’t appear, check for credential manager conflicts and that GUI prompts aren’t blocked by your terminal.

### Graphics issues

#### Codebreu fails to open / degraded performance

Codebreu requires a DirectX 11 compatible GPU to run. If Codebreu fails to open, your GPU may not meet the minimum requirements.

To check if your GPU supports DirectX 11, run the following command:

```
dxdiag
```

This will open the DirectX Diagnostic Tool, which shows the DirectX version your GPU supports under `System` → `System Information` → `DirectX Version`.

If you're running Codebreu inside a virtual machine, it will use the emulated adapter provided by your VM. While Codebreu will work in this environment, performance may be degraded.
