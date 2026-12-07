# BUILD PORTLG — Mainnet Engineering Workflow

This is the project-specific workflow for building, testing, preparing and deploying PORTLG on PortalDot Mainnet.

The three original technical reference documents are preserved unchanged at the repository root:
- [Building KASM Applications.md](../../Building%20KASM%20Applications.md)
- [Building KASM Applications.pdf](../../Building%20KASM%20Applications.pdf)
- [Building KASM Applications.docx](../../Building%20KASM%20Applications.docx)

In project instructions and progress reports, use the name **Build PORTLG**. The original filenames above remain unchanged so their source identity and links are preserved.

## Fixed project scope

- One on-chain contract: `PORTLGuardLite`.
- Canonical Rust/ink! crate: `contracts/portlguard_lite/`.
- Target: PortalDot Mainnet and its compatible `pallet-contracts` runtime.
- Contract behavior: deployer ownership, owner-only pause/unpause, paused-state query, and protected action while active.
- No swaps, no DEX integration, no on-chain reward accounting, and no invented automatic threat detection.
- Bridge-based points/rewards remain a separate off-chain integration and are blocked until the official Bridge interface and availability are verified.

## Build PORTLG sequence

1. **Inspect source** — compare the ink! implementation with the original Solidity behavior; preserve event names, fields, indexed topics and access-control behavior.
2. **Verify toolchain** — record Rust, Cargo, ink!, cargo-contract and Wasm target versions. Do not change versions without compatibility evidence.
3. **Check and test** — from `contracts/portlguard_lite/`, run `cargo check` and `cargo test`; record the exact commit and complete outputs.
4. **Compile** — run `cargo contract build --release`; verify the `.contract`, `.wasm` and metadata files; record sizes and SHA-256 checksums.
5. **Inspect metadata** — verify constructor, messages, selectors, event fields and topics.
6. **Integration-test** — use a compatible non-Mainnet Contracts-pallet node to verify upload, instantiate, calls, failed-call rollback and event decoding.
7. **Verify Mainnet readiness** — obtain authoritative PortalDot runtime, Contracts pallet, supported ink!/Wasm versions, gas/weight and storage-deposit requirements.
8. **Dry-run** — estimate upload and instantiation requirements without submitting transactions.
9. **Deploy only after approval** — Upload Code, then Instantiate, using a dedicated funded Mainnet account. Never put secrets in GitHub, Colab or chat.
10. **Verify deployment** — record contract address, code hash, extrinsic hashes, block numbers, decoded events and official explorer links.

## Current verified status

- Canonical source and manifest are present in this branch.
- The source currently contains 11 ink! unit tests; this branch's complete suite has not yet been freshly rerun.
- A previous build/test result belongs to an earlier source layout and is historical only; it is not release evidence for this branch.
- PortalDot Mainnet deployment has not occurred.
- Mainnet runtime compatibility, chain-level rollback and independent security review remain release gates.

## Evidence rule

Never mark a stage as passed without its actual command output or chain evidence. A successful local compile does not prove Mainnet compatibility. Do not use development keys such as `//Alice` on Mainnet.
