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

The crate manifest is `Cargo.toml`; source is `src/lib.rs`.

From this folder:

```bash
cargo check
cargo test
cargo contract build --release
```

The toolchain must be pinned to a version confirmed compatible with the target Contracts runtime. See [toolchain notes](../../docs/development/RUST-TOOLCHAIN.md) and the [deployment runbook](../../docs/deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md).

## Test status

The current source contains 11 ink! unit tests. A previously recorded Colab run reported 5 tests passing, but that result has not yet been tied to this exact source revision. Re-run the complete suite on this branch and record the output before marking this revision verified.

## Known release gates

- Compare event metadata/topics and selectors against the original Solidity contract.
- Verify failed message calls and transaction rollback on a compatible Contracts-pallet node.
- Verify PortalDot Mainnet runtime and ink! compatibility.
- Record Wasm and metadata hashes.
- Complete independent security review.

This contract is a development draft. It is not audited or deployed.
