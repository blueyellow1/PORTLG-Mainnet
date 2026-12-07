# PORTLGuardLite Source Review

**Status:** IN PROGRESS — source parity and Mainnet runtime verification are not complete.
**Reviewed branch:** `work/portlg-mainnet-foundation`

## 1. Files inspected

- Root `lib.rs` on `main` — original ink! draft.
- `contracts/portlguard_lite/src/lib.rs` on `work/portlg-mainnet-foundation` — newer ink! draft.
- `contracts/portlguard_lite/Cargo.toml`.
- `contracts/portlguard_lite/README.md`.
- `docs/deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md`.

The complete original Solidity source was not present in the inspected files. Therefore this review cannot certify Solidity-to-ink! parity.

## 2. Original Solidity specification located

The original Solidity contract was located in the user's earlier PORTLG hackathon repository:

- Source: https://github.com/blueyellow1/portaldot-hackathon-2026-portlg-wilkris/blob/main/contracts/PORTLGuardLite.sol
- Solidity pragma: `^0.8.20`
- Contract: `PORTLGuardLite`

The source defines:
- `owner` as a public address set to the deployer in the constructor.
- `paused` as a public boolean, initially false.
- `pause()`: owner-only; rejects if already paused; sets paused true; emits `Paused(msg.sender)`.
- `unpause()`: owner-only; rejects if not paused; sets paused false; emits `Unpaused(msg.sender)`.
- `protectedAction()`: rejects while paused; emits `SecurityAlert(msg.sender, "Protected action executed")`.
- `SecurityAlert` has an indexed `user` address and a string `action`.
- `Paused` and `Unpaused` each have an indexed `by` address.
- Solidity revert messages: `Not authorized`, `Already paused`, `Not paused`, and `Contract is paused`.

This is now the behavioral reference for the ink! port. It is an earlier PORTLG project repository rather than a file already stored in PORTLG-Mainnet; the source link is retained here so the comparison remains traceable.

## 3. Solidity-to-ink! comparison

| Solidity behavior | ink! draft | Status |
|---|---|---|
| `owner` public getter | `owner()` | MATCH in behavior |
| `paused` public getter | `paused()` | MATCH in behavior |
| Constructor sets owner to deployer; paused defaults false | `new()` sets caller and false | MATCH in behavior |
| Owner-only pause; reject if already paused | `pause()` checks owner/state and returns `Err` | LOGIC MATCH; transaction revert must be confirmed by E2E |
| Owner-only unpause; reject if not paused | `unpause()` checks owner/state and returns `Err` | LOGIC MATCH; transaction revert must be confirmed by E2E |
| protectedAction rejects while paused | `protected_action()` checks paused | LOGIC MATCH; transaction revert must be confirmed by E2E |
| SecurityAlert(user indexed, action string) | SecurityAlert(user topic, action string) | Updated to MATCH field shape; verify generated metadata/topics |
| Paused(by indexed) / Unpaused(by indexed) | Corresponding ink! events with AccountId topic | MATCH in field intent; verify generated metadata/topics |
| Solidity revert reason strings | ink! Error enum variants | NOT BYTE/FOR-BYTE EQUIVALENT; user-facing error encoding differs |

**Important:** Rust unit tests that call a message directly and receive `Err` do not alone prove the chain-level revert behavior. The KASM guide states that an ink! message returning `Err` causes the Contracts call to fail and roll back its transaction/events. We must confirm this with an E2E test against a compatible contracts node, including storage rollback and no emitted events for rejected calls.

## 3. Issues to resolve before changing the contract

1. Preserve and use the located original Solidity source linked above as the behavioral reference.
2. Keep the public getter as `paused()` to match the Solidity public state variable.
3. Keep `protected_action()` limited to emitting the SecurityAlert event; the original Solidity source has no counter or fund movement.
4. Confirm generated ink! metadata and topics match SecurityAlert(user indexed, action), Paused(by indexed), and Unpaused(by indexed).
5. Confirm whether pause/unpause events are part of the intended external behavior.
6. The KASM guide explains that an ink! message returning `Err` makes the `Contracts.call` execution fail and rolls back the transaction and emitted events. The implementation and tests must verify this transaction-level behavior for non-owner calls and calls while paused.
7. Strengthen event tests to inspect event topics and encoded data, not just the number of events.
8. Compile and run unit and E2E tests with a pinned, compatible toolchain. A historical Colab run was reported for the earlier root-level crate, but it is not evidence for the current canonical crate under `contracts/portlguard_lite/`. The current canonical crate must be rebuilt and retested on the exact release commit.

