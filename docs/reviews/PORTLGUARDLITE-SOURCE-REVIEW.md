# PORTLGuardLite Source Review — Mainnet Draft

**Review status:** IN PROGRESS  
**Build status:** NOT RUN  
**Mainnet deployment status:** BLOCKED

## Files reviewed

- `contracts/portlguard_lite/Cargo.toml`
- `contracts/portlguard_lite/src/lib.rs`
- `contracts/portlguard_lite/README.md`

## Confirmed in the current draft

- ink! dependency is pinned to `5.1.1`.
- Storage currently contains `owner` and `paused`.
- Constructor assigns the caller as owner and starts unpaused.
- `pause()` and `unpause()` check the caller against owner.
- `protected_action()` refuses to run when paused.
- A successful protected action emits a `SecurityAlert` message.
- Eight unit tests are written, but none is marked as passed because no compiler/test output has been captured.

## Items that must be resolved before acceptance

### 1. Compare with the original Solidity source

The original Solidity source file is not currently present in this branch. Therefore exact parity cannot yet be asserted for:
- event names, fields, indexed topics, and event payloads;
- revert conditions and error messages;
- state variables and visibility;
- function signatures and return behavior;
- ownership behavior and any edge cases.

The draft emits `Paused` and `Unpaused` events as well as `SecurityAlert`. Confirm their exact definitions against the original Solidity contract before finalizing.

### 2. Error semantics need an explicit decision

The current ink! messages return `Result<(), Error>`. This encodes an application-level error result. It must not automatically be described as identical to Solidity's `require(...)` revert behavior. Decide whether the intended user-facing behavior is simply a returned error value or an actual contract execution revert, then test that behavior on a compatible contracts node.

### 3. Ownership policy

The current draft has no ownership-transfer message. Confirm whether the original contract intentionally has immutable ownership. Do not add owner transfer or admin roles without an explicit security design decision.

### 4. Event payload test

The current event test checks only the number of recorded events. Add assertions for the decoded event signature and message payload after confirming the correct ink! 5.1.1 testing API.

### 5. Compiler and runtime compatibility

The dependency version alone does not establish that PortalDot Mainnet supports this exact ink! contract. Pin compatible Rust, cargo-contract, and target toolchain versions only after checking current Mainnet runtime metadata and official network guidance.

## Evidence references

- ink! v5 documentation describes `cargo contract build` as producing Wasm and metadata bundled into a `.contract` artifact: https://use.ink/docs/v5/cargo-contract-cli/
- ink! v5 documentation explains that `pallet-contracts` executes ink! contracts compiled to Wasm: https://use.ink/docs/v5/how-it-works/
- ink! v5 contract verification guidance recommends verifiable builds and describes matching a deployed contract to its source and metadata: https://use.ink/docs/v5/basics/verification/contract-verification/
- PortalDot developer documentation includes an ink! contract interfacing guide and a Mainnet endpoint example. This is useful evidence that PortalDot documents ink! interaction, but it does not by itself prove the current Mainnet runtime configuration, supported ink! version, or deployment permissions: https://portaldot-dev.readthedocs.io/en/latest/python-sdk/usage/ink-contract-interfacing.html

## Next acceptance step

Obtain the original Solidity `PORTLGuardLite` source and compare it line-by-line with this ink! draft. Then run `cargo check`, `cargo test`, and `cargo contract build --release` in a pinned, compatible environment and save the actual output.
