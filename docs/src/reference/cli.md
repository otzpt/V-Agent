---
title: CLI Reference
description: "Reference for Codebreu's command-line interface, including opening files and directories and controlling Codebreu from scripts."
---

# CLI Reference

Upstream Zed ships a separate small CLI wrapper binary (`zed`) alongside the main app, with flags like `--wait`, `--new`/`--add`/`--reuse`/`--existing`, `--uninstall`, and shell completions. That wrapper (`crates/cli`) is not built or packaged by Codebreu's release workflow (`.github/workflows/release.yml`) — released Codebreu builds ship a single `codebreu` binary (`crates/zed`), which has its own, smaller set of command-line flags. This page documents what `codebreu` actually accepts; flags from upstream's `zed` wrapper that aren't listed here are not available.

## Usage

```sh
codebreu [OPTIONS] [PATHS_OR_URLS]...
```

## Opening Files and Directories

Open a file:

```sh
codebreu myfile.txt
```

Open a directory as a workspace:

```sh
codebreu ~/projects/myproject
```

Open multiple files or directories:

```sh
codebreu file1.txt file2.txt ~/projects/myproject
```

Open a file at a specific line and column (existing paths only — the `:line:column` suffix is ignored for paths that don't exist):

```sh
codebreu myfile.txt:42        # Open at line 42
codebreu myfile.txt:42:10     # Open at line 42, column 10
```

## Options

### `--diff <OLD_PATH> <NEW_PATH>`

Open a diff view comparing two files. Can be specified multiple times. When directories are given, recurses into them and shows all changed files in one multi-diff view:

```sh
codebreu --diff file1.txt file2.txt
codebreu --diff old.rs new.rs --diff old2.rs new2.rs
```

### `--user-data-dir <DIR>`

Use a custom directory for all user data (database, extensions, logs) instead of the default location:

```sh
codebreu --user-data-dir ~/.codebreu-custom
```

Default locations:

- **macOS:** `~/Library/Application Support/Codebreu`
- **Linux:** `$XDG_DATA_HOME/codebreu` (typically `~/.local/share/codebreu`)
- **Windows:** `%LOCALAPPDATA%\Codebreu`

### `--dev-container`

Open the project in a dev container. Automatically triggers "Reopen in Dev Container" if a `.devcontainer/` configuration is found in the project directory:

```sh
codebreu --dev-container ~/projects/myproject
```

### `--system-specs`

Print system specs to the terminal instead of opening a window. Useful for filing a bug report when a graphics initialization error prevents Codebreu from starting, so you can't run {#action zed::CopySystemSpecsIntoClipboard} from inside the app:

```sh
codebreu --system-specs
```

## URL Handling

`codebreu` can open `zed://`, `file://`, and `ssh://` URLs passed as positional arguments:

```sh
codebreu zed://settings
codebreu file:///home/you/.zshrc
codebreu ssh://me@example.com/abs/path
codebreu ssh://me@example.com:/abs/path
codebreu ssh://me@example.com/~/project
codebreu ssh://me@example.com:~/project
```

## Not Currently Available

These are documented for upstream Zed's `zed` CLI wrapper but do not apply to Codebreu's `codebreu` binary:

- `--wait` / `-w`, and using Codebreu as `$EDITOR`/`$VISUAL` for tools like `git commit` — there's no wrapper process to block on
- `--new`/`-n`, `--add`/`-a`, `--reuse`/`-r`, `--existing`/`-e` window-reuse controls
- `--uninstall` — see [Uninstall](../uninstall.md) for the actual `pacman -R` / `apt remove` / delete-the-AppImage commands
- `--completions <SHELL>` shell completions
- `--version`/`-v` — check the running version from inside the app instead (see [Update](../update.md))
- reading from stdin via a bare `-` path
- `--foreground` on Linux/macOS (Windows-only, undocumented flag used to match the console-attach behavior macOS gets by default)
