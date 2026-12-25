# Codebreu

*code* + *breu*, Portuguese for pitch black. Sounds like "code brew". Called
V-Agent up to 1.2.2.

A native, GPU-accelerated code editor with local-first AI and no telemetry.
Releases for Windows and Linux.

Codebreu is a **fork of [Zed](https://github.com/zed-industries/zed)** — it keeps
Zed's Rust engine (LSP, tree-sitter, multi-cursor, vim mode, splits, git,
terminal, extensions) and layers on its own identity and workflow.

> **Codebreu is not affiliated with, endorsed by, or sponsored by Zed Industries, Inc.**
> "Zed" is a trademark of Zed Industries, Inc. and is used here only to identify
> the upstream project this is derived from. See [CREDITS.md](./CREDITS.md).

## About this project

The changes on top of Zed are vibecoded and made for my own personal use. The
project is on GitHub so that anyone looking for something like it can use it,
and because GitHub gives me version control and a backup of the code. Treat it
as a personal project shared as is.

## Install

All commands below pull the **latest release** — they never go stale.
[Browse the releases](https://github.com/otzpt/Codebreu/releases) if you prefer
to download by hand.

### Linux

**One command, any distro** — detects your package manager and installs the
right thing, falling back to the portable tarball on anything untested:

```bash
curl -fsSL https://raw.githubusercontent.com/otzpt/Codebreu/main/install.sh | sh
```

Read [`install.sh`](./install.sh) first if you would rather see what it does.
On a distro with no native package (**Void** included) it installs under
`~/.local` and needs no root at all.

The rest of this section is the same thing done by hand.

**Arch, Manjaro, EndeavourOS, CachyOS** — native package:

```bash
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.pkg.tar.zst
sudo pacman -U Codebreu-x86_64.pkg.tar.zst
```

**Debian, Ubuntu, Mint, Pop!_OS** — `.deb`:

```bash
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-amd64.deb
sudo apt install ./Codebreu-amd64.deb
```

**Fedora, RHEL, openSUSE** — `.rpm`:

```bash
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.rpm
sudo dnf install ./Codebreu-x86_64.rpm
```

**Any distro** — AppImage, no install needed:

```bash
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.AppImage
chmod +x Codebreu-x86_64.AppImage
./Codebreu-x86_64.AppImage
```

**Portable tarball** — unpack and run:

```bash
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-linux-x86_64.tar.gz
tar -xzf Codebreu-linux-x86_64.tar.gz
./Codebreu-linux-x86_64/codebreu
```

**Void Linux (glibc)**: the one-command installer above is the easy path, and
needs no root. A native `.xbps` is also published. There is no xbps
*repository* to install it from, and xbps installs from repositories only, so
index the download directory first. Do not rename the file:

```bash
# The asset name carries the version, so "latest/download" cannot be used here.
ver=1.2.2
curl -LO "https://github.com/otzpt/Codebreu/releases/download/v$ver/codebreu-${ver}_1.x86_64.xbps"
xbps-rindex -a codebreu-*.x86_64.xbps
sudo xbps-install -R "$PWD" codebreu
```

**Install a Vulkan driver too**, whichever route you took. The package cannot
depend on one: Void has no `vulkan-driver` virtual package and `mesa` ships no
Vulkan driver of its own. Pick `mesa-vulkan-radeon`, `mesa-vulkan-intel`,
`mesa-vulkan-nouveau`, or `nvidia` for your GPU. Without it Codebreu installs
cleanly and then fails to start, which is a confusing way to find out.

Requirements are glibc >= 2.35 (check with `ldd --version`) and a working
Vulkan driver (`vulkaninfo --summary`). The **musl** variant of Void cannot run
these binaries under any circumstance: they are glibc-linked and the GUI has
never been built against musl.

See [the Void Linux guide](./docs/src/development/voidlinux.md) for building
the package yourself from `packaging/void/template`, and
[ROADMAP.md](./ROADMAP.md) for what is still outstanding.

**Build the Arch package yourself** — from a checkout, if you would rather not
trust a prebuilt binary:

```bash
git clone https://github.com/otzpt/Codebreu.git
cd Codebreu/packaging/arch
makepkg -si                  # from source (long build)
makepkg -si -p PKGBUILD-bin  # or repackage the released binary (fast)
```

#### Runtime dependencies

The `.pkg.tar.zst` and `.deb` declare their dependencies, so `pacman -U` and
`apt install` pull them in automatically. The **AppImage and tarball do not** —
they are a bare binary. If Codebreu exits immediately or complains about a
missing shared library, install the runtime set by hand:

```bash
# Arch / Manjaro / EndeavourOS / CachyOS
sudo pacman -S --needed alsa-lib curl fontconfig gcc-libs git glib2 libxcb \
  libx11 libxkbcommon libxkbcommon-x11 sqlite vulkan-icd-loader wayland zstd
```

On **Debian/Ubuntu** the runtime libraries ship with any desktop install, so the
AppImage normally just works. Rather than hand-install them — package names
moved in Ubuntu 24.04's `t64` transition, and `libasound2` there is now a
*different* package — let `apt` resolve the real set from the `.deb`:

```bash
# Debian / Ubuntu / Mint / Pop!_OS
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-amd64.deb
sudo apt install -y ./Codebreu-amd64.deb   # pulls in every runtime dependency
```

You also need a working Vulkan driver for GPU acceleration — `vulkan-icd-loader`
plus `mesa` (AMD/Intel) or `nvidia-utils` (NVIDIA) on Arch; `libvulkan1` plus
`mesa-vulkan-drivers` on Debian/Ubuntu.

To uninstall: `sudo pacman -R codebreu` (Arch) or `sudo apt remove codebreu`
(Debian/Ubuntu). The AppImage and tarball are self-contained — just delete them.

### Windows

**Installer (.msi)** — installs to `%LOCALAPPDATA%\Programs\Codebreu`, no
administrator rights required:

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

Not built yet — see [ROADMAP.md](./ROADMAP.md). Build from source meanwhile.

### A note on signing

Releases are **not code-signed**. Windows SmartScreen will say "unknown
publisher" (*More info → Run anyway*), and macOS would require right-click →
Open. This is the absence of a paid certificate, not a defect. Every file's
checksum is on the release page if you want to verify it.

### Updating

Codebreu does not update itself. **Codebreu > Check for Updates** asks the
GitHub releases API once, when you choose it, and tells you whether a newer
release exists; **View release** opens the page. To update, install the new
release the same way you installed the first one. Details, and exactly what
the request sends, are in [docs/src/update.md](./docs/src/update.md). What
changed in each release is in [CHANGELOG.md](./CHANGELOG.md).

### Distro repositories

`pacman -S codebreu` and `apt install codebreu` from the *official* repositories
are not available: those require the distro's own maintainers to adopt the
package. The commands above install the same binaries directly.

For Arch, the AUR PKGBUILDs live in [`packaging/arch/`](./packaging/arch) and
can be built locally today with `makepkg -si`; publishing them to the AUR is
still pending. See [ROADMAP.md](./ROADMAP.md) for the details and what a
self-hosted repository would take.

## What Codebreu adds on top of Zed

- **Activity bar**: a VS Code-style left icon rail (Explorer, Search, Git, AI,
  Terminal, Extensions, Settings) with true open/close toggling
- **Colorful file icons**: Material-style language icons in the project tree
- **One-click Build & Run**: click **▶** in the editor toolbar (or
  **Run > ▶ Build & Run**) and Codebreu picks the compiler or interpreter from
  the file's extension (gcc, g++, python, node, go, rustc/cargo, java, …),
  builds and runs it in a terminal. Nothing to configure. If the toolchain is
  missing, it offers to install it
- **Local-first AI**: the agent panel defaults to a local
  [Ollama](https://ollama.com) model (no API key, nothing leaves your machine).
  [llama.cpp](https://github.com/ggml-org/llama.cpp) is a built-in provider
  too (`http://localhost:8080`). Bring your own key (Gemini, OpenAI, Anthropic,
  or any OpenAI-compatible endpoint such as Groq) for a cloud model if you
  prefer. MCP context servers are fully supported (see
  [Choosing a local model](#choosing-a-local-model))
- **A Lean agent profile**: eight tools instead of 23, about 6,200 tokens per
  request instead of about 11,300, for small local models and tight
  per-minute token limits
- **No telemetry**: the telemetry toggles that posted to Zed Industries'
  servers were removed in 1.1.2, and Zed's updater, which would resolve
  releases on their server, is disabled in the code
- **Update check on request**: **Codebreu > Check for Updates** asks GitHub
  once, when you click it, whether a newer release exists, and offers to open
  the release page. It never installs anything. See
  [Updating](#updating)
- **Suggestions for embedded work**: opening an assembly (`.asm`, `.s`,
  `.S`) or Pico PIO (`.pio`) file offers the matching extension. MicroPython
  (`.mpy`) files open as Python. These and old Arduino (`.pde`) sketches show
  the icon of the language they are based on
- **Arduino**: `.ino` sketches get Arduino IDE 2's toolbar (Verify, Upload, a
  board selector, Serial Monitor), a **Tools** menu, Arduino-aware
  completions, and extra colours for the Arduino API (see [Arduino](#arduino))
- **Agent slash commands**: `/model`, `/effort`, `/clear`, alongside Zed's
  `/compact` and `@` context (files, symbols, web fetch, threads, diagnostics)
- **Codebreu branding**: app icon, menus, and a dark default theme

## Choosing a local model

The agent panel needs a model that supports **tool calling** — without it the
model can read your prompt but can't open files, search, or edit anything. Many
popular "coder" models are completion/fill-in-the-middle models and have no tool
support at all. Check before you commit to one:

```sh
ollama show <model>   # look for "tools" under Capabilities
```

| Model | Tools | Notes |
|---|---|---|
| `qwen3:8b` | ✅ | Trained for agentic use; thinking mode improves tool *selection*. Good 8 GB VRAM pick |
| `qwen3-coder:30b` | ✅ | Best local agentic coder, but ~18 GB — needs 24 GB VRAM |
| `devstral:24b` | ✅ | Purpose-built for agentic SWE; ~14 GB |
| `qwen2.5-coder:7b` | ✅ | Strong at completion, **weak at deciding to use tools** — often needs prompting |
| `llama3.1:8b` | ✅ | Tool calling fine, code ability weak |
| `deepseek-coder-v2` | ❌ | **No tool support** — completion/FIM only, cannot drive the agent |

**Sizing:** a Q4 model needs roughly its file size in VRAM. Exceeding your card
spills to system RAM and gets dramatically slower — Ollama will still run it, so
slowness is usually the symptom, not an error.

**Context windows are handled for you.** Ollama defaults to a small context
(2–4k tokens), which silently truncates tool definitions out of the prompt — the
single most common reason a local model "ignores" its tools. Codebreu reads each
model's real context length and sends it explicitly, so you don't have to set
`num_ctx` yourself.

**If local isn't enough:** agentic coding is genuinely hard below ~14B. A
practical split is a local model for completion and inline edits, with a
bring-your-own-key provider (Groq's free tier is fast and runs 32B-class models)
for agent mode. Local-first doesn't have to mean local-only.

## Arduino

Open a sketch (`Blink/Blink.ino`). The editor toolbar shows the same controls
as Arduino IDE 2:

| Control | Does |
|---|---|
| **✓ Verify** | Compiles the sketch (`arduino-cli compile`) |
| **→ Upload** | Compiles and uploads it to the board (`arduino-cli compile --upload`) |
| **Board selector** | Lists the boards plugged in; pick one, or **Select Other Board…** to search every board arduino-cli knows |
| **Serial Monitor** | Opens `arduino-cli monitor` on the board's port |

The same actions are in the **Tools** menu (Verify, Upload, Serial Monitor,
Board…). **Run > ▶ Build & Run** on a sketch uploads it.

Codebreu uses [arduino-cli](https://github.com/arduino/arduino-cli), the
backend Arduino IDE 2 is built on. If it is missing, opening a `.ino` file
offers to install it.

**Choosing the board.** Opening the board selector rescans the USB ports:

- A board arduino-cli recognises (official Arduino boards, for example) shows
  by name with its port. Click it to use it.
- A USB serial adapter it cannot identify (most CH340 clones) shows as
  *Unknown board*. Clicking it asks which board it is.
- The choice is saved in the sketch's `sketch.yaml` with
  `arduino-cli board attach`, the file Arduino IDE 2 and arduino-cli also
  read, so it is remembered next time.
- With nothing chosen, Verify and Upload ask for the board instead of failing.

**Boards whose core is not installed.** **Select Other Board…** also lists
boards from cores that are not installed yet, marked *installs arduino:samd*
(for example). Picking one installs the core in a terminal (about a minute for
`arduino:avr`), then selects the board.

**Serial monitor baud rate.** The monitor opens at the rate in the sketch's
first `Serial.begin(...)`, so `Serial.begin(115200)` gets 115200 instead of
arduino-cli's 9600 default. A rate given through a constant or macro is not
read; the monitor then uses 9600.

**Completions and errors.** `.ino` files use
[arduino-language-server](https://github.com/arduino/arduino-language-server),
the language server Arduino IDE 2 uses. Codebreu downloads it (and clangd, which
it runs underneath) the first time a sketch is opened. It turns the sketch into
the C++ arduino-cli builds, so `Serial.`, `pinMode` and the rest complete, and
they are not flagged as errors the way plain clangd flags them. It starts for
the chosen board, or the Uno when none is chosen, and that board's core must be
installed. Open the sketch folder itself (the folder holding `Blink.ino`) as
the project, as Arduino IDE 2 does; the server treats the project folder as
the sketch.

**Colours.** On top of the C++ colours, the Arduino API is highlighted the way
Arduino IDE groups it: `Serial`, `Keyboard` and `Mouse` as types, `setup` and
`loop` as keywords, core functions such as `pinMode`, `digitalWrite` and
`delay` as built-in functions, and constants such as `HIGH`, `OUTPUT` and
`LED_BUILTIN` as constants. How each group looks depends on the theme.

**Plain C/C++ files.** Check **Tools > Arduino Upload for C/C++ Files** to get
the Arduino controls on `.c` and `.cpp` files too. arduino-cli only builds a
folder that holds an `.ino` named after it, so Codebreu copies the file's folder
(its top-level `.c`, `.cpp` and `.h` files) into a generated sketch in Codebreu's
data folder and builds that. Your folder is not changed. As with PlatformIO,
the code needs `#include <Arduino.h>` and its own `setup()` and `loop()`. While
the option is checked, the ▶ Run button is replaced by the Arduino controls for
those files.

**Tasks.** The same commands are also tasks (<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd>,
**task: spawn**): **Arduino: Upload**, **Arduino: Compile**,
**Arduino: Serial Monitor** and **Arduino: Install Board Core**.

**Errors you may hit:**

| Message | Fix |
|---|---|
| `platform not installed` | Pick the board in **Select Other Board…**, which installs its core, or run **Arduino: Install Board Core** |
| `main file missing from sketch` | The `.ino` must be named after its folder: `Blink/Blink.ino` |
| `Permission denied` on the port | Your user is not in the group that owns it. Find the group with `stat -c %G /dev/ttyACM0` (`dialout` on Void), add yourself with `sudo usermod -aG <group> $USER`, then log out and back in |
| `No board port found` | Plug the board in, then open the board selector so it rescans |

## Coding-time tracking (Hackatime / WakaTime) — optional

Codebreu can log how long you spend coding to
[Hackatime](https://hackatime.hackclub.com) or any WakaTime-compatible service.
**It is off unless you deliberately set it up**, and it is not enabled by any
default in Codebreu.

To turn it on:

1. Get your config from
   [hackatime.hackclub.com/my/wakatime_setup](https://hackatime.hackclub.com/my/wakatime_setup).
   It writes `~/.wakatime.cfg` with your `api_url` and `api_key`.
2. Install the agent binary, `wakatime-cli`. If you've used a WakaTime plugin in
   another editor you already have it in `~/.wakatime/`. If not, Codebreu will
   notice and offer to download it for you from the official
   [wakatime/wakatime-cli](https://github.com/wakatime/wakatime-cli) releases —
   in a visible terminal that shows the URL and destination first.

**What gets sent, and to whom:** heartbeats go to the `api_url` in *your*
`~/.wakatime.cfg` (Hackatime, or WakaTime, or your own server) — never to
Codebreu, and never to Zed. Each heartbeat contains the file path, project name,
language, a timestamp, and whether it was a save. Your file *contents* are never
sent. Sending is handled by `wakatime-cli` itself, the same agent every other
WakaTime editor plugin uses.

**What Codebreu does, precisely:** on save, and on opening or switching files
(throttled to one heartbeat per file per two minutes), it runs `wakatime-cli`
with the file path and a timestamp. That is the entire integration. Codebreu
does not read your config, does not hold your API key, and makes no network
requests of its own.

**What `wakatime-cli` does beyond that — worth knowing, and not Codebreu's
doing.** The agent is a separate program with its own behaviour. From version
2.21 it scans local transcript logs from AI coding tools (Claude Code, Codex,
Amp, Continue, Cody, Roo Code) to attribute AI-assisted line changes, and
reports a *count* of changed lines. It reads those transcripts on your machine
whether the editor is Codebreu, VS Code, or anything else with a WakaTime
plugin. If you would rather it did not, that is a conversation with WakaTime,
not with Codebreu — but you should know it happens rather than discover it.

`wakatime-cli` also maintains an offline queue and its own logs under
`~/.wakatime/`. Run it with `--verbose --log-file <path>` to see exactly what
it collects and sends.

**To turn it off:** delete or rename `~/.wakatime.cfg`. Codebreu then does
nothing at all — no network calls, no prompts, and `wakatime-cli` is never
invoked.

## Building from source

Everyone needs [Rust](https://rustup.rs) (stable), `protoc` and CMake. Then the
platform bits below.

### 1. Get the code

```sh
git clone https://github.com/otzpt/Codebreu.git
cd Codebreu
```

### 2. Install build dependencies

**Arch / Manjaro:**

```sh
sudo pacman -S --needed base-devel rustup cmake clang lld llvm protobuf \
  vulkan-icd-loader wayland libxkbcommon libxcb fontconfig freetype2 \
  alsa-lib libgit2 sqlite zstd pipewire
rustup default stable
```

**Debian / Ubuntu:**

```sh
sudo apt update && sudo apt install -y \
  build-essential cmake clang lld llvm pkg-config protobuf-compiler \
  libvulkan1 libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype6-dev \
  libasound2-dev libgit2-dev libsqlite3-dev libzstd-dev libssl-dev \
  libglib2.0-dev libva-dev pipewire xdg-desktop-portal
```

(Or just run `script/linux`, which detects your distro and installs the set.)

**Windows:** install the Windows 10/11 SDK (for `rc.exe`), plus `protoc` and
CMake on `PATH`. If the icon-embedding step cannot find `rc.exe`, point it at
the SDK:

```powershell
$env:ZED_RC_TOOLKIT_PATH = "C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64"
```

### 3. Build

```sh
cargo build --release --bin codebreu
```

The binary lands in `target/release/codebreu` (`codebreu.exe` on Windows).
A full build takes roughly 15–40 minutes depending on the machine.

Run it straight from the target directory:

```sh
./target/release/codebreu .
```

### 4. Optional — build the installers

**Windows `.msi`** (needs the [WiX](https://wixtoolset.org) dotnet tool):

```powershell
dotnet tool install --global wix
pwsh packaging/windows/build-msi.ps1 -TargetDir target -OutFile Codebreu.msi
```

The Linux `.deb`, `.AppImage` and Arch `.pkg.tar.zst` are produced by the
release workflow — see [`.github/workflows/release.yml`](.github/workflows/release.yml)
for the exact steps if you want to reproduce them locally.

### Contributing back

```sh
git checkout -b my-change
# ... edit ...
cargo build --release --bin codebreu   # make sure it still builds
git commit -am "Describe the change"
git push origin my-change
```

Then open a pull request. See [CONTRIBUTING.md](./CONTRIBUTING.md) — changes to
the underlying editor are often better sent upstream to Zed.

## License

Codebreu is a derivative work of Zed, which is licensed under
**GPL-3.0-or-later**. Accordingly, **Codebreu is released under
GPL-3.0-or-later** — see [LICENSE-GPL](./LICENSE-GPL). Portions of the codebase
(GPUI and other libraries) are Apache-2.0 — see [LICENSE-APACHE](./LICENSE-APACHE).

Third-party attribution (Zed, One Dark, Nightfox/Carbonfox, the Material Icon
Theme, and the Arduino tools) is documented in [CREDITS.md](./CREDITS.md).
