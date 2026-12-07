# PORTLG — Judges Review Pack

**Repository status:** Development in progress; not deployed to PortalDot Mainnet.

This page is a reviewer-oriented index to the current source, verified automated checks, architecture, and outstanding release gates. It deliberately distinguishes implemented code from planned integrations.

## 1. Project summary

PORTLG is being prepared as a Web3 security application with three product layers:

- Security Dashboard: off-chain transaction-risk analysis and pre-transaction checks.
- Market Dashboard: sourced PORTLG POT market information; testnet tPOT is not represented as a priced Mainnet asset.
- PORTLG Rewards: a planned off-chain points and treasury-redemption flow based only on eligible, verified PortalDot Bridge activity. Bridge integration is not yet implemented.

The intended on-chain scope is one contract, PORTLGuardLite. No DEX or swap feature is included.

## 2. Source code

- [Canonical ink! contract](../contracts/portlguard_lite/src/lib.rs)
- [Contract build instructions](../contracts/portlguard_lite/README.md)
- [Build PORTLG engineering workflow](portlg-build/README.md)
- [Architecture overview](architecture/PORTLG-MAINNET-ARCHITECTURE.md)

The contract currently implements deployer ownership, owner-only pause/unpause, a paused-state query, and a protected action that is blocked while paused. It does not transfer funds, enforce credits, or account for Bridge rewards.

## 3. Automated test evidence

- [GitHub Actions run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756)
- [Build and Test Report](development/BUILD-AND-TEST-REPORT.md)
- [Test Plan](testing/PORTLGuardLite-TEST-PLAN.md)

Recorded result for commit `8c44f8ac51b3e097b14531897e3afb98033b748c`:
- `cargo check`: passed.
- `cargo test`: passed.
- Unit tests: **11 passed, 0 failed**.

These are local/off-chain ink! unit tests. They are not Contracts-pallet integration tests and do not establish runtime compatibility, transaction rollback on-chain, or a successful release Wasm build.

## 4. Mainnet deployment status

**NOT DEPLOYED.** The last recorded account check showed `FREE BALANCE: 0` and `RESERVED: 0`. Mainnet funding and PortalDot runtime/Contracts-pallet compatibility remain blocking items. No code upload, instantiation, or signed deployment extrinsic is claimed.

See the [Mainnet Deployment Runbook](deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md) for the release gates and evidence checklist.

## 5. Planned Bridge rewards

Bridge-based points are a planned off-chain integration only. Implementation is blocked until official Bridge availability, interfaces, transaction/message identifiers, and finality semantics are verified. See the [Bridge Integration Plan](bridge/PORTALDOT-BRIDGE-INTEGRATION.md).

## 6. Security and reviewer notes

- No private keys, seed phrases, or wallet backups belong in this repository.
- Independent security audit has not been completed.
- Mainnet deployment has not occurred.
- Planned features must not be interpreted as implemented functionality.

## 7. Original technical references

The original `Building KASM Applications.md`, `.docx`, and `.pdf` files remain preserved at the repository root with their original filenames. The project-specific workflow is named **Build PORTLG**.
