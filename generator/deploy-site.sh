#!/bin/sh
# Publishes the player and its puzzles to https://acrostic.club, which Firebase
# Hosting serves. The script rebuilds `build/site` from this checkout's files as
# they stand, so run it from an up-to-date `main` with no uncommitted changes.
#
# Usage: deploy-site.sh [--skip-browser-tests]
#
# The script first runs `run_tests.sh`, and publishes nothing if a check fails.
# The first time, that installs Playwright and the browser it uses, for the
# browser tests. To publish without those, pass `--skip-browser-tests`.
#
# The upload needs a Google account that can deploy to the `acrostic-club`
# Firebase project. Log in once beforehand with `npx firebase-tools login`.

# `$0` is this script's path, so its folder's parent is the checkout root.
cd "$(dirname "$0")/.." || exit 1

# `$@` passes on `--skip-browser-tests`, if given.
if ! ./run_tests.sh "$@"; then
  echo "Published nothing, since a check failed. If the browser tests can't" \
    "run on this computer, pass --skip-browser-tests." >&2
  exit 1
fi

# The generator uses unstable Rust features, which only a nightly compiler
# accepts by default. `RUSTC_BOOTSTRAP=1` makes a stable compiler accept them
# too. `--quiet` leaves out Cargo's status lines. It hides the progress bar too,
# but the tests have already compiled the generator by now.
echo "Building the site..."
RUSTC_BOOTSTRAP=1 cargo run --quiet -p acrostic-generator -- global site ||
  exit 1

# `firebase.json` names the folder to upload. Its `no-cache` setting still lets
# browsers keep the files, but has them check for new versions before each use.
npx firebase-tools deploy --only hosting --project acrostic-club
