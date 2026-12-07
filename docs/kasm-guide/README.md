# Build PORTLG — Mainnet Engineering Guide

**Status:** Step-by-step engineering guide in progress. This guide does not certify PortalDot Mainnet compatibility or authorize deployment.

## Purpose

This guide organizes the Build PORTLG workflow for Mainnet. It uses the supplied technical reference documents as background, while all project steps, instructions and progress labels use the name Build PORTLG: explain the concept, identify the files, show the commands, state the expected result, document common failures, and define a completion check before moving forward.

Each numbered step will have its own document. Related source code, tests, scripts, evidence, and deployment records remain in their appropriate project folders.

## Build PORTLG learning and engineering sequence

| Step | Document | Scope | Gate |
|---|---|---|---|
| 01 | [Project foundation and architecture](01-project-foundation.md) | Repository map, scope, source-of-truth rules, development sequence | Repository structure and scope agreed |
| 02 | 02-toolchain-and-ink-version.md | Rust, cargo-contract, ink! version and reproducible toolchain | Runtime/toolchain compatibility evidence |
| 03 | 03-contract-structure.md | Crate layout, contract module, constructor and storage | Source structure reviewed |
| 04 | 04-storage-and-state.md | Owner and paused state | Storage design reviewed |
| 05 | 05-messages-and-functions.md | owner, paused, pause, unpause, protected_action | Message behavior reviewed |
| 06 | 06-access-control.md | Owner authorization and state transitions | Authorization tests pass |
| 07 | 07-errors-and-events.md | Error types, event fields, topics and selectors | Metadata and event behavior reviewed |
| 08 | 08-unit-testing.md | Unit and edge-case tests | Test output captured |
| 09 | 09-build-and-artifacts.md | Release build, contract bundle and metadata | Reproducible build captured |
| 10 | 10-wasm-validation.md | Wasm target/features/size validation | Validator accepts exact artifact |
| 11 | 11-mainnet-runtime-compatibility.md | PortalDot runtime, Contracts pallet and host functions | Official compatibility evidence |
| 12 | 12-upload-code.md | Code upload lifecycle, if supported | Read-only checks and upload plan approved |
| 13 | 13-instantiate-contract.md | Constructor, endowment, gas/weight and address | Dry-run and deployment approval |
| 14 | 14-contract-interaction.md | Read and write contract messages | Calls verified against deployed metadata |
| 15 | 15-upgrade-and-migration.md | Upgrade/migration lifecycle, if supported | Upgrade design and recovery plan |
| 16 | 16-termination-and-cleanup.md | Termination/removal lifecycle, if supported | Explicit lifecycle approval |
| 17 | 17-security-review-and-release.md | Threat model, key handling, evidence and release gates | Security/release sign-off |

Documents will be added as their steps are reached; a listed future document is a planned deliverable, not evidence that the task is implemented.

## Project-wide rules

1. Do not mix source code or dependencies from different ink! major versions in one crate.
2. Keep the existing ink! 5.x crate intact until the PortalDot runtime evidence establishes the target version.
3. Treat the supplied ink! 3.0.0-rc4 files as a separate reference/draft, not as a proven Mainnet requirement.
4. Never infer runtime support from a community report alone.
5. Never submit a Mainnet transaction during setup, build, test, or read-only compatibility checks.
6. Never put seed phrases, private keys, mnemonics, passwords, or secret environment files in GitHub or chat.
7. Record exact commands, tool versions, output, artifact paths and checksums for every completed build.
8. Mark every feature as implemented, planned, blocked, or verified. Do not describe planned work as live.
9. Keep Bridge rewards off-chain and separate from the current PORTLGuardLite contract unless a later approved design changes this boundary.
10. Do not add DEX swaps as a prerequisite or feature.

## Completion record

For every numbered step, record:
- Objective and scope.
- Files created or changed.
- Prerequisites and exact commands.
- Expected output.
- Actual output and evidence location.
- Known errors and resolution.
- Acceptance checklist and final status.

## Current status

- Step 01: accepted by project owner; documentation created.
- Step 02: investigation in progress; ink! target version remains **UNCONFIRMED for PortalDot Mainnet**.
- Existing canonical contract crate: `contracts/portlguard_lite/`, currently configured for ink! 5.1.1.
- Supplied legacy ink! 3.0.0-rc4 material: retained as a separate reference until official runtime evidence is obtained.
- Mainnet deployment: **NOT PERFORMED**.
