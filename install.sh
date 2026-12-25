#!/bin/sh
#
# Codebreu installer.
#
#   curl -fsSL https://raw.githubusercontent.com/otzpt/Codebreu/main/install.sh | sh
#
# Picks the native package for your distribution and installs it, falling back
# to the portable tarball on anything untested. POSIX sh on purpose: this runs
# before we know anything about the machine, including whether bash exists.
#
# Environment:
#   CODEBREU_VERSION=1.3.0   install a specific version instead of the latest
#   CODEBREU_METHOD=tarball  force the portable tarball
#   CODEBREU_METHOD=xbps     Void: install from the xbps repository, which has to
#                          be published first. Not auto-detected.
#   CODEBREU_PREFIX=~/.local install prefix for the tarball method
#   CODEBREU_DRY_RUN=1       print what would happen, change nothing

set -eu

REPO="otzpt/Codebreu"
RELEASES="https://github.com/${REPO}/releases"
VOID_REPO="${RELEASES}/download/void-repo"
: "${CODEBREU_PREFIX:=${HOME}/.local}"
: "${CODEBREU_DRY_RUN:=0}"
: "${CODEBREU_METHOD:=auto}"

say()  { printf '\033[1m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[33mwarning:\033[0m %s\n' "$*" >&2; }
die()  { printf '\033[31merror:\033[0m %s\n' "$*" >&2; exit 1; }

run() {
    if [ "$CODEBREU_DRY_RUN" = "1" ]; then
        printf '  \033[2m[dry-run]\033[0m %s\n' "$*"
    else
        # shellcheck disable=SC2068
        $@
    fi
}

# Only ask for root when a step needs it, and say why.
SUDO=""
need_root() {
    [ "$(id -u)" = "0" ] && return 0
    if command -v sudo >/dev/null 2>&1; then
        SUDO="sudo"
    elif command -v doas >/dev/null 2>&1; then
        SUDO="doas"
    else
        die "need root to install system packages, but neither sudo nor doas is available"
    fi
}

have() { command -v "$1" >/dev/null 2>&1; }

# ------------------------------------------------------------ preflight -----

case "$(uname -s)" in
    Linux) ;;
    Darwin) die "macOS builds are not published yet. See ${RELEASES}" ;;
    *) die "$(uname -s) is not supported by this installer. See ${RELEASES}" ;;
esac

ARCH="$(uname -m)"
[ "$ARCH" = "x86_64" ] || die "only x86_64 is published today, this machine is ${ARCH}. See ${RELEASES}"

have curl || have wget || die "need curl or wget"
fetch() {
    # $1 url, $2 output path
    if have curl; then curl -fsSL "$1" -o "$2"
    else wget -qO "$2" "$1"; fi
}
fetch_stdout() {
    if have curl; then curl -fsSL "$1"
    else wget -qO- "$1"; fi
}

# musl cannot run these glibc-linked binaries at all, and saying so now is
# kinder than a confusing dynamic-loader error later. The musl loader file alone
# is not the test: a glibc machine with musl-tools installed (script/linux asks
# for it, for the musl Rust target) has /lib/ld-musl-x86_64.so.1 too. A musl
# system is one whose own ldd names musl, or that has the musl loader and no
# glibc loader.
if { ldd --version 2>&1 || true; } | grep -qi musl \
   || { [ -e /lib/ld-musl-x86_64.so.1 ] \
        && [ ! -e /lib64/ld-linux-x86-64.so.2 ] \
        && [ ! -e /lib/x86_64-linux-gnu/ld-linux-x86-64.so.2 ]; }; then
    die "this is a musl system. Codebreu's binaries are glibc-linked and its GUI has never been built against musl."
fi

# ------------------------------------------------------------- version ------

if [ -z "${CODEBREU_VERSION:-}" ]; then
    say "looking up the latest release"
    # Deliberately not /releases/latest. The xbps repository is published as a
    # release on a fixed tag ("void-repo"), and any non-version tag in the repo
    # can become "latest" and break this. Take the newest tag that actually
    # looks like a version instead.
    CODEBREU_VERSION="$(fetch_stdout "https://api.github.com/repos/${REPO}/releases?per_page=100" \
        | sed -n 's/.*"tag_name": *"v\([0-9][^"]*\)".*/\1/p' | head -1)"
    [ -n "$CODEBREU_VERSION" ] || die "could not determine the latest version; set CODEBREU_VERSION=x.y.z"
