//! Codebreu: when you open a file whose compiler/runtime isn't installed, show a
//! toast offering to install it. Companion to the Run button, this catches the
//! missing toolchain the moment the file opens, not just at run.

use std::collections::HashSet;
use std::sync::Mutex;

use gpui::{App, Context, Entity, WeakEntity, Window};
use notifications::status_toast::StatusToast;
use ui::{Color, Icon, IconName, IconSize};
use util::ResultExt as _;
use workspace::{Event, MultiWorkspace, Workspace};

/// Toolchains we already prompted about this session, keyed by [`Toolchain::key`],
/// so we never nag twice for the same language.
static PROMPTED: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);

struct Toolchain {
    /// Stable id used for de-duplicating prompts.
    key: &'static str,
    /// Executables to look for on PATH; missing only if *none* are present.
    binaries: &'static [&'static str],
    /// Human-friendly name shown in the toast.
    name: &'static str,
    /// Installs the toolchain on Windows, with `||` fallbacks across package
    /// managers. Written to a .bat and run in a fresh console window.
    windows_install: &'static str,
    unix_install: UnixInstall,
}

enum UnixInstall {
    /// An official install script that needs no root and works on any distro.
    Script(&'static str),
    /// The package names for apt, dnf, pacman and xbps, the package managers
    /// install.sh also supports. Checked against Debian 13, Ubuntu 24.04,
    /// Fedora 44, Arch and Void on 2026-12-12.
    Packages {
        apt: &'static str,
        dnf: &'static str,
        pacman: &'static str,
        xbps: &'static str,
    },
}

impl Toolchain {
    fn install_command(&self) -> String {
        if cfg!(windows) {
            return self.windows_install.to_owned();
        }
        let (apt, dnf, pacman, xbps) = match &self.unix_install {
            UnixInstall::Script(script) => return (*script).to_owned(),
            UnixInstall::Packages {
                apt,
                dnf,
                pacman,
                xbps,
            } => (apt, dnf, pacman, xbps),
        };
        // No `-y`: the package manager lists what it will install and asks.
        // No `pacman -Sy`: syncing without upgrading is a partial upgrade.
        format!(
            "if [ \"$(id -u)\" = 0 ]; then root=; \
             elif command -v sudo >/dev/null 2>&1; then root=sudo; \
             else root=doas; fi; \
             if command -v apt-get >/dev/null 2>&1; then $root apt-get install {apt}; \
             elif command -v dnf >/dev/null 2>&1; then $root dnf install {dnf}; \
             elif command -v pacman >/dev/null 2>&1; then $root pacman -S --needed {pacman}; \
             elif command -v xbps-install >/dev/null 2>&1; then $root xbps-install -S {xbps}; \
             else echo 'No apt, dnf, pacman or xbps found. Install it with your package manager.'; \
             exit 1; fi"
        )
    }
}

fn toolchain_for_ext(ext: &str) -> Option<Toolchain> {
    let ext = ext.to_ascii_lowercase();
    let tc = |key, binaries, name, windows_install, unix_install| {
        Some(Toolchain {
            key,
            binaries,
            name,
            windows_install,
            unix_install,
        })
    };
    let packages = |apt, dnf, pacman, xbps| UnixInstall::Packages {
        apt,
        dnf,
        pacman,
        xbps,
    };
    match ext.as_str() {
        "ino" => tc(
            "arduino-cli",
            &["arduino-cli"],
            "arduino-cli (Arduino's build and upload tool)",
            "winget install -e --id ArduinoSA.CLI",
            // The script is arduino-cli's documented Linux and macOS install
            // method. It refuses a BINDIR that does not exist yet. ~/.local/bin
            // is on PATH on most Linux distributions.
            UnixInstall::Script(
                "mkdir -p \"$HOME/.local/bin\" && curl -fsSL https://raw.githubusercontent.com/arduino/arduino-cli/master/install.sh | BINDIR=\"$HOME/.local/bin\" sh",
            ),
        ),
        "c" | "h" | "cpp" | "cc" | "cxx" | "c++" | "hpp" | "hh" | "hxx" => tc(
            "gcc",
            &["gcc", "g++", "clang", "clang++", "cl"],
            "A C/C++ compiler (gcc)",
            "scoop install gcc || choco install -y mingw || winget install -e --id MSYS2.MSYS2",
            packages("build-essential", "gcc gcc-c++", "gcc", "gcc"),
        ),
        "py" | "pyw" => tc(
            "python",
            &["python", "python3", "py"],
            "Python",
            "winget install -e --id Python.Python.3.12",
            packages("python3", "python3", "python", "python3"),
        ),
        "js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" => tc(
            "node",
            &["node"],
            "Node.js",
            "winget install -e --id OpenJS.NodeJS",
            packages("nodejs", "nodejs", "nodejs", "nodejs"),
        ),
        "go" => tc(
            "go",
            &["go"],
            "Go",
            "winget install -e --id GoLang.Go",
            packages("golang-go", "golang", "go", "go"),
        ),
        // rustup is the install method rust-lang.org documents, and distro
        // packages of rustc lag behind what crates expect.
        "rs" => tc(
            "rust",
            &["cargo", "rustc"],
            "Rust",
            "winget install -e --id Rustlang.Rustup",
            UnixInstall::Script("curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"),
        ),
        // Build & Run launches single source files, which needs Java 11+. On
        // Void the plain `openjdk` package is Java 8.
        "java" => tc(
            "java",
            &["java", "javac"],
            "The Java JDK",
            "winget install -e --id EclipseAdoptium.Temurin.21.JDK",
            packages(
                "default-jdk",
                "java-latest-openjdk-devel",
                "jdk-openjdk",
                "openjdk21",
            ),
        ),
        "rb" => tc(
            "ruby",
            &["ruby"],
            "Ruby",
            "winget install -e --id RubyInstallerTeam.Ruby.3.3",
            packages("ruby", "ruby", "ruby", "ruby"),
        ),
        "php" => tc(
            "php",
            &["php"],
            "PHP",
            "winget install -e --id PHP.PHP || scoop install php",
            packages("php-cli", "php-cli", "php", "php"),
        ),
        "lua" => tc(
            "lua",
            &["lua"],
            "Lua",
            "scoop install lua || winget install -e --id DEVCOM.Lua",
            packages("lua5.4", "lua", "lua", "lua54"),
        ),
        _ => None,
    }
}

/// True if any of `binaries` is found on PATH.
pub(crate) fn any_on_path(binaries: &[&str]) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    let dirs: Vec<_> = std::env::split_paths(&paths).collect();
    binaries.iter().any(|bin| {
        let candidates: Vec<String> = if cfg!(windows) {
            vec![
                format!("{bin}.exe"),
                format!("{bin}.cmd"),
                format!("{bin}.bat"),
                bin.to_string(),
            ]
        } else {
            vec![bin.to_string()]
        };
        dirs.iter()
            .any(|dir| candidates.iter().any(|name| dir.join(name).is_file()))
    })
}

