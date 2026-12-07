# PORTLG Mainnet

PORTLG is a Web3 security application being prepared for PortalDot Mainnet. This repository contains the PORTLGuardLite ink! contract, engineering documentation, automated checks, and deployment-readiness records.

## Reviewer entry point

Start with the [PORTLG Judges Review Pack](docs/JUDGES-REVIEW-PACK.md) for the project summary, canonical source, verified test evidence, and honest Mainnet deployment status.

## Current status

**Development — not deployed.**

- **Canonical contract:** `contracts/portlguard_lite/`.
- **Toolchain checked by CI:** Rust 1.86.0, ink! 5.1.1.
- **Automated checks:** `cargo check` passed.
- **Unit tests:** 11 passed, 0 failed on commit [`8c44f8a`](https://github.com/blueyellow1/PORTLG-Mainnet/commit/8c44f8ac51b3e097b14531897e3afb98033b748c).
- **Release Wasm build:** not yet confirmed by the current CI workflow.
- **Mainnet compatibility, independent audit and deployment:** not yet verified / not performed.

See the [GitHub Actions test run](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756) and the [Build and Test Report](docs/development/BUILD-AND-TEST-REPORT.md). The passing tests are local ink! unit tests; they do not prove PortalDot Mainnet compatibility or chain-level transaction rollback.

## Product scope

- **Security Dashboard:** off-chain threat analysis and pre-transaction security checks.
- **Market Dashboard:** PORTLG POT Market Cap and supported assets, using real market data only.
- **PORTLG Rewards:** off-chain points and controlled treasury-funded redemption. Eligible activity is intended to be verified Portaldot Bridge activity only; no DEX or swap requirement. Bridge integration remains pending official interface and availability confirmation.

Testnet tPOT must not be presented as a Mainnet token or assigned a fabricated market price or market cap.

## On-chain scope

The intended on-chain scope is one contract: `PORTLGuardLite`. The canonical ink! crate is `contracts/portlguard_lite/`. The older root-level `Cargo.toml` and `lib.rs` are retained for historical reference and are not the current build target.

The contract covers deployer ownership, owner-only pause/unpause, paused-state query, and a protected action while active. Credit enforcement and Bridge reward accounting are not implemented in this contract.

## Repository map

| Folder | Purpose |
|---|---|
| `contracts/portlguard_lite/` | Canonical contract source, manifest and contract instructions |
| `docs/architecture/` | Product and technical architecture |
| `docs/portlg-build/` | Build PORTLG workflow |
| `docs/kasm-guide/` | Step-by-step technical guide adapted to this project |
| `docs/development/` | Toolchain and build/test records |
| `docs/testing/` | Test plan and test evidence |
| `docs/deployment/` | Mainnet readiness and deployment runbook |
| `docs/bridge/` | Bridge integration plan; not yet implemented |
| `notebooks/` | Reproducible Colab build/test notebook |
| `evidence/` | Captured build, test and deployment evidence |
| `.github/workflows/` | Automated repository checks |

Some folders contain plans or placeholders. Their existence does not mean a feature or test has been implemented.

## Build PORTLG documents

- [Build PORTLG workflow](docs/portlg-build/README.md)
- [Build and Test Report](docs/development/BUILD-AND-TEST-REPORT.md)
- [PORTLGuardLite Test Plan](docs/testing/PORTLGuardLite-TEST-PLAN.md)
- [Mainnet Deployment Runbook](docs/deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md)
- [Technical learning guide](docs/kasm-guide/README.md)

The three original reference files — `Building KASM Applications.md`, `.docx`, and `.pdf` — remain preserved at the repository root. Their filenames are unchanged; project instructions use **Build PORTLG**.

## Development and release gates

1. Confirm source parity with the original Solidity behavior, including event metadata/topics.
2. Verify the toolchain and build the current release Wasm/metadata artifacts.
3. Run compatible Contracts-pallet integration tests for upload, instantiate, calls and rollback.
4. Verify PortalDot Mainnet runtime, Contracts pallet, Wasm host functions, weights and storage deposits.
5. Complete independent security review and deployment approval.
6. Deploy only after all gates pass and evidence is recorded.

## Safety

- Never commit seed phrases, private keys, mnemonics, passwords, or `.env` secrets.
- Never use development accounts such as `//Alice` for Mainnet.
- Do not invent RPC URLs, chain IDs, SS58 formats, explorer links, fees, or runtime capabilities.
- Do not describe a build, test, audit, or deployment as successful without evidence.
- Keep original technical guides and source references; do not delete them during cleanup.
