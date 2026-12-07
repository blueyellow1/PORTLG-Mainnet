# PORTLGuardLite Test Plan

**Status:** 11 LOCAL UNIT TESTS PASSED IN GITHUB ACTIONS; CONTRACTS-PALLET INTEGRATION TESTS PENDING  
**Contract:** `contracts/portlguard_lite`  
**Tested commit:** [`8c44f8ac51b3e097b14531897e3afb98033b748c`](https://github.com/blueyellow1/PORTLG-Mainnet/commit/8c44f8ac51b3e097b14531897e3afb98033b748c)  
**CI evidence:** [GitHub Actions run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756)

## 1. Automated unit-test result

GitHub Actions ran `cargo check` and `cargo test` using Rust 1.86.0. Both commands completed successfully. The test output reported **11 passed, 0 failed**.

| Test | Expected behavior | Result |
|---|---|---|
| `protected_action_works_when_active` | Active protected action succeeds | PASS |
| `protected_action_blocked_when_paused` | Paused protected action returns ContractPaused | PASS |
| `protected_action_works_after_unpause` | Protected action works after unpause | PASS |
| `only_owner_can_pause_and_unpause` | Non-owner cannot pause/unpause | PASS |
| `double_pause_and_double_unpause_are_rejected` | Invalid repeated transitions return errors | PASS |
| `protected_action_emits_security_alert` | Successful action records an event | PASS |
| `pause_and_unpause_emit_events` | Pause/unpause record events | PASS |
| `failed_calls_do_not_emit_success_events_in_unit_environment` | Rejected calls do not emit success events in unit environment | PASS |
| `paused_protected_action_does_not_emit_security_alert` | Rejected protected action does not emit SecurityAlert | PASS |
| `constructor_sets_deployer_as_owner_and_starts_unpaused` | Owner equals deployer; paused is false | PASS |
| `non_owner_cannot_change_paused_state` | Unauthorized state change is rejected | PASS |

Evidence: [GitHub Actions run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756), tested commit `8c44f8ac51b3e097b14531897e3afb98033b748c`.

These are local/off-chain ink! unit tests. They do not establish exact encoded event topics or Contracts-pallet transaction rollback.

## 2. Contracts-pallet integration tests — pending

Run against a compatible local/test Contracts-pallet node, never with Mainnet funds.

| ID | Action | Required evidence | Status |
|---|---|---|---|
| IT-01 | Upload contract code | upload extrinsic success, code hash, block and event | PENDING |
| IT-02 | Instantiate | contract address, owner query and paused query | PENDING |
| IT-03 | Query owner/paused | decoded values match constructor state | PENDING |
| IT-04 | Owner pause | paused=true and Paused event decoded | PENDING |
| IT-05 | Non-owner pause | call fails; state unchanged | PENDING |
| IT-06 | protected_action while paused | call fails; no SecurityAlert remains | PENDING |
| IT-07 | Owner unpause | paused=false and Unpaused event decoded | PENDING |
| IT-08 | protected_action while active | call succeeds; SecurityAlert decoded | PENDING |
| IT-09 | Invalid transition rollback | storage and events unchanged after rejected transaction | PENDING |
| IT-10 | Metadata compatibility | selectors, event fields and topics inspected | PENDING |

## 3. Event compatibility

The original Solidity reference declares:
- `SecurityAlert(address indexed user, string action)`
- `Paused(address indexed by)`
- `Unpaused(address indexed by)`

Inspect generated ink! metadata after release compilation. Verify indexed account fields are represented as topics and action string is decoded correctly. Event count alone is insufficient.

## 4. Failure and rollback

Unit tests directly invoke Rust methods and inspect returned `Result`. This does not prove how a Contracts-pallet transaction behaves. For each rejected integration call:
1. Capture the Contracts call result and error.
2. Query relevant storage before and after.
3. Inspect events associated with the failed transaction.
4. Confirm no partial state update or success event remains.

## 5. Evidence log

| Test suite | Status | Evidence |
|---|---|---|
| Current 11 ink! unit tests | PASS — 11 passed, 0 failed | [CI run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756) |
| `cargo check` | PASS | [CI run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756) |
| Release contract build | PENDING | Current-commit Colab/build log required |
| IT-01–IT-10 | PENDING | Compatible local Contracts-pallet node required |

## 6. Safety

Never use `//Alice` or development keys on Mainnet. Never paste a seed phrase, private key or wallet backup into GitHub, Colab or chat. Do not deploy until release build, metadata, integration tests and official runtime compatibility are reviewed.
