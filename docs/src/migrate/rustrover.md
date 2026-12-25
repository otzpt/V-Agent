---
title: How to Migrate from RustRover to Codebreu
description: "Guide for migrating from RustRover to Codebreu, including settings and keybindings."
---

# How to Migrate from RustRover to Codebreu

This guide covers keybindings, settings, and the differences you'll encounter as a Rust developer switching from RustRover.

## Install Codebreu

Codebreu is available on Linux and Windows (macOS builds aren't published yet — see [Installation](../installation.md)).

For Arch-based distros:

```sh
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x86_64.pkg.tar.zst
sudo pacman -U Codebreu-x86_64.pkg.tar.zst
```

For Debian-based distros:

```sh
curl -LO https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-amd64.deb
sudo apt install ./Codebreu-amd64.deb
```

For Windows, download the `.msi` installer:

```powershell
irm https://github.com/otzpt/Codebreu/releases/latest/download/Codebreu-x64.msi -OutFile Codebreu.msi
msiexec /i Codebreu.msi
```

See [Installation](../installation.md) for the AppImage and portable tarball/`.zip` options too.

After installation, you can launch Codebreu from your Start menu (Windows) or directly from the terminal using:
`codebreu .`
This opens the current directory in Codebreu.

## Set Up the JetBrains Keymap

If you're coming from RustRover, the fastest way to feel at home is to use the JetBrains keymap. During onboarding, you can select it as your base keymap. If you missed that step, you can change it anytime:

1. Open Settings with `Cmd+,` (macOS) or `Ctrl+,` (Linux/Windows)
2. Search for `Base Keymap`
3. Select `JetBrains`

This maps familiar shortcuts like `Shift Shift` for Search Everywhere, `Cmd+O` for Go to Class, and `Cmd+Shift+A` for Find Action.

In editors, the JetBrains keymap also makes `Alt+Left` / `Alt+Right` and `Shift+Alt+Left` / `Shift+Alt+Right` move and select by subword, so identifiers like `camelCase` and `snake_case` behave like RustRover's CamelHumps navigation.

## Set Up Editor Preferences

You can configure most settings in the Settings Editor ({#kb zed::OpenSettings}). For advanced settings, run {#action zed::OpenSettingsFile} from the Command Palette to edit your settings file directly.

Settings RustRover users typically configure first:

| Codebreu Setting         | What it does                                                                    |
| ----------------------- | ------------------------------------------------------------------------------- |
| `format_on_save`        | Auto-format when saving. Set to `"on"` to enable (uses rustfmt by default).     |
| `soft_wrap`             | Wrap long lines. Options: `"none"`, `"editor_width"`, `"preferred_line_length"` |
| `preferred_line_length` | Column width for wrapping and rulers. Rust convention is 100.                   |
| `inlay_hints`           | Show type hints, parameter names, and chaining hints inline.                    |
| `relative_line_numbers` | Useful if you're coming from IdeaVim.                                           |

Codebreu also supports per-project settings. Create a `.zed/settings.json` file in your project root to override global settings for that project.

> **Tip:** If you're joining an existing project, check `format_on_save` before making your first commit. Otherwise you might accidentally reformat an entire file when you only meant to change one line.

## Open or Create a Project

After setup, press `Cmd+Shift+O` (with JetBrains keymap) to open a folder. This becomes your workspace in Codebreu.

To start a new project, use Cargo from the terminal:

```sh
cargo new my_project
cd my_project
zed .
```

Or for a library:

```sh
cargo new --lib my_library
```

You can also launch Codebreu from the terminal inside any existing Cargo project with:
`codebreu .`

Once inside a project:

- Use `Cmd+Shift+O` or `Cmd+E` to jump between files quickly (like RustRover's "Recent Files")
- Use `Cmd+Shift+A` or `Shift Shift` to open the Command Palette (like RustRover's "Search Everywhere")
- Use `Cmd+O` to search for symbols (like RustRover's "Go to Symbol")

Open buffers appear as tabs across the top. The Project Panel shows your file tree and Git status. Toggle it with `Cmd+1` (just like RustRover's Project tool window).

## Differences in Keybindings

If you chose the JetBrains keymap during onboarding, most of your shortcuts should already feel familiar. Here's a quick reference for how Codebreu compares to RustRover.

### Common Shared Keybindings

| Action                        | Shortcut                   |
| ----------------------------- | -------------------------- |
| Search Everywhere             | `Shift Shift`              |
| Find Action / Command Palette | `Cmd + Shift + A`          |
| Go to File                    | `Cmd + Shift + O`          |
| Go to Symbol                  | `Cmd + O`                  |
| Recent Files                  | `Cmd + E`                  |
| Go to Definition              | `Cmd + B`                  |
| Find Usages                   | `Alt + F7`                 |
| Rename Symbol                 | `Shift + F6`               |
| Reformat Code                 | `Cmd + Alt + L`            |
| Toggle Project Panel          | `Cmd + 1`                  |
| Toggle Terminal               | `Alt + F12`                |
| Duplicate Line                | `Cmd + D`                  |
| Delete Line                   | `Cmd + Backspace`          |
| Move Line Up/Down             | `Shift + Alt + Up/Down`    |
| Expand/Shrink Selection       | `Alt + Up/Down`            |
| Move by subword               | `Alt + Left/Right`         |
| Select by subword             | `Shift + Alt + Left/Right` |
| Comment Line                  | `Cmd + /`                  |
| Go Back / Forward             | `Cmd + [` / `Cmd + ]`      |
| Toggle Breakpoint             | `Ctrl + F8`                |

### Different Keybindings (RustRover → Codebreu)

| Action                 | RustRover   | Codebreu (JetBrains keymap) |
| ---------------------- | ----------- | -------------------------- |
| File Structure         | `Cmd + F12` | `Cmd + F12` (outline)      |
| Navigate to Next Error | `F2`        | `F2`                       |
| Run                    | `Ctrl + R`  | `Ctrl + Alt + R` (tasks)   |
| Debug                  | `Ctrl + D`  | `Alt + Shift + F9`         |
| Stop                   | `Cmd + F2`  | `Ctrl + F2`                |
| Expand Macro           | `Alt+Enter` | `Cmd + Shift + M`          |

### Unique to Codebreu

| Action            | Shortcut                   | Notes                          |
| ----------------- | -------------------------- | ------------------------------ |
| Toggle Right Dock | `Cmd + R`                  | Agent panel, notifications     |
| Split Panes       | `Cmd + K`, then arrow keys | Create splits in any direction |

### How to Customize Keybindings

- Open the Command Palette (`Cmd+Shift+A` or `Shift Shift`)
- Run {#action zed::OpenKeymap}

This opens a list of all available bindings. You can override individual shortcuts or remove conflicts.

Codebreu also supports key sequences (multi-key shortcuts).

## Differences in User Interfaces

### Different Analysis Engines

RustRover uses its own proprietary code analysis engine for Rust intelligence. Codebreu uses rust-analyzer via the Language Server Protocol (LSP).

What this means for you:

- **Completions, go-to-definition, find usages, type inference** — All available in Codebreu via rust-analyzer
- **Macro expansion** — Available in both (use `Cmd+Shift+M` in Codebreu)
- **Inlay hints** — Both support type hints, parameter hints, and chaining hints

Where you might notice differences:

- Some refactorings available in RustRover may not have rust-analyzer equivalents
- RustRover-specific inspections (beyond Clippy) won't exist in Codebreu
- rust-analyzer is configured via JSON in Codebreu, not through a GUI

**How to adapt:**

- Use `Alt+Enter` for available code actions—rust-analyzer provides many
- Configure rust-analyzer settings in `.zed/settings.json` for project-specific needs
- Run `cargo clippy` for linting (it integrates with rust-analyzer diagnostics)

### Project Configuration

Both editors store per-project configuration in a hidden folder. RustRover uses `.idea` (with XML files), Codebreu uses `.zed` (with JSON files).

**Run configurations don't transfer.** RustRover stores run/debug configurations in `.idea`. These have no automatic migration path. You'll recreate them as Codebreu [tasks](../tasks.md) in `.zed/tasks.json` and debug configurations in `.zed/debug.json`.

**No Cargo tool window.** RustRover provides a visual tree of your workspace members, targets, features, and dependencies. Codebreu doesn't have this. You work with `Cargo.toml` and the Cargo CLI directly.

**Toolchain management is external.** RustRover lets you select and switch toolchains in its settings UI. In Codebreu, you manage toolchains through `rustup`.

**Configuration is opt-in.** RustRover auto-generates `.idea` when you open a project. Codebreu doesn't generate anything. You create `.zed/settings.json`, `tasks.json`, and `debug.json` as needed.

**How to adapt:**

- Create a `.zed/settings.json` in your project root for project-specific settings
- Define common commands in `tasks.json` (open via Command Palette: {#action zed::OpenTasks}):

```json
[
  {
    "label": "cargo run",
    "command": "cargo run"
  },
  {
    "label": "cargo build",
    "command": "cargo build"
  },
  {
    "label": "cargo test",
    "command": "cargo test"
  },
  {
    "label": "cargo clippy",
    "command": "cargo clippy"
  },
  {
    "label": "cargo run --release",
    "command": "cargo run --release"
  }
]
```

- Use `Ctrl+Alt+R` to run tasks quickly
- Lean on your terminal (`Alt+F12`) for anything tasks don't cover

### No Cargo Integration UI

RustRover's Cargo tool window provides visual access to your project's targets, dependencies, and common Cargo commands. You can run builds, tests, and benchmarks with a click.

Codebreu doesn't have a Cargo GUI. You work with Cargo through:

- **Terminal** — Run any Cargo command directly
- **Tasks** — Define shortcuts for common commands
- **Gutter icons** — Run tests and binaries with clickable icons

**How to adapt:**

- Get comfortable with Cargo CLI commands: `cargo build`, `cargo run`, `cargo test`, `cargo clippy`, `cargo doc`
- Use tasks for commands you run frequently
- For dependency management, edit `Cargo.toml` directly (rust-analyzer provides completions for crate names and versions)

### Tool Windows vs. Docks

RustRover organizes auxiliary views into numbered tool windows (Project = 1, Cargo = Alt+1, Terminal = Alt+F12, etc.). Codebreu uses a similar concept called "docks":

| RustRover Tool Window | Codebreu Equivalent | Shortcut (JetBrains keymap) |
| --------------------- | ------------------ | --------------------------- |
| Project (1)           | Project Panel      | `Cmd + 1`                   |
| Git (9 or Cmd+0)      | Git Panel          | `Cmd + 0`                   |
| Terminal (Alt+F12)    | Terminal Panel     | `Alt + F12`                 |
| Structure (7)         | Outline Panel      | `Cmd + 7`                   |
| Problems (6)          | Diagnostics        | `Cmd + 6`                   |
| Debug (5)             | Debug Panel        | `Cmd + 5`                   |

Codebreu has three dock positions: left, bottom, and right. Panels can be moved between docks by dragging or through settings.

Note that there's no dedicated Cargo tool window in Codebreu. Use the terminal or define tasks for your common Cargo commands.

### Debugging

Both RustRover and Codebreu offer integrated debugging for Rust, but using different backends:

- RustRover uses its own debugger integration
- Codebreu uses **CodeLLDB** (the same debug adapter popular in VS Code)

To debug Rust code in Codebreu:

- Set breakpoints with `Ctrl+F8`
- Start debugging with `Alt+Shift+F9` or press `F4` and select a debug target
- Step through code with `F7` (step into), `F8` (step over), `Shift+F8` (step out)
- Continue execution with `F9`

Codebreu can automatically detect debuggable targets in your Cargo project. Press `F4` to see available options.

For more control, create a `.zed/debug.json` file:

```json
[
  {
    "label": "Debug Binary",
    "adapter": "CodeLLDB",
    "request": "launch",
    "program": "${workspaceFolder}/target/debug/my_project"
  },
  {
    "label": "Debug Tests",
    "adapter": "CodeLLDB",
    "request": "launch",
    "cargo": {
      "args": ["test", "--no-run"],
      "filter": {
        "kind": "test"
      }
    }
  },
  {
    "label": "Debug with Arguments",
    "adapter": "CodeLLDB",
    "request": "launch",
    "program": "${workspaceFolder}/target/debug/my_project",
    "args": ["--config", "dev.toml"]
  }
]
```

### Running Tests

RustRover has a dedicated test runner with a visual interface showing pass/fail status for each test. Codebreu provides test running through:

- **Gutter icons** — Click the play button next to `#[test]` functions or test modules
- **Tasks** — Define `cargo test` commands in `tasks.json`
- **Terminal** — Run `cargo test` directly

The test output appears in the terminal panel. For more detailed output, use:

- `cargo test -- --nocapture` to see println! output
- `cargo test -- --test-threads=1` for sequential test execution
- `cargo test specific_test_name` to run a single test

### Extensions vs. Plugins

RustRover has a full JetBrains plugin catalog.

Codebreu's extension catalog is smaller and more focused:

- Language support and syntax highlighting
- Themes
- Context servers

Several features that might require plugins in other editors are built into Codebreu:

- Real-time collaboration with voice chat
- AI coding assistance
- Built-in terminal
- Task runner
- rust-analyzer integration
- rustfmt formatting

### What's Not in Codebreu

Here's what RustRover offers that Codebreu doesn't have:

- **Profiler integration** — Use `cargo flamegraph`, `perf`, or external profiling tools
- **Database tools** — Use DataGrip, DBeaver, or TablePlus
- **HTTP Client** — Use tools like `curl`, `httpie`, or Postman
- **Coverage visualization** — Use `cargo tarpaulin` or `cargo llvm-cov` externally

## A Note on Licensing and Telemetry

On licensing and telemetry:

- **Codebreu is open source** (primarily GPL-licensed, with Apache-licensed components)
- **Telemetry is optional** and can be disabled during onboarding or in settings

## Collaboration in Codebreu vs. RustRover

RustRover offers Code With Me as a separate feature for collaboration. Codebreu has collaboration built into the core experience.

- Open the Collab Panel in the left dock
- Create a channel and invite your collaborators to join
- Share your screen or your codebase directly

This connects through Zed Industries' collaboration servers (the same account system as [Codebreu-hosted models](../ai/privacy-and-security.md)) — Codebreu doesn't run its own. See [upstream's collaboration docs](https://zed.dev/docs/collaboration) for details; there's no local copy of that page in this fork.

Once connected, you'll see each other's cursors, selections, and edits in real time. Voice chat is included. There's no need for separate tools or third-party logins.

## Using AI in Codebreu

Codebreu has built-in AI features. If you've used JetBrains AI Assistant, here's how to get set up.

### Configuring GitHub Copilot

1. Open Settings with `Cmd+,` (macOS) or `Ctrl+,` (Linux/Windows)
2. Navigate to **AI → Edit Predictions**
3. Click **Configure** next to "Configure Providers"
4. Under **GitHub Copilot**, click **Sign in to GitHub**

Once signed in, just start typing. Codebreu will offer suggestions inline for you to accept.

### Additional AI Options

To use other AI models in Codebreu, you have several options:

- Use [Zed Pro](https://zed.dev/pricing)'s [Codebreu-hosted models](../ai/privacy-and-security.md), with higher rate limits — Zed Industries' paid tier, not something Codebreu sells
- Bring your own [API keys](../ai/use-api-access.md), no authentication needed
- Use [External Agents like Claude Agent](../ai/external-agents.md)

## Advanced Config and Productivity Tweaks

Codebreu exposes advanced settings for power users who want to fine-tune their environment.

Here are a few useful tweaks for Rust developers:

**Format on Save (uses rustfmt by default):**

```json
"format_on_save": "on"
```

**Configure inlay hints for Rust:**

```json
{
  "inlay_hints": {
    "enabled": true,
    "show_type_hints": true,
    "show_parameter_hints": true,
    "show_other_hints": true
  }
}
```

**Configure rust-analyzer settings** (requires manual JSON editing):

```json
{
  "lsp": {
    "rust-analyzer": {
      "initialization_options": {
        "checkOnSave": {
          "command": "clippy"
        },
        "cargo": {
          "allFeatures": true
        },
        "procMacro": {
          "enable": true
        }
      }
    }
  }
}
```

**Use a separate target directory for rust-analyzer (faster builds):**

```json
{
  "lsp": {
    "rust-analyzer": {
      "initialization_options": {
        "rust-analyzer.cargo.targetDir": true
      }
    }
  }
}
```

This tells rust-analyzer to use `target/rust-analyzer` instead of `target`, so IDE analysis doesn't conflict with your manual `cargo build` commands.

**Enable direnv support (useful for Rust projects using direnv):**

```json
"load_direnv": "shell_hook"
```

**Configure linked projects for workspaces:**

If you work with multiple Cargo projects that aren't in a workspace, you can tell rust-analyzer about them:

```json
{
  "lsp": {
    "rust-analyzer": {
      "initialization_options": {
        "linkedProjects": ["./project-a/Cargo.toml", "./project-b/Cargo.toml"]
      }
    }
  }
}
```

## Next Steps

Now that you're set up, here are some resources to help you get the most out of Codebreu:

- [All Settings](../reference/all-settings.md) — Customize settings, themes, and editor behavior
- [Key Bindings](../key-bindings.md) — Learn how to customize and extend your keymap
- [Tasks](../tasks.md) — Set up build and run commands for your projects
- [AI Features](../ai/overview.md) — Explore Codebreu's AI capabilities beyond code completion
- Collaboration — Share your projects and code together in real time
- [Rust in Codebreu](../languages/rust.md) — Rust-specific setup and configuration
