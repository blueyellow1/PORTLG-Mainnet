# PORTLG Mainnet

PORTLG is a Web3 security application being prepared for PortalDot Mainnet. This repository contains the ink! contract work, engineering documentation, build/test workflow, and deployment readiness records.

## Repository status

**Status: Development — not deployed**

- **Contract:** `PORTLGuardLite` (ink! / Rust).
- **Build:** a Colab build completed using Rust 1.86.0, ink! 5.1.1 and cargo-contract 5.0.3.
- **Unit tests:** 5 passed, 0 failed in the recorded Colab run.
- **Wasm artifact:** 15,394 bytes in that run; checksum still needs to be recorded.
- **Mainnet deployment:** not performed.
- **Audit and runtime compatibility:** not yet confirmed.

The test result above refers to local/off-chain contract unit tests. It is not proof of PortalDot Mainnet compatibility, deployment, or an external security audit.

## Product scope

- **Security Dashboard:** off-chain threat analysis and pre-transaction security checks.
- **Market Dashboard:** PORTLG POT Market Cap and supported assets, using real market data only.
- **PORTLG Rewards:** off-chain points and controlled treasury-funded redemption. Eligible activity is intended to be verified Portaldot Bridge activity only; no DEX or swap requirement. Bridge integration remains pending official interface and availability confirmation.

Testnet tPOT must not be presented as a Mainnet token or assigned a fabricated market price or market cap.

## On-chain scope

The intended on-chain scope is one contract: `PORTLGuardLite`. The canonical ink! crate is `contracts/portlguard_lite/` (manifest and `src/lib.rs`). The older root-level `Cargo.toml` and `lib.rs` are retained for history and are not the current build target. The contract covers ownership, pause/unpause, paused-state query, and a protected action. Credit enforcement and Bridge reward accounting are not implemented in this contract.

## Repository map

| Folder | Purpose |
|---|---|
| `contracts/` | Contract source, contract-specific instructions and tests |
| `docs/architecture/` | Product and technical architecture |
| `docs/development/` | Toolchain and build records |
| `docs/deployment/` | Mainnet readiness and deployment runbook |
| `docs/testing/` | Test plans and test evidence |
| `docs/security/` | Security review material and release controls |
| `docs/bridge/` | Portaldot Bridge integration plan |
| `docs/reports/` | Engineering reports and status records |
| `guides/` | Reference guides grouped by technology |
| `notebooks/` | Reproducible Colab build/test notebook |
| `scripts/` | Project helper scripts |
| `evidence/` | Captured build, test and deployment evidence |
| `.github/workflows/` | Automated repository checks |

Some folders are documentation/evidence placeholders until the related work is completed. Their README files explain intended contents and status; a folder's existence does not imply that its feature or tests are implemented.

## Build PORTLG workflow

- [Build PORTLG — Mainnet engineering workflow](docs/portlg-build/README.md)

## Development sequence

1. Verify PortalDot Mainnet runtime, `pallet-contracts`, ink! and host-function compatibility.
2. Review the contract against the original Solidity behavior and resolve any differences.
3. Pin a compatible toolchain and run checks/tests.
4. Inspect the Wasm artifact and record its SHA-256 checksum.
5. Complete dry-run, weight and storage-deposit checks.
6. Upload code, instantiate and verify only after the network and security gates pass.

## Safety rules

- Never commit seed phrases, private keys, mnemonics, passwords, or `.env` secrets.
- Never use development accounts such as `//Alice` for Mainnet.
- Do not invent RPC URLs, chain IDs, SS58 formats, explorer links, fees, or runtime capabilities.
- Do not describe a build, test, audit, or deployment as successful without evidence.
- Keep original technical guides and source references; do not delete them during cleanup.

## Key documents

- [Architecture](docs/architecture/PORTLG-MAINNET-ARCHITECTURE.md)
- [Deployment runbook](docs/deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md)
- [Contract documentation](contracts/portlguard_lite/README.md)
- [Build and test report](docs/development/BUILD-AND-TEST-REPORT.md)
- [Test plan](docs/testing/PORTLGuardLite-TEST-PLAN.md)
- [Bridge integration plan](docs/bridge/PORTALDOT-BRIDGE-INTEGRATION.md)
- [Colab build/test notebook](notebooks/PORTLG-MAINNET-BUILD-AND-TEST.ipynb)
