%global app_id com.mycopixel.MyCosmicPanel
%global debug_package %{nil}

Name:           my-cosmic-panel
Version:        0.2.1
Release:        1%{?dist}
Summary:        Hybrid panel and dock applet for COSMIC Desktop
License:        GPL-2.0-or-later
URL:            https://github.com/MycoPixel/my-cosmic-panel
Source0:        %{name}-%{version}.tar.gz

ExclusiveArch:  %{rust_arches}

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  git
BuildRequires:  gcc
BuildRequires:  gcc-c++
BuildRequires:  cmake
BuildRequires:  pkgconf-pkg-config
BuildRequires:  fontconfig-devel
BuildRequires:  freetype-devel
BuildRequires:  expat-devel
BuildRequires:  libxkbcommon-devel
BuildRequires:  wayland-devel
BuildRequires:  wayland-protocols-devel
BuildRequires:  desktop-file-utils
BuildRequires:  appstream

Requires:       hicolor-icon-theme

%description
A native COSMIC applet that provides configurable panel and dock layouts,
application favorites, running-window tracking, workspace controls, system
status indicators and multi-monitor layer-shell surfaces.

%prep
%autosetup -n %{name}-%{version}

%build
# libcosmic is currently consumed as a Git dependency, so this package uses
# Cargo directly instead of the offline Fedora cargo-rpm-macros registry flow.
# Ignore Fedora's debuginfo-heavy RUSTFLAGS for this standalone release build.
unset RUSTFLAGS
cargo build --release --locked

%install
install -Dm0755 target/release/%{name} %{buildroot}%{_bindir}/%{name}
install -Dm0644 resources/%{app_id}.desktop %{buildroot}%{_datadir}/applications/%{app_id}.desktop
install -Dm0644 resources/my-cosmic-panel.desktop %{buildroot}%{_datadir}/applications/my-cosmic-panel.desktop
install -Dm0644 resources/%{app_id}.metainfo.xml %{buildroot}%{_datadir}/metainfo/%{app_id}.metainfo.xml
install -Dm0644 resources/icon.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/%{app_id}.svg

%check
unset RUSTFLAGS
cargo test --release --locked
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
desktop-file-validate %{buildroot}%{_datadir}/applications/my-cosmic-panel.desktop
appstreamcli validate --no-net %{buildroot}%{_datadir}/metainfo/%{app_id}.metainfo.xml

%files
%license LICENSE
%doc README.md CONTRIBUTING.md
%{_bindir}/%{name}
%{_datadir}/applications/%{app_id}.desktop
%{_datadir}/applications/my-cosmic-panel.desktop
%{_datadir}/metainfo/%{app_id}.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/%{app_id}.svg

%changelog
* Fri Jan 01 2027 MycoPixel <noreply@github.com> - 0.2.1-1
- Show real surface controls at the top of the popup, make options scrollable
  and open surfaces when selecting a layout mode

* Fri Jan 01 2027 MycoPixel <noreply@github.com> - 0.2.0-1
- Initial Fedora packaging for the COSMIC applet prototype
