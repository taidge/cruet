# Thank you! :heart:

This project is intended to be a safe, welcoming space for collaboration, and contributors are expected to adhere to the [Contributor Covenant](http://contributor-covenant.org) code of conduct.

## Getting started

Install Rust with [rustup](https://rustup.rs/). Development and tests use stable Rust; the minimum supported version is 1.89. Formatting uses nightly because `rustfmt.toml` enables unstable formatting options.

```sh
rustup toolchain install stable
rustup toolchain install 1.89.0
rustup toolchain install nightly --component rustfmt
```

## Git/GitHub steps
1. Fork it ( https://github.com/taidge/cruet/fork )
2. Create your feature branch (`git checkout -b my-new-feature`)
3. Add regression tests for the changed behavior and affected naming conventions.
4. Write some code to pass the tests
5. Commit your changes (`git commit -am 'Add some feature'`)
6. Push to the branch (`git push origin my-new-feature`)
7. Create a new Pull Request

### Validation

Run the checks used by CI:

```sh
cargo test --all-targets
cargo test --doc
cargo +1.89.0 test
cargo clippy --all-targets --all-features -- -D warnings
cargo +nightly fmt --all --check
typos .
```

Install the optional spelling checker with `cargo install typos-cli --locked` if `typos` is unavailable. CI runs spelling checks on pushed branches; run them locally before submitting a PR.

README Rust examples are included in the crate documentation and run as doctests. Keep examples executable. For naming changes, cover expected spelling, NFC output, repeated conversion, and the matching `is_*` predicate. Include combining marks, titlecase letters, case expansions, and paths where relevant. English inflection is heuristic; use explicit expected forms for ambiguous words.

### Documentation and compatibility

Describe observable behavior changes in the PR. Update README usage and migration examples, API documentation, and `CHANGELOG.md` when an output contract changes. Changes to generated names can affect persisted identifiers even when function signatures remain compatible.

Report issues at [the repository issue tracker](https://github.com/taidge/cruet/issues) with an input, expected output, actual output, and Rust/crate versions.


## Extension traits

String extension methods are declared on `Inflector` in `src/lib.rs` and delegated through `define_implementations` inside `implement_string_for`. Numeric ordinal methods are implemented in `implement_number_for` for the types listed at the end of that file.

Add function tests and trait tests in `tests/lib.rs`, including both `str` and `String` where applicable. Keep public methods documented with working examples.

## Releases

1. Choose a version based on the public API and observable output contracts. Use a major version when existing output behavior intentionally changes incompatibly.
2. Update `Cargo.toml`, the README dependency requirement and migration guide, and the changelog. Rust 1.89 is the current minimum supported version.
3. Run the validation checks above, then `cargo package --list` and `cargo publish --dry-run`. Check that `LICENSE.md` is packaged.
4. Commit the release changes, push them to `main`, and wait for CI and spelling checks to pass.
5. Create and push an annotated `vX.Y.Z` tag on that commit, replacing `X.Y.Z` with the exact `Cargo.toml` version.
6. Watch the `release` workflow. It runs the shared CI suite, verifies the tag and packaged license, and publishes to crates.io using the repository's `CRATES_TOKEN` secret.
7. Confirm the version is available on crates.io, then publish a GitHub Release with the changelog and migration notes.

Thank you for your help! :heart:
