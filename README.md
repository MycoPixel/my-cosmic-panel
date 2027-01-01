# My Cosmic Panel

A hybrid panel-and-dock project for the COSMIC desktop, written in Rust with
[libcosmic](https://github.com/pop-os/libcosmic).

**Status: early prototype (0.2.0).** The current executable is a COSMIC panel
applet with a configuration popup, an illustrative layout preview, an
independent floating dock window and an experimental Wayland layer-shell dock
anchored to the bottom edge of the active output. It is not yet a complete
replacement for `cosmic-panel`, and it does not yet track application windows.

## Direction

The project combines ideas from
[Simple Desktop](https://github.com/Sultech/simple-desktop) and
[XFCE Ultimate Shell](https://github.com/eixert23/xfce4-ultimate-shell), with
a native COSMIC/Wayland implementation rather than a port of their desktop-
specific code.

The intended experience has three modes:

- **Panel only:** a full desktop panel experience.
- **Dock only:** a separate dock surface that can run independently of the
  standard panel.
- **Hybrid:** use the panel and dock together.

The configuration preview includes visual presets for **COSMIC**, **macOS**,
**Windows**, and **GNOME**.

## Current prototype

- Native COSMIC applet entry point and configuration popup; the dock launcher button opens the application/favorites manager.
- Hybrid, Dock-only and Panel-only mode selection.
- COSMIC, macOS, Windows and GNOME appearance selection in the preview.
- Configurable clock, workspace-switcher and compact-icon preview options.
- Settings loaded from and saved to `cosmic-config`.
- Live local clock in the preview.
- Persistent application favorites, selectable from the full installed-app catalog with live name search and a scrollable list.
- Manual refresh of the installed-application catalog without restarting the applet.
- An experimental Wayland layer-shell dock anchored to the bottom edge of the active output, with pointer-triggered auto-hide and the independent floating-window fallback.
- An independent floating dock window with a content-aware opening width, pinned-app launching and close controls.

The panel remains a preview. The anchored dock uses the Wayland layer-shell protocol and therefore depends on compositor support; the undecorated floating window remains available as a manual fallback. Dock auto-hide is an initial experimental implementation and still needs runtime validation on COSMIC/Wayland. The dock launcher now opens the application/favorites manager, but it is not yet a dedicated full-screen application grid. Workspace labels and network/power indicators remain illustrative placeholders. Window tracking, workspace control, system indicators, panel auto-hide and multi-monitor behavior are not implemented.

## Build

Install Rust/Cargo, a C toolchain, pkg-config and the native development
libraries required by libcosmic. On Fedora, a useful starting point is:

```bash
sudo dnf install cargo rustc gcc gcc-c++ cmake pkgconf-pkg-config \
  fontconfig-devel freetype-devel expat-devel libxkbcommon-devel wayland-devel
```

Then:

```bash
git clone https://github.com/MycoPixel/my-cosmic-panel.git
cd my-cosmic-panel
cargo check
cargo run
```

For an optimized build:

```bash
cargo build --release
```

Native dependencies can vary by Fedora and COSMIC release. Refer to the
[libcosmic book](https://pop-os.github.io/libcosmic-book/) and the
[official applet template](https://github.com/pop-os/cosmic-applet-template).

## Roadmap

- [x] Native COSMIC applet scaffold and configuration popup.
- [x] Hybrid, panel-only and dock-only preview modes.
- [x] COSMIC, macOS, Windows and GNOME preview presets.
- [x] Clock, workspace and compact-icon preview controls.
- [x] Persist settings using `cosmic-config`.
- [x] Live local clock in the preview.
- [x] Add an initial independent floating dock window and close lifecycle.
- [x] Add an initial experimental layer-shell dock anchored to the active output's bottom edge.
- [x] Discover installed applications, pin favorites and launch pinned apps.
- [x] Connect the dock launcher button to the application/favorites manager.
- [ ] Add running-app indicators and window tracking.
- [x] Add an initial experimental pointer-triggered auto-hide option for the anchored dock (runtime validation pending).
- [ ] Implement panel layout, edge/position and panel auto-hide.
- [ ] Connect workspace controls and system status indicators.
- [ ] Add multi-monitor support and keyboard/touch interactions.
- [ ] Add Fedora packaging, install/uninstall and runtime testing.

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).