fi
say "version ${CODEBREU_VERSION}"

DL="${RELEASES}/download/v${CODEBREU_VERSION}"

# ----------------------------------------------------------- detection ------

DISTRO_ID=""
if [ -r /etc/os-release ]; then
    # shellcheck disable=SC1091
    . /etc/os-release
    DISTRO_ID="${ID:-}"
    DISTRO_LIKE="${ID_LIKE:-}"
fi

method="$CODEBREU_METHOD"
if [ "$method" = "auto" ]; then
    # Void deliberately falls through to the tarball. A native xbps template
    # exists in packaging/void/, but installing from it needs an xbps
    # repository published somewhere, and there is none yet. Once there is, set
    # CODEBREU_METHOD=xbps, or move this back into the chain.
    if   have apt-get && have dpkg;  then method=deb
    elif have dnf || have yum;       then method=rpm
    elif have pacman;                then method=pacman
    else method=tarball
    fi
fi
say "install method: ${method}  (distro: ${DISTRO_ID:-unknown})"

# --------------------------------------------------------------- vulkan -----

vulkan_hint() {
    [ -n "$(ls /usr/share/vulkan/icd.d/*.json 2>/dev/null)" ] && return 0
    warn "no Vulkan driver detected in /usr/share/vulkan/icd.d/"
    warn "Codebreu is GPU-accelerated and will not start without one. Install:"
    case "$method" in
        xbps)   warn "  mesa-vulkan-radeon | mesa-vulkan-intel | mesa-vulkan-nouveau | nvidia" ;;
        deb)    warn "  mesa-vulkan-drivers  (or your GPU vendor's driver)" ;;
        rpm)    warn "  mesa-vulkan-drivers  (or your GPU vendor's driver)" ;;
        pacman) warn "  vulkan-radeon | vulkan-intel | nvidia-utils" ;;
        *)      warn "  your distribution's Vulkan driver for this GPU" ;;
    esac
}

# --------------------------------------------------------------- install ----

install_xbps() {
    need_root
    # A persistent repo config is the difference between an install that can be
    # updated with `xbps-install -Su` and one frozen at this version forever.
    [ -n "${CODEBREU_VOID_REPO:-}" ] && VOID_REPO="$CODEBREU_VOID_REPO"
    say "adding the Codebreu xbps repository: ${VOID_REPO}"
    if [ "$CODEBREU_DRY_RUN" = "1" ]; then
        printf '  \033[2m[dry-run]\033[0m write /etc/xbps.d/10-codebreu.conf -> repository=%s\n' "$VOID_REPO"
    else
        printf 'repository=%s\n' "$VOID_REPO" | $SUDO tee /etc/xbps.d/10-codebreu.conf >/dev/null
    fi
    say "installing"
    # Not -y: xbps must prompt to accept the repository signing key, and that
    # is a decision the user should make rather than one we make for them.
    run $SUDO xbps-install -S codebreu-bin
    say "updates will arrive with your normal 'xbps-install -Su'"
}

install_deb() {
    need_root
    tmp="$(mktemp -d)"
    say "downloading Codebreu-amd64.deb"
    run fetch "${DL}/Codebreu-amd64.deb" "${tmp}/codebreu.deb"
    say "installing"
    run $SUDO apt-get install -y "${tmp}/codebreu.deb"
    rm -rf "$tmp"
}

install_rpm() {
    need_root
    if have dnf; then pm="dnf"
    elif have yum; then pm="yum"
    else die "rpm method needs dnf or yum, found neither"
    fi
    tmp="$(mktemp -d)"
    say "downloading Codebreu-x86_64.rpm"
    run fetch "${DL}/Codebreu-x86_64.rpm" "${tmp}/codebreu.rpm"
    say "installing"
    run $SUDO "$pm" install -y "${tmp}/codebreu.rpm"
    rm -rf "$tmp"
}

