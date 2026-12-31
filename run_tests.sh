#!/bin/sh
# Runs the fast tests, then checks the code with clippy, Rust's linter.
#
# Usage: run_tests.sh [--skip-browser-tests] [<Cargo arguments>...]
#
# The fast tests include the browser tests for the player, which need Node.js.
# `--skip-browser-tests` leaves them out. The remaining arguments go to every
# Cargo command, so `./run_tests.sh --features highs` covers the code behind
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

# Have Cargo show errors and a progress bar, but not a line for each package it
# compiles. Its quiet mode hides those lines and the bar alike, so the
# `PROGRESS` settings turn the bar back on when there's a terminal to draw it
# in.
export CARGO_TERM_QUIET=true
if [ -t 2 ]; then
  export CARGO_TERM_PROGRESS_WHEN=always
  # `always` requires a width. `tput cols` prints the terminal's width.
  CARGO_TERM_PROGRESS_WIDTH=$(tput cols)
  export CARGO_TERM_PROGRESS_WIDTH
fi

# Compile the tests before running them, since the next step would hide the
# progress bar.
echo "Compiling the Rust tests..."
cargo test --no-run --manifest-path "$manifest" --workspace "$@" || exit 1

# Even in its quiet mode, Cargo prints several lines for each file of tests.
# Show them only if a test fails.
echo "Running the Rust tests..."
if ! output=$(
  cargo test --manifest-path "$manifest" --workspace "$@" 2>&1
); then
  printf '%s\n' "$output" >&2
  exit 1
fi

if [ "$runs_browser_tests" = true ]; then
  echo "Running the browser tests..."
  # `--silent` stops npm from announcing each script it runs. It would also hide
  # errors from the installs in `package.json`, and what they download, so those
  # set their own log levels. The `line` reporter shows progress on a single
  # line, and prints each failure in full.
  npm --silent --prefix "$checkout/player-tests" test -- --reporter=line ||
    exit 1
fi

# The workspace denies warnings, so clippy fails on anything it flags.
echo "Checking the code with clippy..."
cargo clippy --manifest-path "$manifest" --workspace --all-targets \
  --features acrostic-generator/search-diagnostics "$@" || exit 1

echo "All checks passed."
