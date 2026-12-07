# PORTLGuardLite — ink! contract

This folder contains the Rust/ink! implementation of the single intended PORTLG on-chain contract.

## Current source interface

- Constructor: `new()`; deployer becomes owner and initial paused state is false.
- Read-only messages: `owner()`, `paused()`.
- Owner-only state changes: `pause()`, `unpause()`.
- Protected message: `protected_action()`; rejected while paused.
- Events: `Paused(by)`, `Unpaused(by)`, and `SecurityAlert(user, action)`.
- Errors: `NotOwner`, `AlreadyPaused`, `NotPaused`, `ContractPaused`.

A successful protected action emits the string `Protected action executed`. It does not move funds, maintain an action counter, or implement credit enforcement. Bridge points and reward redemption are not implemented in this contract.

## Build layout

The canonical crate manifest is `Cargo.toml`; source is `src/lib.rs`.

From this folder:

```bash
cargo check
cargo test
cargo contract build --release
```

The toolchain is pinned in the repository root. Its compatibility with PortalDot Mainnet is still unconfirmed. See [Build PORTLG](../../docs/portlg-build/README.md), [toolchain notes](../../docs/development/RUST-TOOLCHAIN.md), and the [deployment runbook](../../docs/deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md).

## Test status

<badge>CI passed</badge>

On commit [`8c44f8a`](https://github.com/blueyellow1/PORTLG-Mainnet/commit/8c44f8ac51b3e097b14531897e3afb98033b748c), GitHub Actions completed both `cargo check` and `cargo test` successfully using Rust 1.86.0. The unit test suite reported **11 passed, 0 failed**. [View the run](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756).

This confirms Rust compilation and off-chain ink! unit tests for that commit. It does not confirm a `cargo contract build --release`, PortalDot runtime compatibility, Contracts-pallet integration, chain-level rollback, or deployment.

## Known release gates

- Compare event metadata/topics and selectors against the original Solidity contract.
- Verify failed message calls and transaction rollback on a compatible Contracts-pallet node.
- Verify PortalDot Mainnet runtime and ink! compatibility.
- Build release Wasm/metadata and record hashes.
- Complete independent security review.

This contract is a development draft. It is not audited or deployed.
