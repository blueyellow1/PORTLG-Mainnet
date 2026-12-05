# PORTLG Mainnet Architecture

**Status:** design draft — not a verified deployment architecture.

## 1. Product layers

### Security Dashboard
The client requests a security assessment before the user signs or submits a transaction. Threat analysis is performed off-chain to avoid putting routine scanning on-chain or charging gas for every scan.

The interface must clearly distinguish a warning or risk assessment from an on-chain guarantee. It must not claim that the contract can inspect or freeze arbitrary external wallets or contracts.

### Market Dashboard
Displays PORTLG POT Market Cap and other supported assets from a trustworthy market-data source. Values must be timestamped and sourced. Do not fabricate a price or market cap for testnet tPOT.

### PORTLG Rewards
Points and eligibility records are handled off-chain. Redemption is subject to anti-abuse checks, a defined treasury budget, and explicit claim rules. No swap is part of the flow.

## 2. On-chain contract

The intended scope is one contract: `PORTLGuardLite`.

The current ink! draft contains:
- deployer as initial owner;
- owner-only pause and unpause;
- paused-state query;
- protected action blocked while paused;
- a security event on successful protected action.

This is a draft of the behavior understood so far. Exact event fields, selectors, error behavior, and parity with the original Solidity implementation must be checked against the original source before acceptance.

The contract controls only its own protected operations. It does not pause the PortalDot chain or unrelated contracts.

## 3. Off-chain / on-chain boundary

The off-chain security engine may analyze transaction data and return risk information to the user interface. It must not be given unrestricted authority over the contract or user funds.

Any future authenticated decision mechanism would require a separately reviewed threat model, authorization scheme, replay protection, expiry rules, and clear failure behavior. It is not included in the current contract draft.

## 4. PortalDot runtime boundary

PortalDot's runtime provides the chain execution environment. The project must verify, using current official Mainnet evidence:
- Mainnet network identity and runtime/spec version;
- availability and configuration of `pallet-contracts`;
- supported ink! version and Wasm host functions;
- weight/gas and storage-deposit rules;
- account/address format, RPC, explorer, and transaction metadata;
- whether contract code upload, instantiation, calls, upgrade, migration, and termination are supported and under what constraints.

Host functions and `pallet-contracts` are runtime capabilities, not extra PORTLG contracts to deploy.

## 5. Required release gates

No Mainnet upload or instantiation until:
1. runtime compatibility is evidenced;
2. the contract source has been reviewed against the original behavior;
3. compatible Rust, ink!, and cargo-contract versions are pinned;
4. build and tests pass with captured output;
5. the Wasm artifact is inspected and its checksum recorded;
6. dry-run, weight, deposit, and fee requirements are understood;
7. deployment account security and recovery procedures are reviewed.

## 6. Explicit exclusions

- No DEX or swap feature.
- No on-chain points for every scan.
- No claim of automatic detection being performed by the contract itself.
- No guardian mechanism unless separately designed and approved.
- No claim of audit, verification, or deployment before evidence exists.
