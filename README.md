# acrostic-club

Acrostic generator and player

## Building

The generator's `highs` feature changes how puzzle answers are chosen: it
replaces simulated annealing with integer programming with the HiGHS solver.
This feature compiles HiGHS from source, which needs [CMake](https://cmake.org).
On macOS, `brew install cmake` installs CMake. To build or test with the
feature, add `--features highs`:

```bash
cargo build -p acrostic-generator --features highs
```

## Testing

`./run_tests.sh` runs the fast tests, then checks the code with
[clippy](https://doc.rust-lang.org/clippy/), Rust's linter. If Cargo can't find
clippy, run `rustup component add clippy`.

The other tests are slow or need local resources, such as the generator's
outputs in `build/` or a running language model. Each of them carries an
`#[ignore]` attribute stating its reason, so `cargo test` skips it unless asked:

```bash
# Run only the ignored tests.
cargo test -- --ignored

# Run every test.
cargo test -- --include-ignored
```

To run one ignored test, name its target and add the flag, as in
`cargo test --test dict -- --ignored`.

## License

Everything here is licensed under the GNU General Public License, version 3, in
`LICENSE`, except `data/lexicon.json`. The lexicon adapts the wordfreq word
list, so it is licensed under CC BY-SA 4.0 instead. See `data/README.md`.
