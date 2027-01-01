#!/usr/bin/env bash
# Smoke-test the built applet and desktop metadata.
# Static checks always run. The interactive applet launch is skipped when not
# inside a Wayland session unless REQUIRE_WAYLAND=1 is set.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_ID="com.mycopixel.MyCosmicPanel"
BIN="${MY_COSMIC_PANEL_BIN:-$ROOT/target/release/my-cosmic-panel}"
DURATION="${MY_COSMIC_PANEL_TEST_SECONDS:-8}"

pass() { printf 'PASS: %s\n' "$*"; }
skip() { printf 'SKIP: %s\n' "$*"; }
fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }

if [[ ! -x "$BIN" ]]; then
    fail "binary not found or not executable: $BIN (run 'cargo build --release' first)"
fi

version="$("$BIN" --version)"
[[ "$version" == "my-cosmic-panel "* ]] || fail "unexpected --version output: $version"
pass "$version"

"$BIN" --help | grep -q -- '--version' || fail "--help does not mention --version"
pass "--help output"

TEST_CONFIG_HOME="$(mktemp -d "${TMPDIR:-/tmp}/my-cosmic-panel-config.XXXXXX")"
trap 'rm -rf "$TEST_CONFIG_HOME"' EXIT
XDG_CONFIG_HOME="$TEST_CONFIG_HOME" "$BIN" --autostart-status | grep -q "disabled" || fail "autostart should initially be disabled"
XDG_CONFIG_HOME="$TEST_CONFIG_HOME" "$BIN" --enable-autostart
AUTOSTART_FILE="$TEST_CONFIG_HOME/autostart/my-cosmic-panel.desktop"
test -f "$AUTOSTART_FILE" || fail "autostart file was not created"
grep -q "Exec=my-cosmic-panel --standalone" "$AUTOSTART_FILE" || fail "autostart command is incorrect"
XDG_CONFIG_HOME="$TEST_CONFIG_HOME" "$BIN" --autostart-status | grep -q "enabled" || fail "autostart status did not report enabled"
XDG_CONFIG_HOME="$TEST_CONFIG_HOME" "$BIN" --disable-autostart
test ! -e "$AUTOSTART_FILE" || fail "autostart file was not removed"
pass "XDG autostart enable/status/disable"

if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "$ROOT/resources/$APP_ID.desktop"
    desktop-file-validate "$ROOT/resources/my-cosmic-panel.desktop"
    pass "applet and standalone desktop file validation"
else
    skip "desktop-file-validate is not installed"
fi

if command -v appstreamcli >/dev/null 2>&1; then
    appstreamcli validate --no-net "$ROOT/resources/$APP_ID.metainfo.xml"
    pass "AppStream metadata validation"
else
    skip "appstreamcli is not installed"
fi

if [[ -z "${WAYLAND_DISPLAY:-}" ]]; then
    if [[ "${REQUIRE_WAYLAND:-0}" == "1" ]]; then
        fail "WAYLAND_DISPLAY is not set"
    fi
    skip "not inside a Wayland session; install the applet in COSMIC and run the manual checks from README.md"
    exit 0
fi

WAYLAND_SOCKET="${WAYLAND_DISPLAY:-wayland-0}"
if [[ "$WAYLAND_SOCKET" != /* ]]; then
    WAYLAND_SOCKET="${XDG_RUNTIME_DIR:-}/${WAYLAND_SOCKET}"
fi
if [[ ! -S "$WAYLAND_SOCKET" ]]; then
    if [[ "${REQUIRE_WAYLAND:-0}" == "1" ]]; then
        fail "Wayland socket not found at $WAYLAND_SOCKET"
    fi
    skip "Wayland socket not found at $WAYLAND_SOCKET; run this from a live Wayland session"
    exit 0
fi

LOG="$(mktemp "${TMPDIR:-/tmp}/my-cosmic-panel-runtime.XXXXXX.log")"
trap 'rm -f "$LOG"' EXIT

printf 'Launching %s for %s seconds (log: %s)\n' "$BIN" "$DURATION" "$LOG"
set +e
timeout --signal=TERM "$DURATION" "$BIN" >"$LOG" 2>&1
status=$?
set -e

if grep -Eq "panicked at|thread '.*' panicked|fatal runtime error" "$LOG"; then
    cat "$LOG" >&2
    fail "applet panicked during the smoke test"
fi
if [[ $status -eq 124 || $status -eq 0 ]]; then
    if grep -q "My Cosmic Panel: discovered" "$LOG"; then
        pass "applet started and stayed alive for ${DURATION}s"
    else
        cat "$LOG" >&2
        fail "applet started but did not reach application initialization"
    fi
else
    cat "$LOG" >&2
    fail "applet exited early with status $status"
fi

STANDALONE_LOG="$(mktemp "${TMPDIR:-/tmp}/my-cosmic-panel-standalone.XXXXXX.log")"
trap 'rm -rf "$TEST_CONFIG_HOME"; rm -f "$LOG" "$STANDALONE_LOG"' EXIT

printf 'Launching standalone runtime for %s seconds (log: %s)\\n' "$DURATION" "$STANDALONE_LOG"
set +e
timeout --signal=TERM "$DURATION" "$BIN" --standalone >"$STANDALONE_LOG" 2>&1
standalone_status=$?
set -e

if grep -Eq "panicked at|thread '.*' panicked|fatal runtime error" "$STANDALONE_LOG"; then
    cat "$STANDALONE_LOG" >&2
    fail "standalone runtime panicked during the smoke test"
fi
if [[ $standalone_status -eq 124 || $standalone_status -eq 0 ]]; then
    if grep -q "My Cosmic Panel: discovered" "$STANDALONE_LOG"; then
        pass "standalone runtime initialized and stayed alive for ${DURATION}s"
    else
        cat "$STANDALONE_LOG" >&2
        fail "standalone runtime did not reach application initialization"
    fi
else
    cat "$STANDALONE_LOG" >&2
    fail "standalone runtime exited early with status $standalone_status"
fi

cat <<'MANUAL'
Runtime smoke test passed. Still verify manually in COSMIC:
  1. Add My Cosmic Panel from the panel applet list.
  2. Open the popup and exercise style/mode/edge/monitor/auto-hide controls.
  3. Open anchored panel/dock surfaces and test pointer/touch reveal and keyboard shortcuts.
  4. Confirm running-window markers, window activate/close and workspace switching with real apps.
  5. With two displays, test Active, All outputs and a specific output for panel and dock.
MANUAL
