# PORTLG Mainnet Architecture

**Status:** development architecture; runtime compatibility and deployment are not verified.

## 1. Product layers

### Security Dashboard
The client requests an off-chain security assessment before the user signs or submits a transaction. Threat analysis is performed off-chain to avoid putting routine scanning on-chain or charging gas for every scan.

The interface must distinguish a warning or risk assessment from an on-chain guarantee. It must not claim that this contract can inspect or freeze arbitrary external wallets, contracts, or the PortalDot chain.

### Market Dashboard
Displays PORTLG POT Market Cap and other supported assets from trustworthy market-data sources. Values must be timestamped and sourced. Do not fabricate a price or market cap for testnet tPOT.

### PORTLG Rewards
Points and eligibility records are intended to be handled off-chain. Eligible activity is intended to be verified Portaldot Bridge activity only; swaps/DEX activity are excluded. Redemption is subject to anti-abuse checks, a defined treasury budget, and explicit claim rules. Bridge integration is pending official interface documentation and confirmation of Mainnet availability.

## 2. On-chain contract

The intended on-chain scope is one contract: `PORTLGuardLite`.

The current ink! source contains:
- deployer as initial owner;
- owner-only pause and unpause;
- paused-state query;
- protected action blocked while paused;
- `Paused(by)` and `Unpaused(by)` events;
- `SecurityAlert(user, action)` on successful protected action.

The protected action does not move funds, keep a counter, enforce credits, or process Bridge rewards. Exact event encoding/topics, selectors, error behavior, and parity with the original Solidity implementation must be confirmed from generated metadata and chain-level tests.

The contract controls only its own protected operations. It does not pause the PortalDot chain or unrelated contracts.

## 3. Off-chain / on-chain boundary

The off-chain security engine may analyze transaction data and return risk information to the user interface. It must not have unrestricted authority over the contract or user funds.

Any future authenticated decision mechanism requires a separately reviewed threat model, authorization scheme, replay protection, expiry rules, and clear failure behavior. It is not included in the current contract.

Bridge rewards should be processed off-chain only after the official Bridge status/finality signal is understood. The service must verify eligibility, deduplicate each Bridge transaction/message identifier, and maintain an auditable points ledger. Redemption requires a separately secured treasury process. These components are planned, not implemented.

## 4. PortalDot runtime boundary

Verify using current official Mainnet evidence:
- Mainnet identity and runtime/spec version;
- availability/configuration of `pallet-contracts`;
- supported ink! version and Wasm host functions;
- weight/gas and storage-deposit rules;
- account/address format, RPC, explorer, and transaction metadata;
- support and constraints for code upload, instantiation, calls, upgrade, migration, and termination.

Host functions and `pallet-contracts` are runtime capabilities, not extra PORTLG contracts to deploy.

## 5. Required release gates

No Mainnet upload or instantiation until:
1. runtime compatibility is evidenced;
2. contract source is compared against the original behavior;
3. compatible Rust, ink!, and cargo-contract versions are pinned;
4. current source build and tests pass with captured output;
5. Wasm and metadata are inspected and checksums recorded;
6. dry-run, weight, deposit, and fee requirements are understood;
7. deployment account security and recovery procedures are reviewed;
8. Bridge integration is not represented as live until official availability and interfaces are confirmed.

## 6. Explicit exclusions

- No DEX or swap feature.
- No on-chain points for every scan.
- No claim that the contract itself performs automatic threat detection.
- No guardian mechanism unless separately designed and approved.
- No claim of audit, verification, or deployment before evidence exists.
