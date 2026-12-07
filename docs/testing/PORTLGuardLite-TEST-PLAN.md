# PORTLGuardLite Test Plan

**Status:** TEST SPECIFICATION — CURRENT SOURCE UNIT TESTS NOT YET RE-RUN ON THIS BRANCH  
**Contract:** `contracts/portlguard_lite`  
**Behavioral reference:** [Original Solidity PORTLGuardLite](https://github.com/blueyellow1/portaldot-hackathon-2026-portlg-wilkris/blob/main/contracts/PORTLGuardLite.sol)

This plan separates Rust unit tests from Contracts-pallet integration tests. A test is not marked PASS until its actual output and, for chain tests, transaction evidence are recorded.

## 1. Unit tests currently present in source

The current `src/lib.rs` contains 11 ink! unit tests:

| Test | Expected behavior |
|---|---|
| `constructor_sets_deployer_as_owner_and_starts_unpaused` | Owner equals deployer; paused is false |
| `only_owner_can_pause_and_unpause` | Non-owner cannot pause/unpause |
| `double_pause_and_double_unpause_are_rejected` | Invalid repeated transitions return errors |
| `non_owner_cannot_change_paused_state` | Unauthorized unpause leaves paused state unchanged |
| `protected_action_works_when_active` | Active protected action succeeds |
| `protected_action_blocked_when_paused` | Paused protected action returns ContractPaused |
| `protected_action_works_after_unpause` | Protected action works after unpause |
| `protected_action_emits_security_alert` | Successful action records an event |
| `pause_and_unpause_emit_events` | Pause/unpause record events |
| `failed_calls_do_not_emit_success_events_in_unit_environment` | Rejected calls do not emit success events in unit environment |
| `paused_protected_action_does_not_emit_security_alert` | Rejected protected action does not emit SecurityAlert |

**Important:** These tests exist in source; this document does not claim that the current 11-test suite has been rerun successfully on the latest branch commit. Event field/topic decoding must be asserted explicitly in future tests; event count alone is not sufficient.

## 2. Contracts-pallet integration tests

Run these only against a local/test Contracts-pallet node that matches the target ink! toolchain. Do not use a Mainnet account or real funds for test execution.

| ID | Action | Required evidence |
|---|---|---|
| IT-01 | Upload contract code | upload extrinsic success, code hash, block and event |
| IT-02 | Instantiate | instantiate success, contract address, owner query and paused query |
| IT-03 | Query owner/paused | decoded values match constructor state |
| IT-04 | Submit owner pause | transaction success; storage shows paused=true; Paused event decoded |
| IT-05 | Submit non-owner pause | Contracts call fails; state remains unchanged |
| IT-06 | Submit protected_action while paused | Contracts call fails; no SecurityAlert event |
| IT-07 | Submit owner unpause | transaction success; storage shows paused=false; Unpaused event decoded |
| IT-08 | Submit protected_action while active | transaction success; SecurityAlert decoded with caller and exact action |
| IT-09 | Repeat invalid transitions | transaction failure and storage/event rollback verified |
| IT-10 | Inspect metadata | event names, field order/types, topics and message selectors recorded |

## 3. Event compatibility requirements

The original Solidity contract reference declares:
- `SecurityAlert(address indexed user, string action)`
- `Paused(address indexed by)`
- `Unpaused(address indexed by)`

Inspect generated ink! metadata after compilation. Verify indexed account fields are represented as topics and the action string is decoded correctly. Do not infer event compatibility from event count alone.

## 4. Failure / rollback requirements

Rust unit tests may call contract methods directly and inspect returned `Result`. That alone does not prove the Contracts pallet reports a failed call or rolls back storage and events.

For each rejected integration call:
1. Capture the Contracts call result and error.
2. Query relevant storage state before and after.
3. Inspect emitted events for the failed transaction.
4. Confirm no partial state update or success event remains.

The KASM guide describes `Err` from an ink! message as a failed Contracts call with transaction changes rolled back. Confirm this with the actual compatible node and toolchain before marking these tests PASS.

## 5. Evidence log

| Test suite | Status | Toolchain / node | Evidence | Date |
|---|---|---|---|---|
| Current 11 ink! unit tests | NOT RE-RUN on current branch revision | Rust 1.86.0 previously used; exact rerun pending | Capture full cargo test output and commit SHA | Pending |
| IT-01–IT-10 | BLOCKED pending compatible local Contracts node | — | — | — |

## 6. Safety

- Never use `//Alice` or development keys on Mainnet.
- Never paste a seed phrase, private key, or wallet backup into Colab, GitHub, or chat.
- Do not deploy to Mainnet until local tests pass, metadata is reviewed, and official Mainnet runtime details are confirmed.
- No test status may be changed to PASS without its actual output/evidence.
