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

## 2. Differences between the two ink! drafts

| Area | Root `lib.rs` on main | New contract draft | Review |
|---|---|---|---|
| Paused getter | `is_paused()` | `paused()` | Must compare with original ABI/spec; do not silently choose one. |
| Protected action | Increments `action_count` | Emits `SecurityAlert` only | This is a behavior change; original Solidity source must decide. |
| SecurityAlert | TODO / absent | Event with one String field | Exact Solidity event signature and indexed fields must be confirmed. |
| Paused / Unpaused events | Present | Present | Confirm whether these events exist in the Solidity contract; otherwise document intentional extension. |
| Unit tests | 5 | 8 | Event tests currently check event count, not decoded event signature/data. |

## 3. Issues to resolve before changing the contract

1. Obtain the original Solidity `PORTLGuardLite` source (including event declarations and all function bodies).
2. Confirm whether the public getter is `paused()` or `is_paused()`.
3. Confirm whether `protectedAction` only emits `SecurityAlert`, changes a counter, or performs another action.
4. Confirm exact event signature, argument types, and indexed/topic fields.
5. Confirm whether pause/unpause events are part of the intended external behavior.
6. The KASM guide explains that an ink! message returning `Err` makes the `Contracts.call` execution fail and rolls back the transaction and emitted events. The implementation and tests must verify this transaction-level behavior for non-owner calls and calls while paused.
7. Strengthen event tests to inspect event topics and encoded data, not just the number of events.
8. Compile and run the unit tests with a pinned, compatible toolchain. No compilation or test result is claimed in this review.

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

The companion `CHATGPT-COLAB-GUIDE.md` confirms the intended project workflow: build and test the PORTLG ink! contract in Colab, use placeholders until official Mainnet connection details are confirmed, dry-run before sending transactions, and never use development accounts such as `//Alice` on Mainnet.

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
