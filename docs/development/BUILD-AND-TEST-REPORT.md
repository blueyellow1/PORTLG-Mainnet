# PORTLG Build and Test Report

**Report status:** GitHub Actions check and unit-test run passed for the recorded commit. Release Wasm build and network integration remain pending.  
**Network:** local/off-chain CI only; no Mainnet deployment.

## 1. Tested source revision

- Repository: `blueyellow1/PORTLG-Mainnet`
- Branch: `work/portlg-mainnet-foundation`
- Commit: [`8c44f8ac51b3e097b14531897e3afb98033b748c`](https://github.com/blueyellow1/PORTLG-Mainnet/commit/8c44f8ac51b3e097b14531897e3afb98033b748c)
- CI run: [GitHub Actions run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756)
- Rust toolchain: 1.86.0
- ink! dependency: 5.1.1

## 2. Verified CI result

The `contract-tests` GitHub Actions job completed successfully.

| Check | Result |
|---|---|
| Rust 1.86.0 and Wasm target setup | PASS |
| `cargo check` | PASS |
| `cargo test` | PASS |
| Unit tests | **11 passed, 0 failed** |
| Doc tests | 0 tests; command successful |

The run checks the canonical crate at `contracts/portlguard_lite/`. See the [workflow log](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756).

## 3. Scope of this evidence

This proves that the recorded source revision passed Rust compilation checks and its local ink! unit tests in GitHub Actions. It does not prove:
- `cargo contract build --release` succeeded for this revision;
- the generated Wasm/metadata are compatible with PortalDot Mainnet;
- exact event topics/metadata match the Solidity interface;
- Contracts-pallet calls revert and roll back state/events as expected;
- the contract is audited or deployed.

## 4. Historical Colab build record

An earlier Colab session reported a successful `cargo +1.86.0 contract build` and 5 passing tests from the earlier root-level crate. That run predates the canonical crate layout under `contracts/portlguard_lite/`. Its reported artifact sizes were 37,031 bytes for `.contract` and 15,394 bytes for `.wasm`; the raw log, SHA-256 and exact source commit were not attached. These are historical figures, not release evidence for the current crate.

## 5. Remaining validation

- [ ] Run `cargo contract build --release` against the exact current source commit.
- [ ] Record artifact paths, byte sizes and SHA-256 checksums.
- [ ] Inspect generated constructor/message selectors and event fields/topics.
- [ ] Run Contracts-pallet integration tests for upload, instantiate, calls and rollback.
- [ ] Confirm PortalDot Mainnet runtime and Contracts-pallet compatibility.
- [ ] Complete independent security review.

## 6. Deployment and funding status

The last recorded Mainnet account query returned:
```text
FREE BALANCE: 0
RESERVED: 0
```
No Mainnet upload, instantiation, signed deployment extrinsic or deployment transaction has been submitted. No deployment fee was spent.

## 7. Evidence locations

- [GitHub Actions run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756)
- [Current contract source](../../contracts/portlguard_lite/src/lib.rs)
- [Test plan](../testing/PORTLGuardLite-TEST-PLAN.md)
- [Deployment runbook](../deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md)
