# My Cosmic Panel

A native, modular panel companion for the COSMIC desktop, written in Rust with
[libcosmic](https://github.com/pop-os/libcosmic).

> **Status: early development (0.1.0-dev).** This repository starts with a
> native COSMIC applet foundation and a settings popup. It is not yet a
> replacement for `cosmic-panel`, nor does it currently provide a full
> window-aware dock/taskbar.

## Design goals

My Cosmic Panel takes inspiration from the configurable dock/taskbar layouts
of [Simple Desktop](https://github.com/Sultech/simple-desktop) and the
multi-layout shell approach of
[XFCE Ultimate Shell](https://github.com/eixert23/xfce4-ultimate-shell),
without porting or copying their desktop-specific implementation.

The project is built specifically for COSMIC:

- Native Rust + libcosmic applet, integrated through COSMIC's panel applet system.
- Modular layout direction: dock, taskbar and compact panel presets.
- COSMIC-native popups and theme integration.
- Configurable panel elements, with a path toward pinned apps, workspace
  controls, system indicators and launchers.
- Wayland-first; no GNOME Shell or XFCE runtime dependencies.

## Current prototype

- Runs as a COSMIC panel applet.
- Opens a native popup from its panel button.
- Provides initial layout preferences (dock/taskbar/compact direction) and
  visibility toggles for the clock and workspace switcher.
- Uses the official COSMIC applet runtime and popup APIs.

The current settings are an interaction prototype; persistence, app discovery,
window tracking, drag-and-drop pinning, multi-monitor behavior and full dock
rendering are planned follow-up work.

## Build

Install Rust/Cargo, a C toolchain, pkg-config and the system development
libraries required by libcosmic. On Fedora, start with:

```bash
sudo dnf install cargo rustc gcc gcc-c++ cmake just pkgconf-pkg-config \
  fontconfig-devel freetype-devel expat-devel libxkbcommon-devel
```

Then:

```bash
git clone https://github.com/MycoPixel/my-cosmic-panel.git
cd my-cosmic-panel
cargo run
```

For an optimized build:

```bash
cargo build --release
```

The exact native dependencies can vary by Fedora/COSMIC release. See the
[libcosmic documentation](https://pop-os.github.io/libcosmic-book/) and the
[official applet template](https://github.com/pop-os/cosmic-applet-template).

## Install as a COSMIC applet

Packaging and installation metadata are not part of this first prototype yet.
The next milestone is to add the desktop entry, icon, metainfo and install
recipe, then verify discovery in **COSMIC Settings → Desktop → Panel → Applets**.

## Roadmap

- [x] Native COSMIC applet scaffold and popup.
- [x] Initial layout and visibility controls in the popup.
- [ ] Persist preferences with cosmic-config.
- [ ] Configurable app launcher and pinned applications.
- [ ] Dock/taskbar presentation and running-app indicators.
- [ ] Workspace switcher and window-aware actions (where supported by COSMIC).
- [ ] System tray and quick-settings integration through supported applets.
- [ ] Multi-monitor and panel-edge testing.
- [ ] Fedora packaging and reproducible install/uninstall.

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).
