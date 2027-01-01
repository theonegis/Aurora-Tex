#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

package_family() {
    local name
    for name in "$@"; do
        case "$name" in
            debian|ubuntu|linuxmint|pop|kali|raspbian) echo deb; return ;;
            fedora|rhel|centos|rocky|almalinux|ol|suse|opensuse*|sles|amzn) echo rpm; return ;;
        esac
    done
    echo "Unsupported distribution ($*). Supported packages: deb, rpm." >&2
    return 1
}
# Allow checking distribution detection without creating any files.
if [[ ${1:-} == --detect ]]; then shift; package_family "$@"; exit; fi
[[ $(uname -s) == Linux ]] || { echo "Build Linux packages on Linux." >&2; exit 1; }
if [[ -r /etc/os-release ]]; then
    # shellcheck source=/dev/null
    source /etc/os-release
else
    # shellcheck source=/dev/null
    source /usr/lib/os-release
fi
read -r -a parents <<< "${ID_LIKE:-}"
family=$(package_family "$ID" "${parents[@]}")
if (( $# )); then
    if [[ $# != 2 || $1 != --format || ! ${2:-} =~ ^(deb|rpm)$ ]]; then
        echo 'Usage: package-linux.sh [--format deb|rpm]' >&2
        exit 2
    fi
    family=$2
fi
tools=(cargo)
if [[ $family == deb ]]; then
    tools+=(dpkg dpkg-deb dpkg-shlibdeps)
else
    tools+=(rpmbuild)
fi
for tool in "${tools[@]}"; do
    command -v "$tool" >/dev/null || { echo "Missing $tool" >&2; exit 1; }
done
version=$(awk -F'"' '/^version *=/ {print $2; exit}' Cargo.toml)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 1
work=$(mktemp -d /tmp/auroratex-linux.XXXXXXXX)
trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$work/target"}
cargo build --locked --release --bin aurora-tex
mkdir -p dist
root="$work/root"
install -Dm755 "$CARGO_TARGET_DIR/release/aurora-tex" "$root/usr/bin/aurora-tex"
install -Dm644 packaging/aurora-tex.svg "$root/usr/share/icons/hicolor/scalable/apps/aurora-tex.svg"
install -Dm644 packaging/aurora-tex.desktop "$root/usr/share/applications/aurora-tex.desktop"
licenses="$root/usr/share/doc/aurora-tex"
install -Dm644 LICENSE COMMERCIAL-LICENSE.md -t "$licenses"
install -m644 assets/tabler/LICENSE "$licenses/Tabler-Icons-LICENSE"
install -m644 assets/lucide/LICENSE "$licenses/Lucide-LICENSE"
install -m644 assets/simple/LICENSE "$licenses/Simple-Icons-LICENSE"
if [[ $family == deb ]]; then
    arch=$(dpkg --print-architecture)
    # Ubuntu's desktop installer requires Installed-Size. Count the payload
    # before creating DEBIAN, rounding each file up to KiB as dpkg does.
    installed_size=$(find "$root" -printf '%y %s\n' |
        awk '{ total += ($1 == "d" ? 1 : int(($2 + 1023) / 1024)) } END { print total }')
    # dpkg-deb requires a traversable control directory even under umask 077.
    install -d -m755 "$work/debian" "$root/DEBIAN"
    printf 'Source: aurora-tex\n\nPackage: aurora-tex\nArchitecture: any\n' > "$work/debian/control"
    deps=$(cd "$work" && dpkg-shlibdeps -O -e"$root/usr/bin/aurora-tex" | sed -n 's/^shlibs:Depends=//p')
    [[ -n $deps ]] || { echo 'Missing runtime dependencies' >&2; exit 1; }
    # GPUI loads Vulkan and Wayland at runtime. fc-match supplies the editor font.
    cat > "$root/DEBIAN/control" <<CONTROL
Package: aurora-tex
Version: $version
Architecture: $arch
Installed-Size: $installed_size
Section: editors
Priority: optional
Maintainer: Zhenyu Tan <614106917@qq.com>
Depends: $deps, libvulkan1, libwayland-client0, xdg-desktop-portal
Recommends: fontconfig, fonts-noto-cjk, poppler-utils
Description: Native editor for Markdown, Typst and LaTeX
CONTROL
    out="aurora-tex_${version}_${arch}.deb"
    dpkg-deb --root-owner-group --build "$root" "$work/$out"
    [[ $(dpkg-deb --field "$work/$out" Installed-Size) =~ ^[1-9][0-9]*$ ]] ||
        { echo 'Invalid Installed-Size' >&2; exit 1; }
    mv -f "$work/$out" dist/
else
    mkdir -p "$work"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
    cat > "$work/SPECS/aurora-tex.spec" <<SPEC
Name: aurora-tex
Version: $version
Release: 1%{?dist}
Summary: Native editor for Markdown, Typst and LaTeX
License: LicenseRef-PolyForm-Noncommercial-1.0.0
URL: https://github.com/theonegis/Aurora-Tex
Requires: xdg-desktop-portal
%if 0%{?suse_version}
Requires: libvulkan1
%else
Requires: vulkan-loader
%endif

%description
Desktop Markdown, Typst and LaTeX editor with a live preview.

%install
mkdir -p "%{buildroot}"
cp -a "%{_topdir}/root/usr" "%{buildroot}/"

%files
/usr/bin/aurora-tex
/usr/share/applications/aurora-tex.desktop
/usr/share/icons/hicolor/scalable/apps/aurora-tex.svg
/usr/share/doc/aurora-tex
SPEC
    rpmbuild --define "_topdir $work" --define 'debug_package %{nil}' -bb "$work/SPECS/aurora-tex.spec"
    mv -f "$work"/RPMS/*/aurora-tex-*.rpm dist/
fi
echo "Built $family in $PWD/dist"
