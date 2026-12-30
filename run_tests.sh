#!/bin/sh
# Runs the fast tests, then checks the code with clippy, Rust's linter. Both
# commands get the script's arguments, so `./run_tests.sh --features highs`
# covers the code behind that feature too.

# `$0` is this script's path, so the script works from any folder.
manifest="$(dirname "$0")/Cargo.toml"

# Lets a stable compiler accept the unstable Rust features that the code uses.
export RUSTC_BOOTSTRAP=1

cargo test --manifest-path "$manifest" --workspace "$@" || exit 1

# The workspace denies warnings, so clippy fails on anything it flags.
cargo clippy --manifest-path "$manifest" --workspace --all-targets \
  --features acrostic-generator/search-diagnostics "$@"
