#!/bin/sh
# Runs the fast tests, then checks the code with clippy, Rust's linter.
#
# Usage: run_tests.sh [--skip-browser-tests] [<Cargo arguments>...]
#
# The fast tests include the browser tests for the player, which need Node.js.
# `--skip-browser-tests` leaves them out. The remaining arguments go to both
# Cargo commands, so `./run_tests.sh --features highs` covers the code behind
# that feature too.

runs_browser_tests=true
if [ "$1" = --skip-browser-tests ]; then
  runs_browser_tests=false
  # Drops the flag, so that `$@` holds only the arguments for Cargo.
  shift
elif ! command -v npm >/dev/null; then
  echo "The player's browser tests need Node.js. Install it, or leave those" \
    "tests out with --skip-browser-tests." >&2
  exit 1
fi

# `$0` is this script's path, so the script works from any folder.
checkout="$(dirname "$0")"
manifest="$checkout/Cargo.toml"

# Lets a stable compiler accept the unstable Rust features that the code uses.
export RUSTC_BOOTSTRAP=1

cargo test --manifest-path "$manifest" --workspace "$@" || exit 1

if [ "$runs_browser_tests" = true ]; then
  npm --prefix "$checkout/player-tests" test || exit 1
fi

# The workspace denies warnings, so clippy fails on anything it flags.
cargo clippy --manifest-path "$manifest" --workspace --all-targets \
  --features acrostic-generator/search-diagnostics "$@"
