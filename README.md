# My Cosmic Panel

A hybrid panel-and-dock project for the COSMIC desktop, written in Rust with
[libcosmic](https://github.com/pop-os/libcosmic).

**Status: early prototype (0.2.0).** The current executable is a COSMIC panel
applet with a configuration popup. It is not yet a complete replacement for
`cosmic-panel` and does not yet draw an independent dock or track windows.

## Direction

The project combines ideas from
[Simple Desktop](https://github.com/Sultech/simple-desktop) and
[XFCE Ultimate Shell](https://github.com/eixert23/xfce4-ultimate-shell), with
a native COSMIC/Wayland implementation rather than a port of their desktop
specific code.

The intended hybrid experience has two operating modes:

- **Panel mode:** a full desktop panel experience, designed to coexist with or
  eventually provide an alternative to the standard COSMIC panel.
- **Dock mode:** a separate dock surface that can run independently of the
  standard panel.
- **Hybrid mode:** use the panel and dock together.

Visual presets are planned for **macOS**, **Windows**, **GNOME**, and a native
**COSMIC** appearance.

## Current prototype

- Native COSMIC applet entry point and popup.
- UI controls to select Hybrid, Dock-only and Panel-only modes.
- UI controls to select COSMIC, macOS, Windows and GNOME visual presets.
- Toggles for clock, workspace switcher and compact icon preferences.
- Initial configuration model and COSMIC configuration loading.

The visual preset and mode selectors currently store in-memory choices only;
they do not yet change the panel/dock rendering. Preference persistence is
also not yet wired. These controls establish the product direction and UI
surface, not finished functionality.

## Build

Install Rust/Cargo, a C toolchain, pkg-config and the native development
libraries required by libcosmic. On Fedora, a useful starting point is:

```bash
sudo dnf install cargo rustc gcc gcc-c++ cmake pkgconf-pkg-config \
  fontconfig-devel freetype-devel expat-devel libxkbcommon-devel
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

- [x] Native COSMIC applet scaffold and popup.
- [x] Initial hybrid/panel/dock mode selector.
- [x] Initial COSMIC/macOS/Windows/GNOME style selector.
- [x] Clock, workspace and compact-icon preference controls.
- [ ] Persist settings using cosmic-config.
- [ ] Implement an independent dock surface and lifecycle.
- [ ] Add application discovery, favorites and pinned apps.
- [ ] Add running-app indicators and window tracking.
- [ ] Implement panel layout, edge/position and auto-hide.
- [ ] Add workspace controls and clock/calendar surfaces.
- [ ] Add multi-monitor support and keyboard/touch interactions.
- [ ] Add Fedora packaging, install/uninstall and runtime testing.

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).
