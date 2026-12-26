> [!IMPORTANT]
> Remove this line to confirm you've reviewed this PR before submitting.

<div align="center">

<img src="crates/zed/resources/app-icon.png" alt="Codebreu logo" width="112">

# Codebreu

**A fast, native code editor with local AI and no telemetry.**

[![Latest release](https://img.shields.io/github/v/release/otzpt/Codebreu?color=FFB000&labelColor=0E0C0A)](https://github.com/otzpt/Codebreu/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-F7EEDC?labelColor=0E0C0A)](./LICENSE-GPL)
![Platforms: Linux and Windows](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows-F7EEDC?labelColor=0E0C0A)

[Install](#install) · [Documentation](./docs/src/SUMMARY.md) · [Changelog](./CHANGELOG.md) · [Roadmap](./ROADMAP.md)

<img src="docs/assets/screenshot.png" alt="Codebreu with two Rust files side by side and a terminal below" width="860">

</div>

Codebreu is a fork of [Zed](https://github.com/zed-industries/zed). It keeps
Zed's GPU-accelerated Rust engine and adds AI that runs on your own machine,
one-click Build & Run, and Arduino support.

The name is *code* + *breu*, Portuguese for pitch black, and sounds like "code
brew". Up to version 1.2.2 it was called V-Agent.

> [!NOTE]
> **This is a personal project.** The changes on top of Zed are vibecoded and
> made for my own use. The code is public so that anyone looking for something
> like it can use it, and it is shared as is.

## Features

- **Local AI by default.** The agent panel uses [Ollama](https://ollama.com) or
  [llama.cpp](https://github.com/ggml-org/llama.cpp), with no API key. Your own
  key for Gemini, OpenAI, Anthropic or any OpenAI-compatible service also works,
  and so do MCP servers.
- **Build & Run.** Click **▶** and Codebreu picks the compiler or interpreter
  from the file's extension. If it is missing, Codebreu offers to install it.
- **Arduino.** Sketches get Verify, Upload, a board selector and a serial
  monitor, like Arduino IDE 2. [Read the guide](./docs/src/arduino.md).
- **Familiar layout.** An activity bar on the left opens and closes the
  explorer, search, Git, AI and terminal panels.
- **Lean agent profile.** Eight tools instead of 23 cut each request from about
  11,300 tokens to 6,200, which helps small local models.
- **Its own theme.** Codebreu Dark is black and white with an amber accent and
  bright syntax colours.
- **No telemetry.** Zed's telemetry and automatic updater are turned off.
  Codebreu checks for a new version only when you ask it to.
- **Everything from Zed.** Language servers, tree-sitter, Vim mode, multiple
  cursors, Git, a terminal and extensions.

## Install

### Linux

```sh
curl -fsSL https://raw.githubusercontent.com/otzpt/Codebreu/main/install.sh | sh
```

The [script](./install.sh) installs the right package for your distro, or a
portable copy in `~/.local` if there is none. You need glibc 2.35 or newer and a
working Vulkan driver.

### Windows

```powershell
irm https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x64.msi -OutFile Codebreu.msi
msiexec /i Codebreu.msi
```

It installs for your user only and needs no administrator rights. The releases
are not code-signed, so SmartScreen warns about an unknown publisher: choose
**More info**, then **Run anyway**.

### Direct downloads

| System | File |
|---|---|
| Windows | [Installer](https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x64.msi) · [Portable zip](https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-windows-x86_64.zip) |
| Arch | [`.pkg.tar.zst`](https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.pkg.tar.zst) |
| Debian, Ubuntu | [`.deb`](https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-amd64.deb) |
| Fedora | [`.rpm`](https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.rpm) |
| Void | [`.xbps`, with extra steps](./docs/src/installation.md) |
| Other Linux | [AppImage](https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.AppImage) · [Tarball](https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-linux-x86_64.tar.gz) |

macOS builds are not published yet. The [installation guide](./docs/src/installation.md)
has the commands for each distro, and [Update](./docs/src/update.md) covers new
versions.

**Coming from V-Agent?** Close it before you first open Codebreu. Your settings,
threads and extensions move over on their own.

## Set up local AI

1. Install [Ollama](https://ollama.com/download).
2. Download a model that supports tools, for example `ollama pull gpt-oss:20b` for
   a GPU with 8 GB of memory and 16 GB of RAM. With 32 GB of RAM, use
   `qwen4:35b-a3b-q4_K_M`.
3. Open the agent panel and pick the model.

[Choosing a model](./docs/src/ai/use-a-local-model.md#choosing-a-model) compares
models by size and tool support.

## Documentation

- [Getting started](./docs/src/getting-started.md)
- [Local models](./docs/src/ai/use-a-local-model.md)
- [Arduino](./docs/src/arduino.md)
- [Coding-time tracking with Hackatime or WakaTime](./docs/src/hackatime.md) (off by default)
- [Linux troubleshooting](./docs/src/linux.md#troubleshooting)

## Building from source

You need stable [Rust](https://rustup.rs), CMake and `protoc`, plus the system
packages for [Linux](./docs/src/development/linux.md) or
[Windows](./docs/src/development/windows.md).

```sh
git clone https://github.com/otzpt/Codebreu.git
cd Codebreu
cargo build --release --bin codebreu
./target/release/codebreu .
```

A full build takes roughly 15 to 40 minutes. The [packaging guide](./packaging/README.md)
explains how to build the installers.

## Contributing

Bug reports and pull requests are welcome. Read [CONTRIBUTING.md](./CONTRIBUTING.md)
first: changes to the underlying editor are often better sent to Zed.

## License

Codebreu is released under [GPL-3.0-or-later](./LICENSE-GPL), like Zed. Some
libraries, including GPUI, are under [Apache-2.0](./LICENSE-APACHE).
[CREDITS.md](./CREDITS.md) lists the third-party work it uses.

Codebreu is not affiliated with, endorsed by, or sponsored by Zed Industries,
Inc. "Zed" is a trademark of Zed Industries, Inc., used here only to identify the
project Codebreu is based on.
