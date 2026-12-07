# V-Agent roadmap

Post-1.0 work, in rough priority order.

## Python default language server: plain Pyright (done in 1.1.2)

Upstream Zed switched the default Python language server from `pyright` to
`basedpyright` in v0.204.0 ([Zed blog: Making Python in Zed
Fun](https://zed.dev/blog/making-python-in-zed-fun)), and V-Agent inherited
that through an upstream sync. A fresh install reported one existing Python
file going from 0 to 23 warnings, purely from stricter import checks.

Fixed in `8c127a14e1` (2026-09-14): `assets/settings/default.json` lists
`["pyright", "ruff", "!ty", "!pyrefly", "!basedpyright", "!pylsp", "..."]`.
Anyone who wants `basedpyright`'s extra strictness can opt in per project with
`"languages": {"Python": {"language_servers": ["basedpyright"]}}`.

Watch for this on every upstream sync: a merge that restores upstream's
`basedpyright` default would bring the noise back.

## Shells: batch, bash, PowerShell (post-release)

Goal: first-class support for running batch (`.bat`/`.cmd`), bash (`.sh`) and
PowerShell (`.ps1`) scripts.

What already works today:

- The integrated terminal runs any shell via the `terminal.shell` setting —
  point it at `cmd.exe`, `bash`, or `pwsh.exe`.
- **bash (`.sh`) is already fully native** — bundled tree-sitter grammar
  (highlighting) *and* bash-language-server (completions, diagnostics).

What this task adds — batch and PowerShell have NO native support today, not
even highlighting:

- Bundle tree-sitter grammars for `.bat`/`.cmd` and `.ps1` (community grammars
  `tree-sitter-powershell` and a batch grammar exist), or ship them as
  extensions.
- Optional: PowerShell LSP (PowerShellEditorServices) for `.ps1` IDE features.
- Quick shell switching from the terminal UI (a dropdown), not just settings.
- **Build & Run** detecting script type by extension and invoking the right
  interpreter automatically (`.bat`/`.cmd` → cmd, `.ps1` → PowerShell,
  `.sh` → bash — bash already covered).

## Niche languages as a differentiator (positioning)

Programmers of "forgotten" languages — Pascal, Ada, Fortran, Zig, Nim, Crystal,
Haskell, OCaml, Forth, assembly — skew toward purists who distrust telemetry
and want a fast, honest tool. VS Code treats these as second-class; Vim/Emacs
serve them but intimidate newcomers. V-Agent already fits this crowd: **zero
telemetry** (verified) and **local-first AI**.

The play is not to bundle every language (that bloats the binary). It is:

- Keep the community extension registry (already kept) so Zig/Nim/Haskell/OCaml
  and friends are one click away.
- **Curate** a recommended set of niche-language extensions with frictionless
  install.
- Bundle a small number the Zed ecosystem underserves but this audience wants.
  **First concrete target: Pascal / FreePascal** (a maintainer here already
  uses FPC). Needs a tree-sitter grammar + optional LSP (e.g. pasls).

This pairs naturally with the batch/PowerShell grammar work above.

## Discord Rich Presence (opt-in)

Show the file, language and workspace being edited in the user's Discord
status. Possible: yes, and it needs no editor-core change to start.

How Discord does it (docs.discord.com, "RPC"): the editor talks to the local
Discord client over an IPC socket, `discord-ipc-N` in `$XDG_RUNTIME_DIR`,
`$TMPDIR` or `/tmp` on Linux and macOS, `\\?\pipe\discord-ipc-N` on Windows. It
sends a handshake with a Discord application client ID, then `SET_ACTIVITY`
frames (an opcode, a length and a JSON body). No bot and no OAuth flow are
needed for local presence. The client ID comes from a free Discord application
whose art assets supply the icons.

What already exists: the community extension "Discord Presence"
([xhyrom/zed-discord-presence](https://github.com/xhyrom/zed-discord-presence),
GPL-3.0, 0.2.4, about 96,000 downloads on zed.dev). It is an LSP-based
workaround: the extension starts a language server binary that writes to the
Discord socket. It can show file name and line, workspace, language, git
branch and file size, goes idle after a timeout, and has per-workspace
blacklist/whitelist rules and per-language overrides.

- **Step 1, nothing to build.** V-Agent's extension store asks
  `api.zed.dev/extensions` (`build_zed_api_url` in
  `crates/extension_host/src/extension_host.rs`), so that extension should be
  installable from the Extensions page. Not tested in V-Agent yet. To do:
  install it, confirm presence appears, document it in `docs/src/`, and add it
  to the curated extension list from "Niche languages" above. By default the
  presence is the extension's own Discord application, so it reads "Zed". The
  extension's README documents `application_id`, `base_icons_url` and the
  text/image fields under `lsp.discord_presence.initialization_options`, so
  pointing `application_id` at a Discord application named "V-Agent" rebrands
  it with no code. The one thing that needs the owner is creating that
  application in Discord's developer portal. Not tested in V-Agent.
- **Step 2, optional first-party.** A small crate that speaks the IPC protocol
  with a V-Agent Discord application ID, so presence says "V-Agent". Needs the
  owner to register that application and upload art, a `discord_presence`
  setting that is off by default, per-field switches (file name, workspace,
  branch), and a Windows named-pipe path next to the Unix socket one. Whether
  sandboxed Discord installs (Flatpak, Snap) expose a socket at the standard
  paths is not checked. If code is taken from the extension rather than
  rewritten, check its exact license first (GPL-3.0 against V-Agent's
  GPL-3.0-or-later).

Constraint: V-Agent's pitch is zero telemetry. Presence tells Discord, and the
user's friends, what they are working on. It has to be opt-in, say what it
shares, and let the user hide the file name and workspace. The IPC route means
V-Agent itself makes no network request; the Discord client does.

## The harness, not the model (core thesis)

Small local models are not the bottleneck — the tooling around them is. The
whole tool-use problem in 1.0 was fixed with ~59 tokens of prompt, not a new
model. The differentiator is a **better harness around the same small model**,
with no telemetry. Concrete work, by impact:

1. **Robust `edit_file`.** When `old_text` matches multiple locations (e.g. a
   file with many identical lines), fall back to line/fuzzy matching, ask the
   model for more context, or suggest `write_file`. This is the exact failure
   small models hit today.
2. **Automatic tool-call retry.** On a failed call, feed the short error back
   and let the model correct — small models usually fix it on the second try.
3. **Curated, smaller toolset** for small models — 23 tools confuses them.
4. **Grammar-constrained decoding** for tool calls (Ollama supports it) so calls
   are always well-formed.
5. **Prefer `write_file`** (whole-file rewrite) over surgical `edit_file` for
   small models on small files — more reliable.

Fine-tuning model *weights* is explicitly out of scope: the leverage is in the
harness code, not new weights.

## Local AI: llama.cpp — already a first-party provider, corrected entry

**This section previously claimed V-Agent had no first-party llama.cpp
integration and proposed building one from scratch. That was wrong** — found
while debugging a user's config on this machine: `crates/language_models/src/
provider/llama_cpp.rs` (2100+ lines) is a dedicated provider, documented at
`docs/src/ai/use-a-local-model.md`, that was missed before writing the
original version of this section. Correcting rather than leaving it, per this
file's own standard of tracking real state.

What already exists, confirmed by reading the provider source and the docs,
not assumed:

- A native `"llama.cpp"` settings key (`language_models.llama.cpp` —
  literal dot, not the generic `openai_compatible` map), with `api_url` and
  an `auto_discover` flag that **defaults to true**.
- Router-mode **auto-discovery via the server's `/models/sse` stream**:
  models loading/unloading in `llama-server`'s router mode are picked up
  live, with context length and tool/vision capabilities refined once each
  model actually loads. No hand-written `available_models` list needed
  unless `auto_discover` is turned off.
- `available_models` still exists as a manual override path for
  non-router setups or pinned capabilities, matching the shape the previous
  version of this section proposed building.

So the real gap is smaller than previously written:

1. **Server-side setup is still all manual** — GPU backend detection, VRAM-
   aware `-ngl`, KV cache quantization, and enabling MTP
   (`--spec-type draft-mtp`) for GGUFs that carry `nextn_predict_layers`
   tensors are all `llama-server`-side configuration with no V-Agent
   involvement, and rightly so — this is inference-server tuning, not editor
   scope. A `script/setup-local-llama`-style helper (detect backend, generate
   a router config) is still a real, unclaimed idea, just not a V-Agent
   *feature* — more a companion script or a doc walkthrough.
2. **MTP is invisible in the UI.** The provider's auto-discovery reads
   context/tool/vision capabilities from the server but has no concept of
   speculative decoding — a model picker showing "speculative decoding
   active" would need the server to expose that (llama-server's `/props` or
   model listing does not currently carry it either, so this starts
   upstream, not in V-Agent).
3. Managing the `llama-server` process lifecycle from inside V-Agent
   (start/stop, a "Local Models" panel) remains out of scope — no proof the
   existing auto-discovery isn't sufficient.

## Distro package managers — the honest state

**`pacman -S v-agent` / `apt install v-agent` from official repos: not without
distro adoption.**

- **Arch official (core/extra):** requires an Arch Package Maintainer to adopt
  it. The AUR is the community path *around* that; refusing AUR leaves only
  official adoption, which does not happen for a young fork. The AUR PKGBUILD
  is written and lives in `packaging/arch/PKGBUILD-bin`; only publishing is
  left.
- **Debian/Ubuntu:** needs a Debian Maintainer + review + the NEW queue
  (months to years).

What IS achievable without adoption:

- **A self-hosted package repository** you sign and host: users add it once,
  then `pacman -S` / `apt install` work. This is real infrastructure (hosting +
  GPG signing + a `repo-add` / `dpkg-scanpackages` pipeline).
- **Direct install packages** (already the plan): `.pkg.tar.zst` (`pacman -U`),
  `.deb` (`dpkg -i` / `apt install ./file.deb`), `.rpm` (`dnf install ./file.rpm`,
  added in 1.1.0), `.AppImage`, attached to the GitHub release. No repo, no AUR.

Recommended order: ship the direct packages now (done in the release workflow);
consider a self-hosted repo later if demand warrants the hosting cost.

## FreeBSD & Arch Linux packaging

### Arch — done in 1.0.1

`packaging/arch/` holds two maintained PKGBUILDs:

- `PKGBUILD-bin` — the AUR package (`v-agent-bin`), installing the prebuilt
  binary from the GitHub release. This is the one to publish to the AUR.
- `PKGBUILD` — from-source build for people who prefer compiling.

Both declare a real `depends=()` mirroring the official Arch `zed` package.
The release workflow's `.pkg.tar.zst` previously shipped with **no** `depends`
at all, so it installed but the binary could not start on a clean system; it
now carries the same set and derives `pkgver` from `script/get-crate-version`
instead of a hardcoded literal.

Remaining: publish `v-agent-bin` to the AUR (needs an AUR account and an SSH
key; `updpkgsums` + `makepkg --printsrcinfo > .SRCINFO` before the first push).
`sha256sums` are `SKIP` until then — the AUR expects real checksums for a
versioned release.

### FreeBSD — build job added in 1.0.1, one compile error fixed in 1.1.0

`build-freebsd` in the release workflow builds inside a FreeBSD 14.2 VM via
`vmactions/freebsd-vm` (GitHub has no native FreeBSD runner) and reuses
upstream's own `script/freebsd` for `pkg` dependencies rather than duplicating
a package list that would drift.

The job is `continue-on-error` and the release gates on `needs.build` only, so
a FreeBSD failure cannot hold back a release.

It has now run against a real tag (v1.0.2) and failed, in gpui:
`error[E0425]: cannot find type PlatformScreenCaptureFrame in this scope`. The
`scap_screen_capture` module was gated on windows/linux/freebsd while the type
alias it depends on listed only windows and linux, so the module compiled on
FreeBSD against a type that did not exist there. Fixed in 1.1.0.

Whether the build now completes is still unverified — the fix addresses the one
error the log showed, and a target upstream does not test may have more behind
it.

Remaining:

- Confirm the 1.1.0 run gets further, and drop `continue-on-error` once it is
  reliably green.
- Package as a native `.pkg` rather than only a portable `.tar.gz`.
- `script/bundle-freebsd` still only builds `remote_server`; most of it is
  commented out. Either finish it or delete it in favour of the CI job.

Status on 2026-10-11: the FreeBSD job has failed in every release and test run
so far, and the release workflow tolerates that (the other platforms still
publish). Two layers are now understood and fixed in `release.yml`'s prepare
step, each confirmed by a probe workflow in the same FreeBSD 14.2 VM rather
than guessed: `script/freebsd` has no `fontconfig`, and fontconfig's `freetype2`
needs a `bzip2` pkg-config module that FreeBSD does not ship (the base system
has the library, and the `bzip2` package adds no `.pc`), so a four-line stub
`bzip2.pc` is written. With both, `pkg-config fontconfig` resolves and a program
compiled against it links and runs.

The build then gets about 30 minutes in and stops on real compile errors in
`crates/gpui_linux` (5 errors in the `v1.2.1` release run): `gpui` exports
`PriorityQueueReceiver` and `PriorityQueueSender` only for
`any(windows, linux, wasm)` (`crates/gpui/src/gpui.rs`, the line above
`pub use queue::...`) and gates `layer_shell` to `all(target_os = "linux",
feature = "wayland")` (`crates/gpui/src/platform.rs`), while `gpui_linux`, which
Cargo also builds for FreeBSD, imports them unconditionally
(`src/linux/dispatcher.rs` line 11, and the `layer_shell` and `WindowKind::LayerShell`
uses). The same gating is in upstream `v1.16.3` and `v1.17.2`, so this is
upstream Zed not compiling for FreeBSD, not something the fork broke. The likely
fix is adding `target_os = "freebsd"` to those `cfg`s in `gpui`; how many more
errors sit behind these five is unknown, since rustc stops at the first failing
crate, and each CI attempt costs about 45 minutes. Not started. Worth doing only
if FreeBSD users matter: the Linux and Windows releases do not depend on it.

### Void Linux: packaged, Vulkan confirmed

Steps 1, 2, 4 and 5 of the previous plan are done; step 3 (upstream inclusion
in `void-packages`) is the only one left, and it is an adoption problem rather
than a technical one.

**Vulkan is confirmed working** on a real glibc-Void install (the missing half
of the earlier check, which had only verified glibc 2.41). OBSERVED on Void
6.18.50_1, NVIDIA RTX 3050 Mobile, driver 595.91.07: the release binary
enumerated the GPU through the Vulkan backend and reached
`[workspace] Rendered first frame`, reporting
`GpuSpecs { is_software_emulated: false, device_name: "NVIDIA GeForce RTX 3050
Laptop GPU", driver_name: "NVIDIA" }`. `ldd` on the release binary resolves
every `NEEDED` entry on a stock Void install with no extra packages.

**The glibc floor in this repository is wrong.** README.md, docs/src/linux.md
and docs/src/installation.md all state glibc >= 2.31, inherited from upstream
Zed. MEASURED on the v1.1.1 release binary (sha256 verified against the release
asset): `objdump -T` reports non-weak `__libc_start_main@GLIBC_2.34` and
`hypot@GLIBC_2.35`, so it cannot start below 2.35. The release workflow builds
on `ubuntu-22.04`, which ships glibc 2.35, so the floor tracks the runner.
Upstream's 2.31 may well be correct for upstream's own binaries; it is not
correct for ours. Only the Void package and its docs were corrected here,
because the repository-wide fix is a decision rather than an edit: either
restate the requirement as 2.35 everywhere, or move the Linux build to an older
runner or a sysroot so 2.31 becomes true again. Ubuntu 20.04 runners are
retired, so the second option means a container or `cargo-zigbuild`.

Two things worth recording from that check:

- **CUDA being broken is not evidence Vulkan is.** On the same machine
  `cuInit(0)` returns 999 through `libcuda.so.1`, and Vulkan works anyway.
  They are separate driver entry points, and V-Agent uses only Vulkan.
- **`mesa` installs no Vulkan ICD on Void.** The drivers are separate
  packages (`mesa-vulkan-radeon`, `mesa-vulkan-intel`, `mesa-vulkan-nouveau`,
  `mesa-vulkan-lavapipe`) and there is no `vulkan-driver` virtual package to
  depend on, unlike Arch. On the machine tested only `nvidia_icd.json` was
  present, so the integrated Radeon was visible to wgpu through the GL backend
  only. A Void package therefore cannot guarantee a working GPU by its
  dependencies alone; the driver has to be named in the docs and release
  notes instead, and it is.

Two packaging paths now exist, deliberately:

- `packaging/void/template`, an `xbps-src` template (`v-agent-bin`), mirroring
  `packaging/arch/PKGBUILD-bin`. This is the one to submit to `void-packages`.
  xbps-src derives the library dependencies from the binary's `NEEDED` entries
  against `common/shlibs`, so they cannot drift; only the dlopened ones
  (`vulkan-loader`, `wayland`, `libglvnd`, `fontconfig`) and `git` are declared
  by hand. VERIFIED by building it: `./xbps-src pkg v-agent-bin` produced
  `v-agent-bin-1.1.1_1.x86_64.xbps` (405 MB, 2284 MB installed) with the
  expected three files and fourteen runtime dependencies, no lint warnings.
  `xbps-src binary-bootstrap` needs no root.
- A `Package Linux (Void .xbps)` step in the release workflow, building the
  same package with `xbps-create` in `ghcr.io/void-linux/void-glibc-full`.
  It hand-lists dependencies because `xbps-create` does no ELF scanning (that
  is an xbps-src hook), the same trade the Arch and `.deb` steps already make.
  Bootstrapping xbps-src in CI just to re-wrap an already-built binary is not
  worth the minutes.

Notes for whoever touches this next:

- **Do not rename the `.xbps` release asset.** xbps resolves a package file as
  `<pkgver>.<arch>.xbps` from the repository index; renaming it to
  `V-Agent-x86_64.xbps` for consistency with the other assets makes
  `xbps-install` fail with `failed to checksum: No such file or directory`.
  OBSERVED locally, which is why the asset keeps xbps-create's own filename.
- Installing needs the directory indexed first (`xbps-rindex -a`); xbps has no
  `pacman -U` equivalent.
- The ROADMAP previously named `voidlinux/voidlinux` on Docker Hub as the CI
  image. The official images are now under `ghcr.io/void-linux/`
  (`void-glibc-full`, `void-glibc`); the workflow uses the former.
- `script/linux` already had a Void branch, inherited from upstream. All
  twenty-one package names in it still resolve against current Void repos
  (checked with `xbps-query -R`). It installs `vulkan-loader` but no ICD, so
  a from-source build still needs the driver package installed separately.
- musl is still unsupported and untested, for the reason recorded before: the
  prebuilt binary is glibc-linked, and only `remote_server` has ever been
  built against `x86_64-unknown-linux-musl`.
- Installed size is 2.3 GB against a 405 MB download, because the release
  binary ships unstripped (`debug = "limited"` in `[profile.release]`, and the
  workflow deliberately does not strip, matching Arch's `!strip`). That is a
  release-profile question, not a packaging one, but it is a lot to ask of a
  distro package and is worth revisiting.

Docs live in `docs/src/development/voidlinux.md`, linked from `SUMMARY.md`.

Remaining: submit `v-agent-bin` to `void-packages`, which needs Void maintainer
review. The same adoption problem applies to Arch official and Debian, and the
same fallback applies: a self-hosted xbps repository users add once.

### Fedora/RHEL — `.rpm` added in 1.1.0

Built in a `fedora:latest` container (the runner is Ubuntu and has no
`rpmbuild`), matching how the Arch package is produced. `Requires:` are left to
rpmbuild's own ELF scan rather than hand-listed, so they cannot drift from the
binary's actual linkage. The `dist` tag is blanked because a single prebuilt
binary ships for every Fedora version.

Remaining: verify against a real Fedora install — the binary is built on
Ubuntu 22.04, so the generated glibc/soname requires must resolve on Fedora,
which has not been tested on a real system yet.

## Upstream sync: synced to v1.28.1 (2026-12-07; v1.16.3 was 2026-10-10)

Synced to `v1.16.2` (`a5faebb646a0`, see `CREDITS.md`), up from `v1.16.1`
(`eb8e1c8b5502`), one stable tag at a time per this file's convention, using
`git merge-tree --merge-base=eb8e1c8b5502...` with the recorded base rather
than git's auto-detected ancestor.

Eight upstream commits, twenty files. The one that matters is a **security
fix**: Wasmtime WASI updated to close a filesystem sandbox escape
([zed-industries/zed#63140](https://github.com/zed-industries/zed/pull/63140)),
which is the extension sandbox, so it applies to this fork unchanged. VERIFIED
in the merged tree: `wasmtime` moves 36.0.12 to 36.0.14 in `Cargo.lock`, and
both `crates/extension_host/src/wasm_host/wit/since_v0_*.rs` files came through
byte-identical to upstream. Also in the range: a Flatpak launcher argument
ordering fix in `crates/cli`, GitHub Enterprise data residency support in
`crates/copilot_chat`, and an extension-host fix restoring project LSP settings
for older extension API versions.

`crates/agent/src/templates/system_prompt.hbs` came through byte-identical
(sha256 `6633bf18...` before and after). Upstream did not touch
`crates/agent/src/templates/` at all in this range.

Five conflicts, all in the two categories the previous sync already recorded:

- `Cargo.lock`, `crates/zed/Cargo.toml`: kept this fork's version number over
  upstream's.
- `docs/src/extensions/publishing/{overview,prerequisites,publishing-guide}.md`:
  kept the V-Agent rebrand, took upstream's content. The warning in the
  previous sync entry paid off. Upstream rewrote `prerequisites.md` almost
  completely (a flat bullet list became per-extension-type sections), so the
  fork's rebrand of the old text had nothing to attach to and was re-applied by
  hand to the new prose. Upstream also renamed "Extension Gallery" to
  "Extension Registry"; that rename was taken, which incidentally makes
  `overview.md` consistent with the sibling pages that already said Registry.

Two new upstream pages, `publishing/faq.md` and
`publishing/updating-and-maintenance.md`, were deliberately left unbranded.
Neither mentions the editor at all; their only "Zed" references are to Zed
Industries staff and to the `zed-industries/extensions` repository, which this
fork already keeps literal elsewhere in the same directory.

A rebrand audit across all twenty changed files found no file that lost
coverage. The only file whose count moved is `prerequisites.md`, from 6 to 8,
because upstream's new text has more API references to rebrand. Separately,
every file the fork had never modified came out byte-identical to `v1.16.2`,
and every file that differs from upstream is one the fork had already forked.

**Build-verified.** `cargo check --workspace --all-targets` passes:
`CARGO_EXIT=0`, 0 errors, 10 warnings, on cargo 1.97.1 (the toolchain
`rust-toolchain.toml` pins). `cargo fetch --locked` also exits 0, so the merged
`Cargo.lock` needs no regeneration.

All 10 warnings are pre-existing and untouched by this sync (neither file
appears in `git diff --name-only main`). They are worth noting because they are
Task 4b material rather than noise: five in `crates/title_bar/src/title_bar.rs`
are dead sign-in state left behind by commit f588b55, which removed the
"sign in to try Pro" upsell but not the variables and struct fields that fed
it (`is_signing_in`, `is_signed_out_or_auth_error`, and the never-read
`show_sign_in` / `show_user_menu` fields). The other is an unused `dest` in
`crates/zed/src/vagent_hackatime.rs`. The compiler is pointing straight at the
next chunk of the dead-feature cleanup.

Cleared on 2026-10-10: the unused imports and variables are gone, the two
never-read fields are removed from `TitleBarSettings`, and so are the "Show Sign
In" and "Show User Menu" toggles in the Settings UI, which did nothing. The keys
`title_bar.show_sign_in` and `title_bar.show_user_menu` are still accepted in
`settings.json` (the settings schema is unchanged), so no user's file breaks.
`cargo check` on `title_bar`, `settings_ui` and `zed` with all targets gives 0
warnings; the Windows-only branch of `launch_cli_install` was moved inside its
`cfg(windows)` block and is not compiled on Linux, so the Windows CI build is
its check.

`docs/src/SUMMARY.md` merged cleanly here, but note it is also touched by the
Void packaging branch; merging both will conflict there trivially.

Remaining: build-verify, then target `v1.16.3` and whatever `v1.17.x` stable
tag exists when picked up. Re-check `system_prompt.hbs` every time.

### v1.16.3 (2026-10-10)

Synced one stable tag further, from `v1.16.2` (`a5faebb646a0`) to `v1.16.3`
(`03e2e21e3094`): two upstream commits, three files. The one code change is a
crash fix in the Git panel, selecting the first entry when a section is
collapsed (`crates/git_ui/src/git_panel.rs`, with a new test). The fork had never
modified that file, so it is byte-identical to `v1.16.3` after the sync. The
other two files are the version in `Cargo.lock` and `crates/zed/Cargo.toml`;
the fork's version number was kept. `crates/agent/src/templates/` is untouched
upstream in this range.

Assessed but not taken, `v1.17.2` (118 upstream commits, 305 files). A dry-run
`git merge-tree --merge-base=a5faebb646a0` gives 13 conflicted files: the two
version files; `Cargo.toml`; `crates/google_ai/src/{completion,google_ai}.rs`,
`crates/open_router/src/open_router.rs` and `crates/auto_update_helper/src/updater.rs`,
which the fork changed; `docs/src/migrate/webstorm.md`, a rebrand; and five
`.github/workflows/*.yml` files that the fork deleted and upstream edited
(keep the deletion). Upstream did not touch `crates/agent/src/templates/`
between `v1.16.2` and `v1.17.2`, and a subject search of that range finds only
the Wasmtime sandbox fix the fork already has. That search is not a security
review. Taking `v1.17.2` needs those conflicts resolved by hand and a full
`cargo check --workspace --all-targets` plus tests; not started.

### v1.28.1 (2026-12-07)

Synced from `v1.16.3` (`03e2e21e3094`) to `v1.28.1` (`e8bc16acee5a`) in one
step, breaking the one-tag-at-a-time convention: 1238 upstream commits, 1724
files. The fork was eleven minor releases behind, and walking every tag would
have repeated most conflicts once per tag. The merge is a three-way
`git merge-tree --merge-base=03e2e21e3094` (a plain `git merge` failed on a
lazy blob fetch in this blob-filtered clone), so there is no merge commit.

83 files conflicted (41 docs pages, 42 others). All 81 files the fork had
deleted stay deleted (71 of them still exist upstream), and four new
upstream workflows (`community_pr_cleanup`, `maintainer_edits_nudge`,
`welcome_first_contribution`, `wezel`, plus `.wezel/`'s experiment file) were
left out because they would run on this repository's GitHub. Resolution:

- Code and settings (42 files): each file was resolved against `git diff v1.16.3 HEAD`
  (fork intent) and the upstream log for that file, then every resolution was
  re-read as a diff against `v1.28.1`. Every remaining deviation from upstream
  is a fork change: the rebrand, removed Zed account / plan / trial / telemetry
  UI (`agent_panel.rs`, `page_data.rs`, `ai_onboarding`), DCR-only MCP OAuth
  (`context_server/src/oauth.rs`, now with upstream's new `scope` field), the
  413 per-minute-quota handling re-applied on top of upstream's new
  `ProviderErrorCategory` (`language_model_core.rs`, with a test), `/model`
  `/effort` `/clear` and thinking-block timing (`thread_view.rs`,
  `entry_view_state.rs`), the FreeBSD `scap` cfg (`gpui/src/platform.rs`), and
  the Gemini thinking-level fixes (`google_ai`).
- Upstream moved extension suggestions into a new `crates/extension_suggest`
  crate and deleted `crates/extensions_ui/src/extension_suggest.rs`. The fork's
  entries (assembly, devicetree, kconfig, linkerscript, pioasm, platformio) and
  its two test assertions were ported to the new crate.
- `assets/settings/default.json`: parses as JSONC with no duplicate keys;
  pyright-first Python servers, telemetry off, `auto_update: false`,
  `format_on_save: "off"`, agent dock right, and the Lean profile all survived.
- Docs (41 pages): 27 were resolved per page against the fork's rebrand and
  then checked for missed rebrands and truncation. The other 14 were merged as
  `rebrand(base)`, the fork's page, `rebrand(v1.28.1)`, so only real conflicts
  remained (8 hunks, resolved by hand: fork's install and uninstall text in
  `linux.md`, Pyrefly added under pyright-first in `python.md`, upstream's
  tables in `migrate/`, the sign-in and user-menu keys dropped from
  `visual-customization.md`).

Checks: no file the fork never touched differs from `v1.28.1` except the items
above. `crates/agent/src/templates/system_prompt.hbs` is the fork's
(sha256 `6633bf18...`); upstream did not change it in this range. Wasmtime is
48.0.7, same as upstream. The Stable extension API range is unchanged at
0.0.1 to 0.7.0.

**Build-verified**: `cargo check --workspace --all-targets` exits 0 with 0
warnings, on the toolchain `rust-toolchain.toml` now pins (1.98.1).
**Tested**: `cargo test --no-fail-fast` on the crates with hand-resolved
conflicts (`context_server`, `language_model_core`, `extension_suggest`,
`google_ai`, `open_router`, `settings`, `settings_content`,
`auto_update_helper`): 316 passed, 1 ignored. That needed one fix:
`test_settings_store_basic` still expected `auto_update: true` and had been
failing since `bbf1eced6e` turned the default off (fixed in the follow-up
commit). Not run: the other crates' tests, clippy, a release build, launching
the app.

Upstream `.rules` now carries a "HARD RULE" telling agents to prepend a
review banner to `README.md` whenever source files change (upstream commits
`9b5b58607b`, `2890c340e0`). It came in with this sync and is kept: the
banner was added to `README.md` after the sync commit, and stays until a human
has reviewed the branch and removes it by hand.

Next: upstream stable is `v1.31.0`.

## Other tracked items (not blocking use)

- macOS builds in the release workflow (needs a Mac runner + signing).
- Richer installer polish and code signing (removes the SmartScreen warning).
- Settings migration for users coming from Zed. The directory rename itself is
  already done — `config_dir()` in `crates/paths` resolves to `%APPDATA%\V-Agent`
  and `~/.config/v-agent`, so a Zed user's existing settings are simply not
  picked up rather than being converted.
- `uvx` guidance for Python-based MCP servers.
- `/model` listing configured external agents (Claude/Codex ACP) alongside
  local and BYO-key models.
