# PORTLGuardLite Test Plan

**Status:** TEST SPECIFICATION — NOT EXECUTED  
**Contract:** `contracts/portlguard_lite`  
**Behavioral reference:** [Original Solidity PORTLGuardLite](https://github.com/blueyellow1/portaldot-hackathon-2026-portlg-wilkris/blob/main/contracts/PORTLGuardLite.sol)

This plan separates Rust unit tests from Contracts-pallet integration tests. A test is not marked PASS until its actual output and, for chain tests, transaction evidence are recorded.

## 1. Unit test acceptance

| ID | Setup / call | Expected result |
|---|---|---|
| UT-01 | Construct contract | owner equals deployer; paused is false |
| UT-02 | Owner calls pause while active | success; paused becomes true |
| UT-03 | Non-owner calls pause | `NotOwner`; paused remains unchanged |
| UT-04 | Owner calls pause twice | second call returns `AlreadyPaused`; state remains paused |
| UT-05 | Owner calls unpause while active | `NotPaused`; state remains active |
| UT-06 | Owner pauses, then unpauses | success; paused becomes false |
| UT-07 | Non-owner calls unpause while paused | `NotOwner`; state remains paused |
| UT-08 | protected_action while active | success; emits one SecurityAlert with caller and action |
| UT-09 | protected_action while paused | `ContractPaused`; no SecurityAlert emitted |
| UT-10 | pause then unpause | emits Paused(by) then Unpaused(by) |
| UT-11 | successful protected_action | SecurityAlert.user equals caller; action equals exact string |
| UT-12 | unauthorized and invalid state transitions | no unintended state changes |
| UT-13 | invalid calls in unit environment | no success events emitted by rejected calls |
| UT-14 | protected_action while paused | no SecurityAlert emitted |
| UT-15 | non-owner attempts unpause while paused | paused state remains true |

## 2. Contracts-pallet integration tests

Run these only against a local/test Contracts-pallet node that matches the target ink! toolchain. Do not use a Mainnet account or real funds for test execution.

| ID | Action | Required evidence |
|---|---|---|
| IT-01 | Upload contract code | upload extrinsic success, code hash, block and event |
| IT-02 | Instantiate | instantiate extrinsic success, contract address, owner query and paused query |
| IT-03 | Query owner/paused | decoded values match constructor state |
| IT-04 | Submit owner pause | transaction success; storage shows paused=true; Paused event decoded |
| IT-05 | Submit non-owner pause | Contracts call fails; state remains unchanged |
| IT-06 | Submit protected_action while paused | Contracts call fails; no SecurityAlert event |
| IT-07 | Submit owner unpause | transaction success; storage shows paused=false; Unpaused event decoded |
| IT-08 | Submit protected_action while active | transaction success; SecurityAlert decoded with caller and exact action |
| IT-09 | Repeat invalid transitions | transaction failure and storage/event rollback verified |
| IT-10 | Inspect metadata | event names, field order/types, topics and message selectors recorded |

## 3. Event compatibility requirements

The original Solidity contract declares:
- `SecurityAlert(address indexed user, string action)`
- `Paused(address indexed by)`
- `Unpaused(address indexed by)`

The ink! metadata must be inspected after compilation. Verify the indexed account fields are represented as topics and the action string is decoded correctly. Do not infer event compatibility from event count alone.

## 4. Failure / rollback requirements

The Rust unit tests may call contract methods directly and inspect their returned `Result`. That alone does not prove the Contracts pallet reports a failed call or rolls back storage and events.

For each rejected integration call:
1. Capture the Contracts call result and error.
2. Query the relevant storage state before and after.
3. Inspect emitted events for the failed transaction.
4. Confirm no partial state update or success event remains.

The KASM guide describes `Err` from an ink! message as a failed Contracts call with transaction changes rolled back. Confirm that behavior with the actual compatible node and toolchain before marking these tests PASS.

## 5. Evidence log

| Test ID | Status | Toolchain / node | Evidence (output, tx, block, metadata) | Date |
|---|---|---|---|---|
| UT-01–UT-15 | NOT RUN — source tests drafted; execution pending | — | — | — |
| IT-01–IT-10 | BLOCKED pending compatible local Contracts node | — | — | — |

## 6. Safety

- Never use `//Alice` or development keys on Mainnet.
- Never paste a seed phrase, private key, or wallet backup into Colab, GitHub, or ChatGPT.
- Do not deploy to Mainnet until local tests pass, metadata is reviewed, and official Mainnet runtime details are confirmed.
- No test status may be changed to PASS without its actual output/evidence.
