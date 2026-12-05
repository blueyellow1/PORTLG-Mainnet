# PORTLGuardLite (ink!)

This folder contains the draft ink! implementation of PORTLG's single intended on-chain contract.

## Current draft scope

- Deployer becomes owner.
- Owner-only `pause()` and `unpause()`.
- `paused()` and `owner()` read-only messages.
- `protected_action()` is rejected while paused.
- A successful protected action emits a `SecurityAlert` event with the message `Protected action executed`.

**Important:** The event field layout and the additional `Paused` / `Unpaused` events have not yet been checked against the original Solidity source. Do not treat this draft as ABI-equivalent until that comparison is complete.

## Build and test

Run these from this folder only after the compatible Rust, ink!, and cargo-contract toolchain has been confirmed:

```bash
cargo check
cargo test
cargo contract build --release
```

No build or test result has been claimed yet. Do not upload or instantiate on Mainnet until the compatibility and release gates in the deployment runbook are satisfied.
