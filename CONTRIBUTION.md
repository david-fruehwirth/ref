# Contributing to `ref`

The numbered application behavior specification is maintained in
[`docs/requirements.md`](docs/requirements.md); test annotations link existing
tests to the requirements they validate.

## Development

Contributor architecture and safety guidance lives in [`AGENTS.md`](AGENTS.md). Run the same checks used by CI:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

Inspect the CLI locally with:

```bash
cargo run -- --help
cargo run -- <command> --help
```

## Maintainers

[Cutting a release](docs/releasing.md)
