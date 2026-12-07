# Step 01 — Project Foundation and Architecture

**Status:** Draft for review  
**Network:** PortalDot Mainnet target  
**Deployment:** Not performed  
**Prerequisite:** Existing PORTLG-Mainnet repository and the supplied KASM/ink! reference material

## 1. Objective

Establish a clear, reviewable repository structure and define what PORTLG does before changing contract code or attempting deployment.

This step follows the KASM-style documentation pattern: explain the purpose, show the project layout, identify the authoritative files, define the workflow, and give an acceptance checklist.

## 2. Product scope

### 2.1 Security Dashboard

- Present off-chain security analysis and pre-transaction checks.
- Clearly distinguish risk warnings from on-chain guarantees.
- Do not claim that PORTLGuardLite can inspect or freeze arbitrary wallets, unrelated contracts, or the PortalDot chain.

### 2.2 Market Dashboard

- Present PORTLG POT Market Cap and supported assets only from trustworthy, timestamped market-data sources.
- Do not invent a token price or market capitalization.
- Do not present testnet tPOT as a Mainnet token.

### 2.3 PORTLG Rewards

- Points and eligibility records are planned as off-chain services.
- Current intended eligible activity is verified PortalDot Bridge activity only.
- DEX swaps are excluded.
- Bridge integration is not implemented and remains blocked until official Mainnet availability, interface, event/indexer, and finality behavior are confirmed.
- Any points-to-token conversion, treasury budget, limits and claim rules require explicit approval before implementation.

## 3. On-chain contract boundary

The intended on-chain scope is one contract: **PORTLGuardLite**.

The current repository architecture describes these intended functions:

| Function/state | Intended behavior |
|---|---|
| `new()` | Sets deployer as owner and starts unpaused |
| `owner()` | Returns owner account |
| `paused()` | Returns pause state |
| `pause()` | Owner-only; rejects non-owner and already-paused calls |
| `unpause()` | Owner-only; rejects non-owner and already-active calls |
| `protected_action()` | Rejects calls while paused; emits SecurityAlert on success |

The contract does not move funds, perform swaps, account for Bridge rewards, or run the off-chain threat engine. Exact selectors, event encoding/topics, return/error behavior and parity with the original Solidity implementation must be checked against generated metadata and chain-level evidence.

## 4. Repository map

The current repository README identifies the following intended organization:

| Path | Responsibility |
|---|---|
| `contracts/` | Contract source, contract-specific instructions and tests |
| `docs/architecture/` | Product and technical architecture |
| `docs/development/` | Toolchain and build records |
| `docs/deployment/` | Mainnet readiness and deployment runbook |
| `docs/testing/` | Test plans and test evidence |
| `docs/security/` | Security review and release controls |
| `docs/bridge/` | PortalDot Bridge integration plan |
| `docs/reports/` | Engineering reports and status records |
| `guides/` | Reference guides grouped by technology |
| `notebooks/` | Reproducible Colab build/test notebook |
| `scripts/` | Project helper scripts |
| `evidence/` | Captured build, test and deployment evidence |
| `.github/workflows/` | Automated repository checks |
| `docs/kasm-guide/` | This numbered, KASM-style learning and engineering sequence |

Some folders are placeholders. Their existence does not prove a feature, test, integration or deployment is complete.

## 5. Source-of-truth and version separation

The repository currently has a canonical ink! 5.x crate at:

```text
contracts/portlguard_lite/
├── Cargo.toml
└── src/
    └── lib.rs
```

The inspected `Cargo.toml` pins `ink = 5.1.1`. The contract source uses the ink! 5 macro/API style.

The repository also retains root-level `Cargo.toml` and `lib.rs` as historical/reference files. The supplied alternative files describe ink! `3.0.0-rc4`, but the supplied README says its pallet-contracts claim comes from a community report and must be confirmed with the PortalDot team.

**Important:** The supplied ink! 3.0.0-rc4 `Cargo.toml` must not be combined with the existing ink! 5.x `lib.rs`. They are different API generations. Keep both sets separate until authoritative runtime evidence determines the target.

No decision that PortalDot Mainnet requires ink! 3 is approved by this step.

## 6. Development workflow

1. Establish the project structure and scope.
2. Verify the actual PortalDot Mainnet runtime and Contracts pallet capabilities using authoritative evidence.
3. Select a compatible Rust, ink! and cargo-contract toolchain.
4. Review contract behavior against the original Solidity implementation.
5. Implement or port the contract using only the selected ink! API generation.
6. Run unit tests and capture their actual output.
7. Build the release artifact and record metadata, Wasm size and checksum.
8. Validate the Wasm against the actual chain requirements.
9. Perform read-only compatibility checks and dry-run/weight/deposit estimation where supported.
10. Obtain explicit approval before any Mainnet upload or instantiation.
11. Verify deployed contract address, code hash, constructor state, events and calls if deployment is later authorized.

## 7. Safety and release gates

Do not proceed to a Mainnet upload or instantiation until all of the following are evidenced:

- Official confirmation of the PortalDot Mainnet Contracts pallet and supported ink!/Wasm compatibility.
- Exact supported extrinsics and their argument shapes.
- Gas/weight, endowment, storage-deposit and rent/tombstone requirements.
- Compatible toolchain pinned and reproducible.
- Current contract source compared with original Solidity behavior.
- Unit tests pass and output is saved.
- Wasm and metadata inspected; checksums recorded.
- Dry-run and deployment cost understood.
- Deployment account security and recovery plan reviewed.

Never share or commit signing secrets. Never use development accounts for Mainnet.

## 8. Step 01 acceptance checklist

- [x] Existing repository and canonical contract path inspected.
- [x] Product scope recorded.
- [x] On-chain/off-chain boundary recorded.
- [x] ink! 5.x and ink! 3.0.0-rc4 materials identified as separate.
- [x] Mainnet deployment explicitly marked as not performed.
- [ ] Project owner reviews and accepts this structure.
- [ ] Existing README status and test counts reconciled with the latest captured evidence.

## 9. Files referenced

- Root `README.md`
- `docs/architecture/PORTLG-MAINNET-ARCHITECTURE.md`
- `docs/bridge/PORTALDOT-BRIDGE-INTEGRATION.md`
- `contracts/portlguard_lite/Cargo.toml`
- `contracts/portlguard_lite/src/lib.rs`
- Supplied ink! 3.0.0-rc4 reference README and Cargo manifest

## 10. Completion status

**Step 01 documentation is drafted.** It is not marked complete until the project owner accepts the structure and the stale status/test evidence is reconciled.

**Next step:** Step 02 — Toolchain and ink! Version Verification. This step must resolve the PortalDot Mainnet compatibility question before any ink! 3 or ink! 5 migration is made.