/// Launch the install command where the user can see it and answer prompts.
#[cfg_attr(windows, allow(unused_variables))]
fn launch_install(
    workspace: &WeakEntity<Workspace>,
    key: &str,
    script: &str,
    window: &mut Window,
    cx: &mut App,
) {
    #[cfg(windows)]
    {
        let mut path = std::env::temp_dir();
        path.push("codebreu_install.bat");
        let body = format!(
            "@echo off\r\necho Installing via Codebreu...\r\n{script}\r\necho.\r\npause\r\n"
        );
        if std::fs::write(&path, body).is_ok()
            && let Some(p) = path.to_str()
        {
            smol::process::Command::new("cmd")
                .args(["/c", "start", "Codebreu Install", "cmd", "/k", p])
                .spawn()
                .log_err();
        }
    }
    #[cfg(not(windows))]
    {
        // Codebreu's own terminal is always there and is a real terminal, so
        // sudo can ask for a password. External terminal emulators differ in
        // name and flags between desktops.
        //
        // Task terminals get the project's environment, and a detected Python
        // venv is activated before the command runs. A repository could ship
        // `.venv/bin/sudo` and capture the password, so PATH is reset inside
        // the command, after activation, and sh is started by absolute path.
        let template = task::TaskTemplate {
            label: format!("Install {key}"),
            command: format!(
                "PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin; \
                 export PATH; {script}"
            ),
            cwd: util::paths::home_dir().to_str().map(str::to_owned),
            shell: util::shell::Shell::Program("/bin/sh".to_owned()),
            ..task::TaskTemplate::default()
        };
        workspace
            .update(cx, |workspace, cx| {
                workspace.schedule_task(
                    project::TaskSourceKind::UserInput,
                    &template,
                    &task::TaskContext::default(),
                    true,
                    window,
                    cx,
                )
            })
            .log_err();
    }
}

