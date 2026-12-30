#!/bin/sh
# Publishes the player and its puzzles to https://acrostic.club, which Firebase
# Hosting serves. The script rebuilds `build/site` from this checkout's files as
# they stand, so run it from an up-to-date `main` with no uncommitted changes.
#
# The upload needs a Google account that can deploy to the `acrostic-club`
# Firebase project. Log in once beforehand with `npx firebase-tools login`.
#
# The multiplayer server deploys separately, through `server/deploy.sh`.

# `$0` is this script's path, so its folder's parent is the checkout root.
cd "$(dirname "$0")/.." || exit 1

# The generator uses unstable Rust features, which only a nightly compiler
# accepts by default. `RUSTC_BOOTSTRAP=1` makes a stable compiler accept them
# too.
RUSTC_BOOTSTRAP=1 cargo run -p acrostic-generator -- global site || exit 1

# `firebase.json` names the folder to upload. Its `no-cache` setting still lets
# browsers keep the files, but has them check for new versions before each use.
npx firebase-tools deploy --only hosting --project acrostic-club
