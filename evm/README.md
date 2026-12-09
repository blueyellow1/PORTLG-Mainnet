# PORTLG Modular EVM Security — Testnet Deployment

This folder is a separate EVM implementation track. It does not replace the existing ink!/KASM work or the previously deployed PORTLGGuardLiteV3 contract.

## Contracts

All three contracts are currently in `contracts/PORTLGModularSecurity.sol`:

1. `PORTLGAccessManager`
   - Deployer becomes owner.
   - Supports `SECURITY_OPERATOR_ROLE` and `GUARDIAN_ROLE`.
   - Ownership transfer is two-step: `transferOwnership`, then `acceptOwnership`.

2. `PORTLGThreatRegistry`
   - Stores wallet risk assessments from authorized security operators.
   - Scores range from 0 to 100.
   - Assessments expire at `validUntil`.
   - Default blocking threshold is 75.
   - `evidenceHash` is a commitment to off-chain evidence; do not put private user data on-chain.

3. `PORTLGSecurityController`
   - Checks the threat registry before allowing `protectedAction`.
   - Owner or guardian can pause; only owner can unpause.
   - Threat-registry replacement has a 24-hour delay.
   - Emits events for protected actions and emergency state changes.

## Deployment order (PortalDOT V3 EVM testnet)

Use the same intended administrative account for the initial deployment of all three contracts.

1. Compile with Solidity 0.8.24 or another explicitly tested compatible 0.8.x compiler.
2. Deploy `PORTLGAccessManager` with no constructor arguments.
3. Copy its deployed address.
4. Deploy `PORTLGThreatRegistry` with the AccessManager address.
5. Copy its deployed address.
6. Deploy `PORTLGSecurityController` with:
   - `accessManager_`: AccessManager address
   - `threatRegistry_`: ThreatRegistry address
7. Copy and record all three addresses and each deployment transaction hash.

Do not overwrite the earlier `PORTLGGuardLiteV3` deployment record.

## Initial configuration

The AccessManager deployer is automatically granted `SECURITY_OPERATOR_ROLE`.

To authorize a separate monitoring account, the owner calls:

```solidity
grantRole(keccak256("SECURITY_OPERATOR_ROLE"), MONITORING_ACCOUNT)
```

To authorize a guardian account:

```solidity
grantRole(keccak256("GUARDIAN_ROLE"), GUARDIAN_ACCOUNT)
```

Use separate accounts for owner, monitoring operator, and guardian during testing. For stronger administration, the owner address should ultimately be a properly configured multisig account; this implementation does not itself implement an M-of-N multisig.

## Manual test plan (not yet executed)

1. Confirm `owner()` on AccessManager is the intended deployer.
2. Confirm `paused()` on SecurityController is false.
3. Call `protectedAction(bytes32)` from a low-risk wallet; expect success and `ProtectedActionExecuted`.
4. As owner, grant `SECURITY_OPERATOR_ROLE` to a test operator.
5. As operator, call `setAssessment(wallet, 90, futureTimestamp, evidenceHash)`.
6. From that wallet, call `protectedAction(bytes32)`; expect revert: `PORTLG: high risk wallet`.
7. Confirm a score below the threshold is not blocked.
8. Confirm an expired assessment returns a risk score of zero.
9. Confirm a non-operator cannot submit assessments.
10. Confirm a guardian can pause but cannot unpause.
11. Confirm owner can unpause.
12. Confirm a proposed ThreatRegistry cannot be activated before the 24-hour delay.

Capture transaction hashes, block numbers, event logs, and screenshots for successful and rejected calls.

## Important limitations before production

- Threat detection is not autonomous in this contract. An off-chain monitoring service must analyze transactions and submit assessments using an authorized operator account.
- Risk scores are only as trustworthy as the operator and its detection pipeline.
- The controller protects calls made through its own `protectedAction` entry point. It does not automatically protect arbitrary third-party contracts or wallet transfers.
- No bridge protocol is integrated yet. iBridge needs the official PortalDOT bridge interface/SDK, supported source and destination networks, and message/verification requirements before an adapter can be safely implemented.
- Role-based guardian access is implemented; an actual multisig must be supplied as the owner account or added and audited separately.
- This code has not yet been compiled, tested, audited, or deployed. Do not use it with real funds until those steps are completed.