## 4. PortalDot documentation supplied with this repository

The repository contains the user-supplied **Building KASM Applications** guide in Markdown, DOCX, and PDF form. The Markdown guide has been inspected. It provides the technical basis for choosing the KASM / ink! / Wasm / `pallet-contracts` implementation route and for the lifecycle we will follow.

The guide explicitly documents:

| Required area | Documented approach |
|---|---|
| Contract language and runtime | Rust + ink! 5.x, compiled to Wasm for `pallet-contracts` |
| Build | Rust toolchain, `wasm32-unknown-unknown`, `cargo-contract`, `cargo contract build --release` |
| Upload | Upload the compiled Wasm contract code |
| Instantiate | Create the contract instance using its constructor |
| Execute | Read/query messages with dry-run and submit state-changing calls as transactions |
| Node interaction | Contracts RPC / `pallet-contracts` extrinsics and PortalDot Node Console |
| Host/runtime considerations | Contract execution uses the chain's Wasm contract environment and runtime-provided host functions |
| Lifecycle and maintenance | The guide's later sections cover contract management, access control, events, errors, and upgrade / migration / termination concepts |

The archived Colab setup note is retained at `docs/archive/LEGACY-COLAB-SETUP-NOTES.md`; it contains obsolete testnet assumptions and must not be used as the current build procedure. The maintained workflow is in `notebooks/PORTLG-MAINNET-BUILD-AND-TEST.ipynb`.on details are confirmed, dry-run before sending transactions, and never use development accounts such as `//Alice` on Mainnet.

**Decision:** We will follow these repository guides as the project's approved engineering procedure. The contract-development path is therefore ink! / Rust / Wasm / `pallet-contracts`; we will not switch to Solidity/EVM or introduce another contract without an explicit design decision.

**Important distinction:** A development guide establishes the intended workflow and technical design. It does not, by itself, prove that a particular live Mainnet endpoint currently exposes the required Contracts pallet or supports the exact ink! and Wasm versions in our manifest. Before Mainnet upload or instantiation, we must match the guide to the current Mainnet runtime metadata and official network details. This is a deployment verification gate, not a reason to discard the supplied guide or restart the architecture decision.

Never copy development mnemonic examples (such as `//Alice`) into a Mainnet workflow.

## 5. Toolchain notes

The ink! v5 documentation itself warns that it is outdated and states ink! is no longer actively maintained/developed since January 2026. This is a maintenance and compatibility risk that must be considered when choosing the toolchain. Do not upgrade to ink! v6 automatically: first establish whether PortalDot's runtime supports the ABI and execution model required by that version.

The official ink! documentation describes `cargo contract build` as producing Wasm and metadata/bundle artifacts, and describes E2E tests as exercising a contract against a running node with its runtime and pallets. A local E2E node is not proof of PortalDot Mainnet compatibility; the target runtime must be tested or independently verified.

## 6. Current gate

**BLOCKED:** Do not treat the new ink! source as final, do not claim it compiles, and do not upload or instantiate it on Mainnet until:
- original Solidity source comparison is complete;
- the exact behavior and event ABI are agreed;
- toolchain and runtime compatibility are evidenced;
- actual build and test outputs are reviewed.

## References

- PortalDot Chain Info (legacy docs; do not assume it describes 3.0 Mainnet): https://portaldot-dev.readthedocs.io/en/latest/chain-info.html
- PortalDot SDK examples (legacy ink! upload/deploy/read/execute): https://portaldot-dev.readthedocs.io/en/latest/python-sdk/Examples.html
- Recent PortalDot 3.0 Mainnet smart-contract announcement as indexed: https://twstalker.com/PortaldotL0 (secondary mirror of the social post; seek the original official post and launch notice before relying on it)
- ink! v5 cargo-contract CLI documentation: https://use.ink/docs/v5/cargo-contract-cli/
- ink! v5 contract testing: https://use.ink/docs/v4/basics/contract-testing/
- ink! v5 contract verification: https://use.ink/docs/v5/basics/verification/contract-verification/
