# Contributing

Contributions are welcome. Please open an issue before large changes so the
architecture and COSMIC compatibility target can be discussed.

## Development checks

- Format: `cargo fmt --all`
- Compile: `cargo check`
- Tests and metadata: `make test`
- Lints: `cargo clippy --all-targets --all-features`
- Runtime smoke test (inside a Wayland session): `make runtime-test`
- Packaging checks: `rpmspec --parse packaging/my-cosmic-panel.spec`, `make deb`

Please include the COSMIC Desktop version and distribution when reporting
runtime or applet-discovery problems. For layered surfaces, window/workspace
controls or multi-monitor issues, also mention which Wayland protocols the
session exposes.