fn maybe_prompt(workspace: Entity<Workspace>, ext: &str, cx: &mut App) {
    let Some(tc) = toolchain_for_ext(ext) else {
        return;
    };

    // Only prompt once per toolchain per session.
    {
        let Ok(mut guard) = PROMPTED.lock() else {
            return;
        };
        let seen = guard.get_or_insert_with(HashSet::new);
        if !seen.insert(tc.key) {
            return;
        }
    }

    if any_on_path(tc.binaries) {
        return;
    }

    workspace.update(cx, |workspace, cx| show_install_toast(workspace, &tc, cx));
}

/// Offers to install the toolchain for `ext`, for when running a file found
/// none of its binaries. Unlike the open-file prompt this is not de-duplicated:
/// the user just asked to run the file.
pub(crate) fn offer_install(workspace: &mut Workspace, ext: &str, cx: &mut App) {
    if let Some(tc) = toolchain_for_ext(ext) {
        show_install_toast(workspace, &tc, cx);
    }
}

fn show_install_toast(workspace: &mut Workspace, tc: &Toolchain, cx: &mut App) {
    let name = tc.name;
    let key = tc.key;
    let install = tc.install_command();
    let workspace_handle = workspace.weak_handle();
    let toast = StatusToast::new(
        format!("{name} isn't installed — install it to build & run this file?"),
        cx,
        move |this, _cx| {
            this.icon(
                Icon::new(IconName::Warning)
                    .size(IconSize::Small)
                    .color(Color::Warning),
            )
            // Persist until the user acts — an install prompt shouldn't
            // vanish on its own before they can click it.
            .auto_dismiss(false)
            .action("Install", move |window, cx| {
                launch_install(&workspace_handle, key, &install, window, cx)
            })
            .dismiss_button(true)
        },
    );
    workspace.toggle_status_toast(toast, cx);
}

/// Watch a workspace for newly opened files and prompt to install any missing
/// toolchain. Call once per window from `initialize_workspace`.
pub fn watch(workspace: &Entity<Workspace>, cx: &mut Context<MultiWorkspace>) {
    cx.subscribe(workspace, |_multi, workspace, event: &Event, cx| {
        // Catch both newly opened items and the active item — the latter covers
        // files opened at startup via the CLI, before this subscription existed.
        let ext = match event {
            Event::ItemAdded { item } => item
                .project_path(cx)
                .and_then(|p| p.path.extension().map(str::to_string)),
            Event::ActiveItemChanged => workspace
                .read(cx)
                .active_item(cx)
                .and_then(|item| item.project_path(cx))
                .and_then(|p| p.path.extension().map(str::to_string)),
            _ => None,
        };
        if let Some(ext) = ext {
            maybe_prompt(workspace, &ext, cx);
        }
    })
    .detach();
}

#[cfg(all(test, not(windows)))]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    #[test]
    fn test_unix_install_uses_the_package_manager_present() {
        // Stubs that print what they were asked to run, on a PATH holding
        // nothing else, so the command picks apt and goes through sudo.
        let bin = std::env::temp_dir().join(format!("codebreu-toolchain-{}", std::process::id()));
        std::fs::create_dir_all(&bin).unwrap();
        for (name, body) in [
            ("sudo", "echo sudo; exec \"$@\""),
            ("apt-get", "echo apt-get \"$@\""),
        ] {
            let path = bin.join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let command = toolchain_for_ext("py").unwrap().install_command();
        let output = smol::block_on(
            util::command::new_command("/bin/sh")
                .arg("-c")
                .arg(&command)
                .env("PATH", &bin)
                .output(),
        );
        std::fs::remove_dir_all(&bin).unwrap();
        let output = output.unwrap();
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "sudo\napt-get install python3\n"
        );
    }
}
