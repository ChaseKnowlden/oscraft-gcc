# oscraft-gcc

The Cargo workspace contains the `oscraft-gcc` driver and the
`oscraft-compiler` library. Only `cargo run -- --version` is implemented so far.

Rustup selects the toolchain and components in `rust-toolchain.toml`.
Run the same checks as CI on x86-64 Linux or Apple Silicon macOS with

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```
