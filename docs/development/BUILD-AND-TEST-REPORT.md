# PORTLG Build and Test Report

**Report status:** preliminary record; current branch revision requires a fresh reproducible run.  
**Network:** local/off-chain build only; no Mainnet deployment.

## 1. Previously recorded Colab environment

The earlier Colab session reported:
- Rust: 1.86.0 (installed alongside rust-src, wasm target and clippy).
- cargo-contract: 5.0.3.
- ink!: 5.1.1.
- Target: wasm32-unknown-unknown.

The attempt with Rust 1.98.1 encountered a dependency compilation/type-inference issue in trie-db. Rust 1.86.0 was then used for the successful recorded build.

## 2. Previously recorded result

The user reported a successful `cargo +1.86.0 contract build` and a test result of **5 passed, 0 failed** from the earlier root-level crate (`Cargo.toml` with `lib.rs` at repository root). That run predates the canonical crate layout now under `contracts/portlguard_lite/`. The earlier build output listed:
- `portlguard_lite.contract`: 37,031 bytes.
- `portlguard_lite.wasm`: 15,394 bytes.
- `portlguard_lite.json`: generated.

These values are retained as a historical Colab run record. The raw terminal log, SHA-256 checksum, and exact source commit used for that run are not attached here. Therefore these results are **not yet reproducible evidence for the current branch revision**.

## 3. Current source revision status

The current contract source in `contracts/portlguard_lite/src/lib.rs` contains 11 ink! unit tests and emits `SecurityAlert(user, action)`, `Paused(by)`, and `Unpaused(by)`. Re-run `cargo check`, `cargo test`, and `cargo contract build --release` against this exact branch before accepting the earlier result for release.

## 4. Required evidence to close this report

- [ ] Commit SHA tested.
- [ ] Full Rust/Cargo/cargo-contract/ink! versions.
- [ ] Full `cargo check` output.
- [ ] Full `cargo test` output and count.
- [ ] Full `cargo contract build --release` output.
- [ ] Artifact paths and byte sizes.
- [ ] SHA-256 for Wasm and metadata.
- [ ] Metadata review for messages, selectors, events and topics.
- [ ] Compatible Contracts-pallet integration test results.

## 5. Limitations

A local ink! unit test does not prove PortalDot Mainnet compatibility, chain-level revert/rollback, gas/weight requirements, audit status, or successful deployment. No audit or Mainnet deployment is claimed in this report.
