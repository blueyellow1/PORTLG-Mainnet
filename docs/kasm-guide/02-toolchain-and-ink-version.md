# Step 02 — Toolchain and ink! Version Verification

**Status:** IN PROGRESS — target version not selected  
**Network:** PortalDot Mainnet  
**Transactions:** Read-only investigation only; no upload or instantiate  
**Previous step:** Step 01 — Project Foundation and Architecture (accepted)

## 1. Objective

Identify the actual smart-contract runtime interface supported by PortalDot Mainnet and select a matching Rust/ink!/cargo-contract toolchain. Do not select a toolchain from a community README alone.

## 2. Evidence collected so far

### 2.1 Existing PORTLG build

The canonical crate at `contracts/portlguard_lite/` currently declares:

- `ink = 5.1.1`
- Rust edition `2021`
- Previous Colab session used Rust `1.86.0`
- Previous Colab session used `cargo-contract 5.0.3`

The user previously reported a successful release build in that environment. The current branch build/test evidence still needs to be repeated and recorded for the exact current commit. The repository's Build and Test Report explicitly treats the earlier build as historical evidence, not a reproducible release result.

### 2.2 Newly supplied legacy reference

The supplied alternative manifest declares:

- `ink_primitives = 3.0.0-rc4`
- `ink_metadata = 3.0.0-rc4`
- `ink_env = 3.0.0-rc4`
- `ink_storage = 3.0.0-rc4`
- `ink_lang = 3.0.0-rc4`
- SCALE codec 2.1 and scale-info 0.6.0
- Rust edition 2018

Its accompanying README proposes `cargo-contract 0.13.0`, an older pinned nightly, MVP WebAssembly, and an offline `portawasm.py` check. It also claims the Mainnet has a rent-era `pallet-contracts 3.0.0` with a particular extrinsic shape.

**Evidence quality:** that README itself labels the runtime claim as a community report and says to confirm it with the PortalDot team. The ink! 3 source files are also marked NOT compiled or tested. Therefore these are candidate legacy build instructions, not verified PortalDot requirements.

Do not combine this ink! 3 manifest with the existing ink! 5 source. Do not install or switch the active project toolchain yet.

### 2.3 Mainnet observations supplied by the user

The user connected to `wss://mainnet.portaldot.io` and observed:

- Chain name: `Portaldot Mainnet`
- Runtime `specName: portaldot`
- Runtime `specVersion: 1002`
- `api.query.contracts` was exposed by the Polkadot.js API.
- `api.query.contracts.palletVersion()` returned `0`.
- The storage query was also shown as empty.
- The API printed `Unable to map [u8; 32] to a lookup index` and a `key.toHex` error during inspection.

These observations do not establish the actual Contracts pallet version. The metadata decoding warnings mean the API result must be cross-checked against the live extrinsic metadata and, ideally, PortalDot's runtime source or team confirmation. A pallet object being present in the API does not prove that modern ink! contracts are accepted.

## 3. External documentation and what it establishes

### 3.1 Official ink! version documentation

- ink! v3 setup documentation says ink! v3 required a nightly Rust toolchain at the time and instructs users to add `rust-src` and `wasm32-unknown-unknown` for that nightly.
- ink! v3.0.0 changelog recommends a Contracts pallet later than commit `cc282f84ba53ed2a08374d2a655dc8f08cbc5e86` (March 15, 2022).
- ink! v5 compatibility documentation says ink! 5 requires `pallet-contracts >= 9` for the documented baseline and `cargo-contract >= 4.0`.

Sources:
- https://use.ink/docs/v3/getting-started/setup/
- https://github.com/use-ink/ink/blob/master/CHANGELOG.md
- https://use.ink/docs/v6/faq/migrating-from-ink-4-to-5/

### 3.2 PortalDot developer documentation

The currently published PortalDot developer pages describe newer Contracts calls such as `contracts.call`, `contracts.instantiateWithCode`, `storage_deposit_limit`, and `contracts.uploadCode`. The ink! interfacing page also demonstrates deployment through the Python SDK with `upload_code=True`.

Sources:
- https://portaldot-dev.readthedocs.io/en/latest/module-interface/extrinsics/contracts.html
- https://portaldot-dev.readthedocs.io/en/latest/python-sdk/usage/ink-contract-interfacing.html

