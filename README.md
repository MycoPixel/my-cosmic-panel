# My Cosmic Panel

A hybrid panel-and-dock project for the COSMIC desktop, written in Rust with
[libcosmic](https://github.com/pop-os/libcosmic).

**Status: early prototype (0.2.3).** The primary entry point is a standalone
desktop application that owns the independent layer-shell panel and dock
surfaces. The optional COSMIC applet is only a launcher for that application;
it is not the panel itself. Runtime behavior still requires validation in a
live COSMIC/Wayland session.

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

## Architecture plan

The long-term architecture, implementation stages, acceptance criteria and COSMIC runtime validation checklist are documented in [docs/PLAN-ARQUITECTURA.md](docs/PLAN-ARQUITECTURA.md). This plan covers the standalone panel/dock runtime, persistent lifecycle, session autostart, dedicated settings, native-panel coexistence and release validation.

## Current prototype

- Independent desktop runtime is the default executable entry point; the optional COSMIC applet is explicitly selected with `--applet` and only launches the desktop runtime.
- A standalone desktop runtime with its own settings window; closing settings
  leaves the panel/dock running, while closing the runtime window ends the
  owned session.
- Process-safe duplicate-instance protection using an operating-system lock
  that is released automatically when the standalone process exits.
- Per-user XDG autostart controls in the settings UI and command line; startup
  is never enabled silently during installation.
- Hybrid, Dock-only and Panel-only mode selection.
- COSMIC, macOS, Windows and GNOME appearance selection in the preview and
  surfaces.
- Settings loaded from and saved to `cosmic-config` (config version 5 preserves
  existing values and defaults the new dock-edge preference to bottom).
- Configurable clock, workspace switcher, compact icons and running-app
  indicators.
- Persistent application favorites, selectable from the installed-app catalog
  with live name search, manual refresh, reordering controls and compatibility
  matching against Wayland `app_id` values.
- Clicking a pinned app that is already running focuses its window instead of
  launching another instance.
- Wayland layer-shell panel with selectable **top, bottom, left or right**
  edge/position, optional space reservation and auto-hide.
- Wayland layer-shell dock and an independent floating dock window fallback;
  the anchored dock can be placed on any screen edge, with a vertical layout on
  the left and right edges.
- Auto-hide for the dock and panel: when hidden, a four-pixel trigger strip
  stays on the configured edge so pointer entry or touch reveals the surface
  again. Changes to dock/panel edge, auto-hide and monitor selection are applied
  to open anchored surfaces automatically.
- Multi-monitor output selection for both panel and dock: active output, all
  outputs (one layer surface per reported output), or a specific output from
  the live Wayland output list. Output hotplug events update the list and
  recreate affected surfaces.
- Running-window tracking through `ext-foreign-toplevel-list` and
  `zcosmic-toplevel-info`, with active/minimized state and per-app indicators
  in the dock/panel and popup window list.
- Window activation and close through `zcosmic-toplevel-management`, gated by
  the capabilities advertised by the compositor.
- Workspace controls through the `ext-workspace` protocol, including clicking
  workspace buttons and switching with `Ctrl+1` through `Ctrl+9`.
- Live battery/power and network status read from `/sys/class/power_supply`
  and `/sys/class/net`, refreshed every five seconds.
- Keyboard shortcuts while the desktop runtime or its settings window has
  focus: `Esc` closes popups, `F1` or `Ctrl+L` opens settings, `Ctrl+R` refreshes
  the application catalog, and `Ctrl+1`–`Ctrl+9` activates a workspace. Touch
  presses reveal auto-hidden surfaces.
- Packaging and lifecycle tooling: `Makefile` install/uninstall targets,
  desktop/AppStream/icon installation, a Fedora RPM spec, Debian package
  builder, a runtime smoke test script and a GitHub Actions package workflow
  that uploads RPM/DEB artifacts (and attaches them to tagged releases).

### Known limitations and validation status

- The anchored panel/dock require a compositor with `wlr-layer-shell` support.
  Their placement is independent of COSMIC's native panel configuration, so
  running both on the same edge and display can cause overlap; this project does
  not edit or disable the native panel.
  Window and workspace controls require the corresponding COSMIC/ext Wayland
  protocols; the popup reports when a capability is unavailable.
- The local development environment used for this revision has no COSMIC or
  live Wayland session. Compilation, unit tests, desktop/AppStream validation,
  staged install/uninstall and the spec parser were checked here, but layer
  anchoring, auto-hide reveal geometry, output hotplug, window focus/close,
  workspace activation and touch behavior still need a real COSMIC session run
  using `make runtime-test` and the manual checklist below.
- The application/favorites manager is still a popup rather than a dedicated
  full-screen application grid.
- System indicators currently cover battery/power and wired/wireless network
  presence; audio, Bluetooth, brightness and per-window thumbnails are out of
  scope for this prototype.

## Build

Install Rust/Cargo, a C toolchain, pkg-config and the native development
libraries required by libcosmic. On Fedora, a useful starting point is:

```bash
sudo dnf install cargo rustc gcc gcc-c++ cmake pkgconf-pkg-config git \
  fontconfig-devel freetype-devel expat-devel libxkbcommon-devel wayland-devel \
  desktop-file-utils appstream
```

Then:

```bash
git clone https://github.com/MycoPixel/my-cosmic-panel.git
cd my-cosmic-panel
make check
make test
cargo run
```

For an optimized build:

```bash
make release
```

Native dependencies can vary by Fedora and COSMIC release. Refer to the
[libcosmic book](https://pop-os.github.io/libcosmic-book/) and the
[official applet template](https://github.com/pop-os/cosmic-applet-template).

## Standalone desktop mode and autostart

The normal `my-cosmic-panel` command and desktop-menu launcher start the
independent desktop runtime. No applet needs to be added to the native COSMIC
panel. The optional applet is a separate launcher; it is not the panel itself.

The standalone runtime does not create a regular floating application window.
It runs as a background desktop process and creates only the configured
layer-shell panel and dock surfaces. Use the dock's launcher/control entry to
open settings. The default installation also removes the old applet desktop
entry left by earlier versions; if an old applet icon is still present in an
already-running COSMIC session, remove that old widget from the panel editor
and restart the session once.

The standalone runtime creates the configured panel/dock surfaces at startup.
Its settings window controls layout, appearance, monitor selection, application
favorites, compositor diagnostics and login startup. Closing settings leaves
the panel and dock running. Closing the runtime's main window ends the process
and releases the surfaces it owns.

Running `my-cosmic-panel` with no arguments starts the standalone runtime.
`--standalone` remains a supported explicit alias. Only one standalone
instance can own the surfaces at a time; a second launch reports that the
runtime is already active and exits without creating duplicates.

The optional applet is deliberately not installed by default. Its desktop
entry uses `--applet` and its popup offers **Launch My Cosmic Panel**. Install
it only when you specifically want a launcher in the native COSMIC panel:

```bash
sudo make install-applet
sudo make uninstall-applet
```

Automatic startup is opt-in and belongs to the current user. It can be changed
with the **Start My Cosmic Panel when I log in** switch in settings, or from
the command line:

```bash
my-cosmic-panel --enable-autostart
my-cosmic-panel --autostart-status
my-cosmic-panel --disable-autostart
```

These commands create or remove
`$XDG_CONFIG_HOME/autostart/my-cosmic-panel.desktop` (or
`~/.config/autostart/my-cosmic-panel.desktop` when `XDG_CONFIG_HOME` is not
set). They do not require root and do not alter system configuration.

## Install and uninstall

The Makefile installs the binary and standalone desktop entry,
AppStream metadata and scalable icon under `/usr` by default. Use `DESTDIR` for staged packaging tests
or `PREFIX` for a custom prefix:

```bash
# Install into the live system (use sudo if /usr is not writable by your user)
make install

# Staged install for inspection or packaging
make install DESTDIR="$PWD/pkg" PREFIX=/usr

# Remove installed files (user configuration is intentionally left in place)
make uninstall

# Remove files from the staging directory
make uninstall DESTDIR="$PWD/pkg" PREFIX=/usr
```

`make install` also refreshes the desktop database and icon cache when the
required tools are available. Launch **My Cosmic Panel** from the desktop
application menu; it starts the independent panel and dock directly.

The optional COSMIC applet is not installed by default. Only install it when
you specifically want a launcher button in the native panel:

```bash
sudo make install-applet
sudo make uninstall-applet
```

### Fedora RPM packaging

A Fedora spec is provided at `packaging/my-cosmic-panel.spec`, along with
`make dist` (source tarball) and `make rpm` targets:

```bash
sudo dnf install rpm-build cargo rust desktop-file-utils appstream \
  git make gcc gcc-c++ cmake pkgconf-pkg-config fontconfig-devel freetype-devel \
  expat-devel libxkbcommon-devel wayland-devel wayland-protocols-devel
make dist
make rpm
```

The resulting RPM is written under `dist/rpmbuild/RPMS/`. Because libcosmic is
currently pulled from a Git dependency, the spec invokes Cargo directly rather
than Fedora's offline `cargo-rpm-macros` registry flow; `make rpm` therefore
needs network access to fetch Cargo's dependency cache. Verify the generated
spec and metadata with:

```bash
rpmspec --parse packaging/my-cosmic-panel.spec
desktop-file-validate resources/com.mycopixel.MyCosmicPanel.desktop
appstreamcli validate --no-net resources/com.mycopixel.MyCosmicPanel.metainfo.xml
```

### Debian/Ubuntu packaging

Build a `.deb` with the shared Makefile install layout:

```bash
# dpkg-deb is provided by the dpkg package
make deb
```

The package is written to `dist/deb/my-cosmic-panel_<version>_<architecture>.deb`.
It installs the same standalone binary, desktop launcher, AppStream metadata
and scalable icon as `make install`. The optional applet entry is not part of
RPM or DEB packages. The script reads the version from `Cargo.toml` and uses
`dpkg --print-architecture` for the package architecture.

### GitHub Actions packages

`.github/workflows/packages.yml` builds both packages on pushes and pull
requests:

- **Fedora RPM** job: builds the source tarball and RPM in a `fedora:latest`
  container, validates the RPM metadata/contents and uploads the RPM artifact.
- **Debian package** job: builds the release binary and `.deb` on Ubuntu,
  validates it with `dpkg-deb` and uploads the DEB artifact.

Pushing a tag such as `v0.2.3` additionally creates/updates a GitHub Release and
attaches the generated `.rpm` and `.deb` files.

## Runtime testing

`make runtime-test` builds the release binary and runs
`scripts/runtime-test.sh`. The script validates command-line options,
autostart behavior, desktop metadata and AppStream metadata. When
`WAYLAND_DISPLAY` points at a live Wayland socket it smoke-tests both the
default desktop runtime and the optional applet entry point. These checks prove
initialization, not visual correctness.

After the smoke test, verify manually in a live COSMIC session:

1. Launch **My Cosmic Panel** from the desktop application menu (or run
   `my-cosmic-panel`). Confirm a real panel and dock appear without adding the
   optional applet to the native panel.
2. Open settings and change style, mode, panel and dock edge, dock/panel
   monitor, auto-hide and running-indicator settings.
3. Confirm the dock uses a row on top/bottom and a column on left/right.
4. Move the pointer out of each auto-hidden surface, then enter the four-pixel
   edge strip and confirm it reveals again; repeat with touch if supported.
5. Test keyboard shortcuts, running-window markers, window focus/close and
   workspace switching with real applications.
6. With multiple displays, test Active, All outputs and a specific output for
   the panel and dock, then disconnect/reconnect a display.
7. Check coexistence with the native COSMIC panel and shutdown cleanup.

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
- [x] Add running-app indicators and window tracking (COSMIC runtime validation pending).
- [x] Add an initial experimental pointer-triggered auto-hide option for the anchored dock (runtime validation pending).
- [x] Implement panel layout, edge/position and panel auto-hide (layer-shell runtime validation pending).
- [x] Connect workspace controls and system status indicators (Wayland protocol runtime validation pending).
- [x] Add multi-monitor support and keyboard/touch interactions (multi-output runtime validation pending).
- [x] Add Fedora packaging, install/uninstall and runtime testing (COSMIC session run pending).
- [x] Add Debian packaging and GitHub Actions RPM/DEB artifacts.

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).
