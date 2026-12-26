# Changelog

Notable changes to Codebreu, called V-Agent up to 1.2.2. Releases before 1.0.1 are described on the
[GitHub releases page](https://github.com/otzpt/Codebreu/releases). Work that is
planned but not done lives in [ROADMAP.md](./ROADMAP.md).

## 1.3.1 (unreleased)

Updated to Zed 1.33.0, from 1.28.1. The main changes that come with it:

### Added

- A thinking level (such as Low, High or Max) for Ollama models that offer one.
- Agent and terminal thread alerts are system notifications instead of pop-ups.
- The model, profile and thinking level can be changed for one thread only, with
  `ctrl-enter` or `ctrl-click` in their pickers.
- `agent.terminal_output_limit_bytes` limits how much command output is sent to
  the model, and `agent.auto_generate_thread_titles` turns automatic titles off.
  Both help small local models.
- A bookmark picker, a branch mode in the Git Panel, a `title_bar.show` setting,
  and "Open Output in Editor" in the terminal menu.

### Changed

- Faster rendering, terminal, project scanning and large search results.
- On Windows, the agent's sandbox no longer needs WSL. It needs Windows 11.
- The file finder no longer starts with the selected text. Set
  `file_finder.prefill_query_from_selection` to `true` to get that back.

### Fixed

- The Debian and Ubuntu package now installs the system libraries Codebreu
  needs. On a minimal system the app did not start without them.
- The empty agent message box said "Message the Codebreu".

## 1.3.0 (2026-12-26)

### Added

- **Codebreu Dark**, the new default theme: neutral black, white text and an
  amber accent. The previous default, Carbonfox, was not part of the app, so new
  installs showed One Dark instead. A theme you already chose is kept.
- **New logo**: a C with an amber text cursor in its opening.
- **Arduino language for `.ino` files.** Uses the C++ grammar, plus extra
  highlighting for the Arduino API, grouped the way Arduino IDE's
  `keywords.txt` groups it: `Serial`, `Keyboard` and `Mouse` as types, `setup`
  and `loop` as keywords, core functions such as `pinMode`, `digitalWrite` and
  `delay` as built-in functions. Previously `.ino` was plain C++.
- **Arduino toolbar** on `.ino` files, laid out like Arduino IDE 2: Verify,
  Upload, a board selector and Serial Monitor, all driven by arduino-cli.
  - The board selector lists the boards plugged in, rescanning when opened. A
    choice is saved to the sketch's `sketch.yaml` with `arduino-cli board
    attach`, which Arduino IDE 2 and arduino-cli also read.
  - A board arduino-cli does not recognise (most CH340 clones) shows as
    *Unknown board*; clicking it asks which board it is.
  - **Select Other Board…** searches every board arduino-cli knows. Boards
    whose core is not installed are marked; picking one installs the core in a
    terminal, then selects the board.
  - With no board chosen, Verify and Upload ask for one instead of failing,
    then carry on with the board picked.
- **Tools menu** with Verify, Upload, Serial Monitor and Board…, and an
  **Arduino Upload for C/C++ Files** toggle (remembered between sessions).
  With it on, `.c` and `.cpp` files get the Arduino controls. arduino-cli only
  builds a folder holding an `.ino` named after it, so the file's folder is
  copied into a generated sketch in Codebreu's data folder; the user's folder is
  not changed.
- **arduino-language-server** for `.ino` completions and diagnostics, the
  server Arduino IDE 2 uses. Downloaded on first use, together with clangd if
  none is available; the download is checked against the SHA-256 in the
  release's checksums file. It starts for the chosen board (the Uno when none
  is chosen) and restarts when the board changes.
- **Serial monitor baud rate from the sketch.** The monitor opens at the rate
  in the first `Serial.begin(...)` instead of arduino-cli's 9600 default.
- **Arduino tasks** (task: spawn): Upload, Compile, Serial Monitor and Install
  Board Core.
- **▶ Run button** in the editor toolbar for code files, the same action as
  **Run > ▶ Build & Run**. It picks the compiler or interpreter from the
  extension with no configuration: C, C++, Python, JavaScript, TypeScript, Go,
  Rust (`cargo run` inside a Cargo project, `rustc` otherwise), Java, Ruby, PHP,
  Lua and shell scripts. If none is installed, it offers to install one. On a
  sketch, Build & Run uploads.
- **Max Context for Ollama from the thread.** Click the context meter to choose
  Auto, 32k, 64k, 128k or a custom size for all Ollama models. The menu warns
  that the next message reloads the model and rereads the thread. The same
  setting in the Ollama provider settings is now called Max Context and shows
  Auto when it is not set.

### Changed

- **V-Agent is now called Codebreu**: *code* + *breu*, Portuguese for pitch
  black. Other projects are also called V-Agent, and one of them installs to the
  same folder on Windows. The program is now `codebreu`. On first start it takes
  over V-Agent's settings, threads and extensions, so close V-Agent first.
  Keymaps that use the old `vagent::` action names keep working.
- **Ollama models are unloaded when you are done with them.** Codebreu asked
  Ollama to keep every model loaded with no time limit, so a model stayed in
  VRAM after the app was closed. It is now unloaded when you close the app, and
  30 seconds after you close the agent panel or the last thread using it. A
  running answer finishes first. If Codebreu crashes, Ollama's own time limit
  applies (5 minutes by default). Models with a `keep_alive` in
  `available_models` are left to Ollama.

### Fixed

- **Ollama models without a context length in their Modelfile could not
  load.** Codebreu asked for the full length the model was trained for, 1,048,576
  tokens for Qwen4, which does not fit on most GPUs: the first message waited
  minutes and then failed with no explanation. Codebreu now asks for at most
  131,072 tokens. If the model still runs out of memory, it halves that, down to
  32,768, and remembers the length that loaded until the model is pulled again.
  If nothing fits, the thread shows Ollama's error and does not retry. Lengths
  set in the settings or the Modelfile are left as they are.
- **Thread titles reloaded the thread's first model after switching models.**
  Titles kept using the model the thread started with, so with Ollama each
  title pushed the model in use out of memory and reloading it added about
  two minutes after every answer. Titles now use the thread's current model
  unless `agent.thread_summary_model` is set. A title that fails is replaced by
  the first line of the first message instead of being retried every turn.
- **Run > ▶ Build & Run did nothing.** It started a task named "▶ Build & Run"
  that was never defined anywhere in the repository. It now runs the active
  file directly. The README said <kbd>F9</kbd> ran it, but F9 toggles a
  breakpoint; the README now points to the toolbar button and the menu.
- **Install prompts for missing toolchains ran Windows commands on Linux.**
  Opening a C, C++, Python, JavaScript, Go, Rust, Java, Ruby, PHP or Lua file
  with no toolchain offered an Install button that ran `winget`, `scoop` or
  `choco`. It now uses apt, dnf, pacman or xbps (the package managers
  `install.sh` supports), with package names checked against Debian 13,
  Ubuntu 24.04, Fedora 44, Arch and Void, and rustup for Rust. The package
  manager lists what it will install and asks before installing. The install
  runs in Codebreu's terminal, where sudo can ask for a password, instead of
  trying three terminal emulators and, failing those, running with no window.
  Windows is unchanged.
- The missing-arduino-cli prompt on Linux tried to run `winget`. It now runs
  arduino-cli's official `install.sh` into `~/.local/bin`.
- **Upload could flash the wrong board.** With a board chosen for a sketch but
  no port saved, Upload used the first board plugged in, even one arduino-cli
  recognised as a different board. It now uses a plugged-in board of the
  chosen type, else an unrecognised one (a CH340 clone may be it), else asks
  for a port.
- **Install wakatime-cli** on Linux opens the releases page with the system's
  URL handler instead of running `xdg-open` through `sh`.
- Hackatime heartbeats reported the editor as `Codebreu/1.0.0` in every
  release. They now report the version that is running.
- `cargo clippy -p zed` failed on Linux: `vagent_hackatime.rs` and
  `vagent_toolchain.rs` called `std::process::Command`, which `clippy.toml`
  disallows. Both now use `util::command`, and a failed `wakatime-cli` start
  is logged instead of ignored.

### Security

- `default_fqbn` and `default_port` read from a project's `sketch.yaml` are
  ignored unless they only contain characters an FQBN or port uses, since
  `sketch.yaml` can come from someone else's project and the values reach
  shell commands.
- Toolchain installs run with a fixed system `PATH`, from the home folder.
  Task terminals get the project's environment and activate a detected Python
  venv first, so a repository shipping `.venv/bin/sudo` could have captured
  the password typed into the install prompt.
- Build & Run compiles into Codebreu's per-user cache folder
  (`~/.cache/v-agent/run` on Linux) instead of the shared `/tmp/vagent-run`.
  On a machine with other users, one of them could create `/tmp/vagent-run`
  first and replace the program between compiling and running it.

## 1.2.1 (2026-10-10)

- **Synced upstream Zed to v1.16.3** (`03e2e21e3094`): a crash fix in the Git
  panel when a section is collapsed. The fork never modified that file, so it
  is byte-identical to upstream.
- **Removed dead sign-in code** left by an earlier upsell removal: unused
  variables and the never-read `show_sign_in` and `show_user_menu` fields of
  `TitleBarSettings`, plus their Settings UI toggles, which did nothing. The
  keys are still accepted in `settings.json`, so no settings file breaks.
- **FreeBSD release job:** installs `fontconfig` and writes a stub `bzip2.pc`
  (FreeBSD's base system has the library but no pkg-config module), each
  confirmed by a probe workflow in the same FreeBSD 14.2 VM. The job still
  fails later on compile errors in `crates/gpui_linux`; see the roadmap.

## 1.1.2 (2026-09-19)

- **Default Python language server is plain Pyright again** (`8c127a14e1`).
  Upstream Zed switched to `basedpyright` in v0.204.0 and the fork inherited
  it, which took one existing file from 0 to 23 warnings. `basedpyright` stays
  available per project with
  `"languages": {"Python": {"language_servers": ["basedpyright"]}}`.
- **Synced upstream Zed to v1.16.2** (`a5faebb646a0`). Includes the Wasmtime
  WASI fix for an extension filesystem sandbox escape
  ([zed-industries/zed#63140](https://github.com/zed-industries/zed/pull/63140));
  `wasmtime` moves from 36.0.12 to 36.0.14.
- **Void Linux packaging.**
  - `packaging/void/template`, an `xbps-src` template (`v-agent-bin`) for
    submission to `void-packages`. Building it produced
    `v-agent-bin-1.1.1_1.x86_64.xbps` (405 MB, 2284 MB installed) with no lint
    warnings.
  - A `Package Linux (Void .xbps)` step in the release workflow, building the
    same package with `xbps-create` in `ghcr.io/void-linux/void-glibc-full`.
  - Vulkan confirmed on Void 6.18.50_1 with an NVIDIA RTX 3050 Mobile (driver
    595.91.07): the release binary reached `Rendered first frame` on the GPU,
    not software rendering. Two findings from that check: a broken CUDA driver
    state does not mean Vulkan is broken (they are separate entry points), and
    Void's `mesa` installs no Vulkan driver, so the docs name the
    `mesa-vulkan-*` package to install.
  - Docs in `docs/src/development/voidlinux.md`.

## 1.1.0 (2026-08-14)

- **Fedora/RHEL `.rpm`**, built in a `fedora:latest` container. `Requires:`
  come from rpmbuild's own ELF scan, so they follow the binary's real linkage.
- **FreeBSD build fix:** the `scap_screen_capture` module was compiled on
  FreeBSD against a type alias defined only for Windows and Linux
  (`error[E0425]: cannot find type PlatformScreenCaptureFrame`).

## 1.0.1 (2026-07-26)

- **Arch Linux packaging** in `packaging/arch/`: `PKGBUILD-bin` (the AUR
  package `v-agent-bin`, installing the release binary) and `PKGBUILD`
  (from source). Both declare `depends=()` mirroring the official Arch `zed`
  package.
- The release workflow's `.pkg.tar.zst` previously had no `depends` and could
  not start on a clean system. It now carries the same set and takes `pkgver`
  from `script/get-crate-version`.
- **FreeBSD build job** in the release workflow, inside a FreeBSD 14.2 VM
  (`vmactions/freebsd-vm`), reusing upstream's `script/freebsd`. It is
  `continue-on-error`, so a FreeBSD failure cannot hold back a release.
