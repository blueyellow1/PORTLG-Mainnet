# Portaldot Bridge Integration Plan

**Status:** PLANNED / BLOCKED pending official Bridge interface and Mainnet availability evidence.

## 1. Scope

PORTLG reward eligibility is intended to use **Portaldot Bridge activity only**. DEX swaps and other unrelated activity are excluded. Bridge monitoring and points accounting are planned off-chain services; they are not part of the current PORTLGuardLite contract.

## 2. Required official inputs

Before implementation, obtain and archive official information for:
- Mainnet Bridge availability and supported routes.
- Canonical event/API or indexer interface.
- Transaction/message identifiers and source/destination chain semantics.
- Successful status and finality definition.
- Reorg, retry, failed, refunded and cancelled transfer behavior.
- Rate limits, authentication, reliability and terms of use.

Do not invent endpoints, event signatures, SDK methods, or finality assumptions.

## 3. Proposed processing flow

1. Observe a Bridge activity record from an official, trusted source.
2. Verify it represents a successful, finalized eligible transfer.
3. Normalize the canonical transaction/message identifier.
4. Check the identifier against a unique processed-activity ledger.
5. Apply approved reward rules and record the points credit once.
6. Keep an immutable audit record linking the points entry to Bridge evidence.
7. Allow eligible users to request redemption under approved treasury rules.

## 4. Anti-duplication and abuse controls

- Unique constraint on canonical Bridge transaction/message ID.
- Idempotent event processing and safe retries.
- Explicit finality threshold based on official Bridge semantics.
- Reconciliation against authoritative Bridge records.
- Abuse/rate controls and manual review for exceptional cases.
- No points for pending, failed, refunded or unverified activity.

## 5. Rewards policy

Points are off-chain. The previously discussed conversion example of 1,000 points to 1 tPOT is provisional and is not an approved tokenomics rule. Treasury funding, token denomination, limits, eligibility, claim windows and user disclosures must be approved before implementation. Never describe testnet tPOT as a Mainnet token.

## 6. Security and privacy

Keep signing keys and treasury credentials out of the repository. Separate the Bridge observer from the treasury signer. Apply least privilege, monitoring, audit logs, key rotation and incident response. Do not let an unverified event source trigger automatic payouts.

## 7. Acceptance tests

- Duplicate Bridge event is credited once.
- Pending/failed/refunded transfer receives no points.
- Reorg or status reversal is handled according to official rules.
- A valid finalized event is credited exactly once.
- Retry after service interruption is idempotent.
- Redemption cannot exceed approved treasury limits.

These are planned tests; none is claimed as implemented or passed.
