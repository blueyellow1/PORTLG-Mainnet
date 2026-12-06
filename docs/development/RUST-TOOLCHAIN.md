# Rust and ink! Toolchain Record

## Previously used successful Colab setup

| Component | Recorded version / target | Status |
|---|---|---|
| Rust | 1.86.0 | Used for recorded build |
| Cargo | 1.86.0 series | Used for recorded build |
| cargo-contract | 5.0.3 | Reported installed |
| ink! | 5.1.1 | Cargo dependency |
| Wasm target | wasm32-unknown-unknown | Installed |
| rust-src | installed | Reported |
| clippy | installed | Reported |

Rust 1.98.1 was attempted first and dependency compilation failed in trie-db due to a type-inference/never-type fallback issue. Rust 1.86.0 was then used for the successful recorded run.

## Reproducibility rule

This is a record of the prior environment, not a declaration that it is supported by PortalDot Mainnet. Before release:
1. Confirm the target runtime uses `pallet-contracts`.
2. Confirm its supported ink! and Wasm toolchain.
3. Pin the exact toolchain in repository configuration only after compatibility is established.
4. Re-run all checks on the exact commit intended for deployment.
5. Capture version output and artifact checksums.

Do not silently upgrade Rust, ink!, cargo-contract, or the runtime target between the tested commit and deployment.