These pages are useful evidence of the documented SDK/interface, but they do not by themselves prove that the currently connected Mainnet runtime exposes exactly those calls. The live runtime metadata must be checked.

### 3.3 Community implementation reports

- A Portaldot Dev Kit repository describes the current node as an old, pre-2021 rent-model Contracts pallet and says modern ink!/cargo-contract tooling is incompatible.
- An InkPort repository describes a legacy `seal0` host ABI and says modern ink! toolchains do not target that runtime.

Sources:
- https://github.com/PugarHuda/portaldot-dev-kit
- https://github.com/freedanjeremiah/portaldot-hackathon-2026-inkport-dmk

These are community engineering reports, not official PortalDot runtime guarantees. They increase the reason to investigate the legacy interface; they do not authorize deployment or prove that ink! 3.0.0-rc4 is the correct solution.

## 4. Current version decision

| Candidate | Evidence | Decision |
|---|---|---|
| ink! 5.1.1 + cargo-contract 5.0.3 | Existing PORTLG crate builds locally; Mainnet compatibility not demonstrated; live query returned 0 with metadata warnings | **Do not deploy** |
| ink! 3.0.0-rc4 + cargo-contract 0.13.0 | Supplied README and manifest; runtime claim is explicitly community-sourced; source not compiled/tested | **Do not adopt yet** |
| Raw legacy seal0 contract | Community reports indicate this may match the old host ABI | **Research only; not selected** |

The correct decision is **BLOCKED pending live metadata inspection and PortalDot confirmation**. It is not yet safe to say “PortalDot Mainnet requires ink! 3.”

## 5. Next read-only inspection — Polkadot.js Apps

Use the same Mainnet endpoint already connected:

`wss://mainnet.portaldot.io`

1. Open Polkadot.js Apps.
2. Confirm the network label says **Portaldot Mainnet**.
3. Open **Developer → Extrinsics** (not Chain State).
4. In the pallet selector, choose `contracts`.
5. Open the call/function dropdown and inspect the list only. Do not click Submit or sign anything.
6. Record whether the list contains:
   - `uploadCode`
   - `instantiateWithCode`
   - `instantiate`
   - `call`
   - any legacy-looking `instantiateWithCode` variant with only `endowment/value, gas_limit, code, data, salt` and no `storage_deposit_limit`.
7. If selecting a call reveals its argument fields, record their names and types. Do not enter values and do not submit.

**Send back the names of the functions visible in the contracts list.** If the screen shows many entries, report just the entries beginning with `upload`, `instantiate`, and `call`.

This is a metadata inspection only. Do not use an account, sign, or submit an extrinsic.

## 6. Do not run these actions yet

Until the runtime interface is established:

- Do not install `cargo-contract 0.13.0` over the working 5.0.3 installation.
- Do not change the canonical `Cargo.toml` or `src/lib.rs`.
- Do not copy the legacy manifest into the ink! 5 crate.
- Do not run Mainnet upload/instantiate commands.
- Do not use a real Mainnet account's SURI, seed phrase, or private key in Colab, command history, chat, or source files.
- Do not send POT for deployment experiments.

## 7. Acceptance checklist

- [x] Existing ink! 5.1.1 manifest inspected.
- [x] Existing historical Rust/cargo-contract build versions recorded.
- [x] Supplied ink! 3.0.0-rc4 manifest and README inspected.
- [x] Community claim distinguished from official confirmation.
- [x] User's Mainnet RPC/specVersion/palletVersion observations recorded.
- [x] Official ink! and PortalDot documentation reviewed.
- [ ] Live Mainnet Contracts extrinsic list inspected.
- [ ] Exact argument types compared with official PortalDot runtime source/team confirmation.
- [ ] Supported Wasm host ABI and required toolchain confirmed.
- [ ] A single target toolchain selected and pinned.
- [ ] Separate clean build/test performed using the selected toolchain.

## 8. Completion status

**Step 02 remains IN PROGRESS / BLOCKED.** No ink! version has been selected for Mainnet and no deployment is authorized.

**Next action:** inspect the `contracts` call list under **Developer → Extrinsics** and report the available `upload`, `instantiate`, and `call` entries.
