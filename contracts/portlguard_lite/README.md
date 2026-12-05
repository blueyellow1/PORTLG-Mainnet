# PORTLGuardLite (ink!)

This folder contains the ink! implementation of the single PORTLG on-chain contract.

## Scope

- Deployer becomes owner.
- Owner-only `pause()` and `unpause()`.
- `paused()` and `owner()` read-only messages.
- `protected_action()` is rejected while paused.
- A successful protected action emits `SecurityAlert(user, "Protected action executed")`.
- No guardian, swap, deposit, withdrawal, or fund-transfer feature is included.

## Build and test

Run these from this folder after the compatible Rust/ink!/cargo-contract toolchain has been confirmed:

```bash
cargo check
cargo test
cargo contract build --release
```

Do not mark the contract as tested or deployable until the actual command output is reviewed and the PortalDot Mainnet runtime compatibility checks pass.
