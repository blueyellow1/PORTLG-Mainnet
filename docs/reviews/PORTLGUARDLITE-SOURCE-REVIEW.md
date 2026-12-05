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
6. Confirm the expected failure semantics for non-owner calls and calls while paused. An ink! method returning a Rust `Result` must be checked against the intended transaction failure/revert behavior, not assumed equivalent.
7. Strengthen event tests to inspect event topics and encoded data, not just the number of events.
8. Compile and run the unit tests with a pinned, compatible toolchain. No compilation or test result is claimed in this review.

## 4. PortalDot Mainnet documentation evidence

The published PortalDot developer documentation currently lists:
- Mainnet WebSocket endpoint: `wss://mainnet.portaldot.io`.
- SS58 format: `42`.
- Native token symbol: `POT` and decimals: `14`.
- A Python SDK example that uses `Contracts` storage, uploads Wasm, deploys an ink! contract, performs a dry-run/read, and executes a message.

These are legacy developer-documentation indicators for an ink!/contracts workflow, but they must **not** be treated as proof that the current Mainnet (or the newer PortalDot 3.0 Mainnet) already supports that workflow. A recent PortalDot social post indexed in search describes native WASM/ink! smart contracts as a capability that the 3.0 Mainnet will introduce, with documentation to follow after the update. This creates a critical version distinction: the older documented endpoint and its contract examples may refer to an earlier network/runtime. Before any build target or deployment, obtain an official current 3.0 Mainnet launch/runtime notice, its exact RPC and chain identity, runtime/spec version, Contracts pallet availability, and supported ink!/Wasm version. The live chain metadata must match those official details. Until then, **Mainnet contract deployment compatibility is BLOCKED**.

Never copy the documentation's development mnemonic examples (such as `//Alice`) into a Mainnet workflow.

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
