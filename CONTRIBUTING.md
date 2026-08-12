# Contributing

usaBOXING is a deterministic sport-intelligence project. Contributions should make the boxing proof path more executable, more reproducible, or more scientifically defensible.

## Development Rules

- Keep the kernel `no_std` by default.
- Do not add Python.
- Do not add OS, filesystem, network, UI, or training behavior to kernel crates.
- Prefer explicit units, provenance, confidence, and stable errors over implicit inference.
- Keep runtime crates boring and inspectable.
- Do not expand the sport catalog until the boxing and rowing gates call for it.

## Required Checks

Run these before opening a pull request:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test --workspace --all-features
cargo doc --workspace --no-deps
```

Use an external target directory when exploring a dirty checkout:

```sh
CARGO_TARGET_DIR=/tmp/usaboxing-target cargo test --workspace
```

## Pull Requests

Every pull request must identify:

- the milestone and epic it advances;
- the acceptance gate it affects;
- any public schema, FFI, or CLI change;
- fixture or golden updates, if applicable;
- unsupported claims that remain unsupported.

Contract-changing work requires an ADR in `docs/adr/`.
