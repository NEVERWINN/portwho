# Contributing

Run these checks on stable Rust before opening a pull request.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Integration tests bind ephemeral loopback sockets and verify ownership against the test process. Keep tests independent of preinstalled services and fixed port numbers.

For a bug report, include the OS, `portwho --version`, exact arguments and expected behavior. Redact private paths and addresses. For changes to JSON or exit codes, include a CLI test and update the README.

## Releasing

Update the version in Cargo.toml, refresh Cargo.lock and update CHANGELOG.md. After CI passes, push a matching tag such as `v0.1.0`. The release workflow runs native tests, packages each host binary and publishes the archives with SHA256SUMS to GitHub Releases.
