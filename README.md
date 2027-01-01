# My Cosmic Panel

A hybrid panel-and-dock project for the COSMIC desktop, written in Rust with
[libcosmic](https://github.com/pop-os/libcosmic).

**Status: early prototype (0.2.1).** The applet now implements an anchored
layer-shell panel and dock, running-window tracking and controls, workspace
switching, live battery/network indicators, multi-monitor selection, auto-hide
for both surfaces, keyboard/touch interactions, installation tooling, Fedora
RPM and Debian package definitions, and a GitHub Actions workflow that builds
RPM and DEB artifacts. It is still not a complete replacement for
`cosmic-panel`, and the COSMIC-specific runtime behavior needs validation on a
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

- Native COSMIC applet entry point, configuration popup and `--version`/`--help`
  command-line output.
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
- Keyboard shortcuts while the applet or popup has focus: `Esc` closes the
  popup, `F1` or `Ctrl+L` toggles it, `Ctrl+R` refreshes the application
  catalog, and `Ctrl+1`–`Ctrl+9` activates a workspace. Touch presses reveal
  auto-hidden surfaces.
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

The applet and standalone application have separate desktop entries. The
standalone launcher is visible in the desktop application menu and starts the
configured panel/dock surfaces with `--standalone`; it does not disable or
replace the native COSMIC panel.

The standalone runtime has its own settings window for layout, appearance,
monitor selection, application favorites, compositor diagnostics and login
startup. Closing that settings window leaves the panel and dock running.
Closing the standalone runtime's main window ends the process and releases
the surfaces it owns.

Only one standalone instance can own the panel/dock surfaces at a time. A
second launch reports that the runtime is already active and exits without
creating duplicate surfaces. The applet remains a separate optional entry.

Automatic startup is opt-in and belongs to the current user. It can be changed
with the **Start My Cosmic Panel when I log in** switch in the settings window,
or from the command line:

```bash
my-cosmic-panel --enable-autostart
my-cosmic-panel --autostart-status
my-cosmic-panel --disable-autostart
```

These commands create or remove
`$XDG_CONFIG_HOME/autostart/my-cosmic-panel.desktop` (or
`~/.config/autostart/my-cosmic-panel.desktop` when `XDG_CONFIG_HOME` is not
set). They do not require root and do not alter the applet entry or system
configuration. Launch standalone mode manually with
`my-cosmic-panel --standalone`. The advisory lock is released automatically
when the process exits; it does not rely on removing a stale PID file. The
native COSMIC panel is left untouched.

## Install and uninstall

The Makefile installs the binary, applet and standalone desktop entries,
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
required tools are available. The COSMIC applet is then discoverable from the
COSMIC panel's applet list; search for **My Cosmic Panel**.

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
It installs the same binary, desktop entry, AppStream metadata and scalable
icon as `make install`. The script reads the version from `Cargo.toml` and uses
`dpkg --print-architecture` for the package architecture.

### GitHub Actions packages

`.github/workflows/packages.yml` builds both packages on pushes and pull
requests:

- **Fedora RPM** job: builds the source tarball and RPM in a `fedora:latest`
  container, validates the RPM metadata/contents and uploads the RPM artifact.
- **Debian package** job: builds the release binary and `.deb` on Ubuntu,
  validates it with `dpkg-deb` and uploads the DEB artifact.

Pushing a tag such as `v0.2.1` additionally creates/updates a GitHub Release and
attaches the generated `.rpm` and `.deb` files.

## Runtime testing

`make runtime-test` builds the release binary and runs
`scripts/runtime-test.sh`. The script always checks `--version`, `--help`,
desktop-file validation and AppStream metadata. When `WAYLAND_DISPLAY` points
at a live Wayland socket it launches the applet for eight seconds
(`MY_COSMIC_PANEL_TEST_SECONDS` overrides this), fails on a panic or early
exit, and checks that application initialization was reached. Set
`REQUIRE_WAYLAND=1` to make the script fail rather than skip when no Wayland
session is present.

After the smoke test, verify manually in a COSMIC session:

1. Add **My Cosmic Panel** from the panel's applet picker.
2. Open the popup/settings window and change style, mode, panel and dock edge,
   dock/panel monitor, auto-hide and running-indicator settings; open the
   anchored panel and dock. Confirm the dock uses a row on top/bottom and a
   column on left/right.
3. Move the pointer out of each auto-hidden surface, then enter the four-pixel
   edge strip and confirm it reveals again; repeat with a touch press if
   supported.
4. With the popup or an anchored surface focused, test `Esc`, `F1`, `Ctrl+L`,
   `Ctrl+R` and `Ctrl+1`–`Ctrl+9`.
5. Launch and close real applications and confirm running indicators, window
   focus, window close and workspace switching.
6. On a multi-monitor setup, test Active, All outputs and each specific output
   for the panel and dock, then disconnect/reconnect a display.
7. Check that battery/charging and wired/wireless network labels update.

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
