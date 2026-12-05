# PORTLG Mainnet

PORTLG is a Web3 Security Platform being prepared for PortalDot Mainnet.

## Product scope

- **Security Dashboard:** off-chain threat analysis and pre-transaction security checks.
- **Market Dashboard:** PORTLG POT Market Cap and other supported assets, using real market data only.
- **PORTLG Rewards:** off-chain points with controlled treasury-funded redemption. No swap is required.

Testnet tPOT must not be presented as a Mainnet token or assigned a fabricated market price or market cap.

## On-chain scope

The intended Mainnet design contains one PORTLG contract: `PORTLGuardLite`, implemented in ink!/Rust/Wasm if PortalDot Mainnet runtime compatibility is confirmed.

The contract draft currently covers owner, pause/unpause, paused status, and a protected action. It is not yet verified, compiled, audited, or deployed.

## Development sequence

1. Verify PortalDot Mainnet runtime, `pallet-contracts`, ink! and host-function compatibility.
2. Review contract behavior against the original Solidity source.
3. Build and run tests with a confirmed compatible toolchain.
4. Review the Wasm artifact and record its checksum.
5. Dry-run and then follow the network's verified **Upload Code → Instantiate → Execute** process.
6. Handle **Upgrade / Migrate / Terminate** only where runtime support, contract design, and an approved safety policy permit.

## Safety rules

- Never commit seed phrases, private keys, mnemonics, passwords, or `.env` secrets.
- Never use development accounts such as `//Alice` for Mainnet.
- Do not invent RPC URLs, chain IDs, SS58 formats, explorer links, fees, or runtime capabilities.
- Do not describe a build, test, audit, or deployment as successful without its actual evidence.
- Keep the original technical guides and reference material; do not delete them during cleanup.

See [the architecture](docs/architecture/PORTLG-MAINNET-ARCHITECTURE.md), [deployment runbook](docs/deployment/PORTLG-MAINNET-DEPLOYMENT-RUNBOOK.md), and [contract folder](contracts/portlguard_lite/README.md).
