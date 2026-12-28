# Contributing to `immich-rs`

Thank you for your interest in contributing to `immich-rs`!

## Prerequisites

- **Rust stable**, at the version pinned in `rust-toolchain.toml` (`rustup` installs it on first use, with the `wasm32-unknown-unknown` target)
- **Rust nightly** `rustfmt` (`rustup toolchain install nightly --component rustfmt`)
- **Docker** *(optional, only required to run the full end-to-end container suite)*

The minimum supported Rust version (MSRV) is `rust-version` in `Cargo.toml`, and CI checks it. It only goes up when a dependency requires it, in a minor release: change it there and in the two READMEs.

## Workspace Layout

- **`immich-models/`**: Generated `OpenAPI` DTOs, forward-compatible enums, and strongly typed domain IDs (`id.rs`).
- **`immich-rs/`**: Async HTTP SDK, Tower middleware (`RetryLayer`, `RateLimitLayer`), streaming uploads, atomic downloads, Socket.IO events, and runnable `examples/`.
- **`xtask/`**: `OpenAPI` AST code generator (`typify` + `syn` + `prettyplease`) keeping models and client endpoints synchronized with upstream Immich releases.

## Branches

- **`main`** follows the latest Immich major.
- **`immich-vN`** keeps the SDK maintained for Immich `vN`. These branches get dependency updates, Immich `vN` syncs and weekly releases, but never a major version.

When Immich publishes a new major: create `immich-vN` from the last release of `main`, then move `main` to the new major. Update the compatibility table of the README on every branch. Workflows and Renovate pick up the new branch by its name. To fix a bug on both, merge it into `main` first, then `git cherry-pick -x` it onto `immich-vN`.

The previous major stays maintained for about 3 months after the new one. Its branch is then renamed to `archive/immich-vN`, which stops Renovate, CI and releases. It only comes back for a security issue or a serious bug.

## Code Generation (`cargo xtask`)

Never edit `@generated` files (`immich-models/src/*` except `id.rs`, and `immich-rs/src/api/*`) by hand. Instead, update `xtask/` and regenerate:

```sh
# Regenerate from the latest Immich release of the current major
cargo xtask generate

# Move to another Immich major
cargo xtask generate v5.0.0

# Regenerate offline from open-api/immich-openapi-specs.json without network calls
cargo xtask generate --offline
```

## Quality Gates Before Opening a PR

```sh
# 1. Format with nightly rustfmt
cargo +nightly fmt --all -- --check

# 2. Lint all targets, examples, and features
cargo clippy --workspace --all-targets --all-features -- -D warnings

# 3. Run unit, integration, xtask snapshot, and README doctests
cargo test --workspace --all-features
cargo test --doc --workspace --all-features

# 4. Verify WebAssembly compilation
cargo check -p immich-models -p immich-rs --target wasm32-unknown-unknown --all-features

# 5. Check documentation links
RUSTDOCFLAGS="-D warnings --cfg docsrs" cargo +nightly doc --workspace --all-features --no-deps
```

### Running Docker E2E Tests (Optional)

```sh
# Colima only: export DOCKER_HOST="unix://$HOME/.colima/default/docker.sock"
IMMICH_RUN_E2E=1 cargo test -p immich-rs --features socketio --test e2e_workflow_tests -- --ignored --nocapture
```

## License

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in `immich-rs` by you shall be dual-licensed under `MIT OR Apache-2.0`, without any additional terms or conditions.