install_pacman() {
    need_root
    tmp="$(mktemp -d)"
    say "downloading Codebreu-x86_64.pkg.tar.zst"
    run fetch "${DL}/Codebreu-x86_64.pkg.tar.zst" "${tmp}/codebreu.pkg.tar.zst"
    say "installing"
    # --noconfirm answers "no" to replacing a conflicting package, so the
    # package from before the rename has to go first.
    for old in v-agent v-agent-bin; do
        if pacman -Qq "$old" >/dev/null 2>&1; then run $SUDO pacman -R --noconfirm "$old"; fi
    done
    run $SUDO pacman -U --noconfirm "${tmp}/codebreu.pkg.tar.zst"
    rm -rf "$tmp"
}

install_tarball() {
    # No root: everything lands under $CODEBREU_PREFIX.
    tmp="$(mktemp -d)"
    say "downloading Codebreu-linux-x86_64.tar.gz"
    run fetch "${DL}/Codebreu-linux-x86_64.tar.gz" "${tmp}/codebreu.tar.gz"
    say "unpacking into ${CODEBREU_PREFIX}"
    run mkdir -p "${CODEBREU_PREFIX}/bin" "${CODEBREU_PREFIX}/share/applications" \
                 "${CODEBREU_PREFIX}/share/icons/hicolor/512x512/apps"
    if [ "$CODEBREU_DRY_RUN" != "1" ]; then
        tar -xzf "${tmp}/codebreu.tar.gz" -C "$tmp"
        install -Dm755 "${tmp}/Codebreu-linux-x86_64/codebreu" "${CODEBREU_PREFIX}/bin/codebreu"
        cat > "${CODEBREU_PREFIX}/share/applications/io.github.otzpt.Codebreu.desktop" <<DESKTOP
[Desktop Entry]
Name=Codebreu
GenericName=Code Editor
Comment=Native, GPU-accelerated code editor with local-first AI
Exec=${CODEBREU_PREFIX}/bin/codebreu %U
Icon=io.github.otzpt.Codebreu
Type=Application
Categories=Development;IDE;TextEditor;
MimeType=text/plain;inode/directory;
StartupNotify=true
StartupWMClass=io.github.otzpt.Codebreu
Terminal=false
DESKTOP
        # The entry above names an icon, so the icon has to exist. Up to and
        # including 1.2.1 the release tarball carried only the binary, so
        # without this GNOME showed a generic icon (issue #6, Void with GNOME).
        # Newer tarballs include app-icon.png; for the older ones it comes from
        # the repository.
        icon="${CODEBREU_PREFIX}/share/icons/hicolor/512x512/apps/io.github.otzpt.Codebreu.png"
        if [ -f "${tmp}/Codebreu-linux-x86_64/app-icon.png" ]; then
            install -Dm644 "${tmp}/Codebreu-linux-x86_64/app-icon.png" "$icon"
        elif ! fetch "https://raw.githubusercontent.com/${REPO}/main/crates/zed/resources/app-icon.png" "$icon"; then
            rm -f "$icon"
            warn "could not download the icon; the launcher will show a generic one"
        fi
        # Up to 1.2.2 the app was called V-Agent. Remove what that install left.
        rm -f "${CODEBREU_PREFIX}/bin/v-agent" \
              "${CODEBREU_PREFIX}/share/applications/io.github.otzpt.VAgent.desktop" \
              "${CODEBREU_PREFIX}/share/icons/hicolor/512x512/apps/io.github.otzpt.VAgent.png"
        # Best effort: let the desktop notice the new entry and icon.
        have gtk-update-icon-cache && gtk-update-icon-cache -q -f -t "${CODEBREU_PREFIX}/share/icons/hicolor" 2>/dev/null || true
        have update-desktop-database && update-desktop-database -q "${CODEBREU_PREFIX}/share/applications" 2>/dev/null || true
    fi
    rm -rf "$tmp"
    case ":${PATH}:" in
        *":${CODEBREU_PREFIX}/bin:"*) ;;
        *) warn "${CODEBREU_PREFIX}/bin is not on your PATH; add it to your shell profile" ;;
    esac
}

case "$method" in
    xbps)    install_xbps ;;
    deb)     install_deb ;;
    rpm)     install_rpm ;;
    pacman)  install_pacman ;;
    tarball) install_tarball ;;
    *) die "unknown method '${method}'; use one of xbps deb rpm pacman tarball" ;;
esac

vulkan_hint

say "done"
printf '\n  run it with:  codebreu\n  or open a project:  codebreu .\n\n'
