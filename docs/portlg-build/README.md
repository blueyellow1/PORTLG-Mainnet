# BUILD PORTLG — Mainnet Engineering Workflow

This is the project-specific workflow for building, testing, preparing and deploying PORTLG on PortalDot Mainnet.

## Preserved technical references

The three original technical reference documents remain unchanged at the repository root:
- [Building KASM Applications.md](../../Building%20KASM%20Applications.md)
- [Building KASM Applications.pdf](../../Building%20KASM%20Applications.pdf)
- [Building KASM Applications.docx](../../Building%20KASM%20Applications.docx)

Their filenames are preserved as source references. Project instructions and deliverables use **Build PORTLG**.

## Fixed project scope

- One on-chain contract: `PORTLGuardLite`.
- Canonical Rust/ink! crate: `contracts/portlguard_lite/`.
- Target: PortalDot Mainnet and a compatible `pallet-contracts` runtime.
- Contract behavior: deployer ownership, owner-only pause/unpause, paused-state query, and protected action while active.
- No swaps, no DEX integration, and no on-chain reward accounting.
- Threat analysis is off-chain; do not claim automatic on-chain threat detection.
- Bridge-based points/rewards remain a separate off-chain integration, pending official Bridge interface and availability verification.

## Build PORTLG sequence

1. **Inspect source** — compare ink! behavior with the original Solidity contract, including access control and event fields/topics.
2. **Verify toolchain** — record Rust, Cargo, ink!, cargo-contract and Wasm target versions.
3. **Check and test** — from `contracts/portlguard_lite/`, run `cargo check` and `cargo test`.
4. **Compile release** — run `cargo contract build --release`; inspect `.contract`, `.wasm` and metadata artifacts.
5. **Record evidence** — record exact commit, complete logs, artifact sizes and SHA-256 hashes.
6. **Inspect metadata** — verify constructor, messages, selectors, event fields and topics.
7. **Integration-test** — use a compatible non-Mainnet Contracts-pallet node to test upload, instantiate, calls, failed-call rollback and event decoding.
8. **Verify Mainnet readiness** — confirm official runtime, Contracts pallet, supported ink!/Wasm versions, weights and storage deposits.
9. **Dry-run and approve** — estimate upload/instantiation requirements and review account/key custody.
10. **Deploy only after approval** — upload code, instantiate, then verify queries/events and record chain evidence.

## Current verified status

- Canonical source and manifest are present.
- GitHub Actions ran `cargo check` and `cargo test` successfully on commit [`8c44f8a`](https://github.com/blueyellow1/PORTLG-Mainnet/commit/8c44f8ac51b3e097b14531897e3afb98033b748c).
- Unit tests: **11 passed, 0 failed**. See [GitHub Actions run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756).
- This CI workflow does not run `cargo contract build --release`.
- Release Wasm build and artifact hashes for the current source revision remain pending.
- Contracts-pallet integration tests, event-topic verification and transaction rollback tests remain pending.
- Mainnet account check previously returned `FREE BALANCE: 0` and `RESERVED: 0`; no deployment transaction was submitted.
- PortalDot Mainnet runtime compatibility and independent security review remain unverified.
- The contract has **not** been deployed.

## Reproducible notebook

[Open PORTLG Mainnet Build and Test Notebook](../../notebooks/PORTLG-MAINNET-BUILD-AND-TEST.ipynb) — prepared for Google Colab. It installs the pinned toolchain, clones this branch, runs checks/tests, builds release artifacts and calculates hashes. It does not deploy or request wallet secrets.

Direct Colab link:
https://colab.research.google.com/github/blueyellow1/PORTLG-Mainnet/blob/work/portlg-mainnet-foundation/notebooks/PORTLG-MAINNET-BUILD-AND-TEST.ipynb

## Evidence and documents

- [Build and Test Report](../development/BUILD-AND-TEST-REPORT.md)
- [PORTLGuardLite Test Plan](../testing/PORTLGuardLite-TEST-PLAN.md)
- [Mainnet Deployment Runbook](../deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md)
- [Technical guide](../kasm-guide/README.md)

## Evidence rule and safety

Never mark a stage passed without command output or chain evidence. A successful local compile/test does not prove Mainnet compatibility. Never commit or share seed phrases, private keys, mnemonics or wallet backups. Never use development keys such as `//Alice` on Mainnet.
