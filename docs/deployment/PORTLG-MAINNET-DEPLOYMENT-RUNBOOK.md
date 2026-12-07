# PORTLG Mainnet Deployment Runbook

**Lengo:** Kujenga, kupima, kuthibitisha na ku-deploy PORTLGuardLite kwenye PortalDot Mainnet kwa kufuata Build PORTLG workflow na nyaraka rasmi za PortalDot.

**Kanuni kuu:** PORTLG ina contract moja tu ya on-chain, PORTLGuardLite. EVM/KVM guide ni reference tofauti; haitamaanisha kwamba tutadeploy contract ya pili.

## 0. Hali ya sasa — 7 Desemba 2026

- [x] ink! source ipo kwenye `contracts/portlguard_lite/src/lib.rs`.
- [x] Colab notebook ya build/test imewekwa kwenye `notebooks/`.
- [x] GitHub Actions `cargo check` imefaulu kwenye commit `8c44f8ac51b3e097b14531897e3afb98033b748c`.
- [x] GitHub Actions unit tests: **11 passed, 0 failed** kwenye commit hiyo.
- [ ] Release build ya source ya sasa kwa `cargo contract build --release` na kuhifadhi artifacts/checksums.
- [ ] Thibitisha PortalDot Mainnet runtime na Contracts pallet.
- [ ] Thibitisha event metadata/topics na transaction-level rollback.
- [ ] Fanya dry-run ya upload na instantiate.
- [ ] Upload code na instantiate baada ya release gates na idhini.
- [ ] Thibitisha contract kwa query na message calls.
- [ ] Tathmini upgrade, migration na termination policy.

**CI evidence:** [GitHub Actions run #26](https://github.com/blueyellow1/PORTLG-Mainnet/actions/runs/47863263756). CI hii inafanya `cargo check` na `cargo test`; haifanyi release Wasm build wala chain integration.

**Mainnet funding status:** Last recorded account check: `FREE BALANCE: 0`, `RESERVED: 0`. Deployment imesimama kusubiri POT ya Mainnet na uthibitisho wa runtime. Hakuna upload, instantiate au signed deployment extrinsic iliyotumwa.

**Status:** NOT STARTED, IN PROGRESS, PASSED, FAILED, BLOCKED. Usibadilishe status kuwa PASSED bila output au ushahidi unaoonyesha mafanikio.

## 1. Hifadhi source na nyaraka

Nyaraka za KASM, KVM/EVM, source ya awali, Cargo manifests na backup branch zihifadhiwe. Usifute au kuhamisha reference bila backup na uthibitisho kuwa nakala mpya inafunguka.

### Test 1.1 — Repository integrity
- [ ] Thibitisha KASM guide ipo.
- [ ] Thibitisha KVM/EVM guide ipo.
- [ ] Thibitisha contract source na manifest zipo.
- [ ] Thibitisha backup branch ipo.
- [ ] Rekodi commit SHA ya source iliyokaguliwa.

**Ushahidi:** GitHub links, commit SHA na file inventory.

## 2. Thibitisha PortalDot Mainnet runtime

Pata ushahidi rasmi na wa sasa kuhusu:
- Mainnet RPC/WebSocket endpoint.
- Chain identity (genesis hash/chain name na chain ID pale inapohusika).
- Runtime version na spec version.
- Kama runtime ina Contracts pallet na APIs zake.
- Ink! version na metadata compatibility.
- Wasm execution environment na supported imports/host functions.
- Weight limits, gas pricing, storage deposit na existential deposit.
- SS58 address format/prefix na explorer rasmi.
- Kama upload, instantiate, calls, upgrade, migration na termination zinaungwa mkono.

**Usibuni endpoint, chain ID, SS58 prefix, fees au runtime version.** Thibitisha kupitia PortalDot official documentation, official endpoint na chain metadata.

### Test 2.1 — Network compatibility
- [ ] RPC inajibu na chain identity imethibitishwa.
- [ ] Runtime/spec version imerekodiwa.
- [ ] Contracts pallet na APIs zake zinapatikana.
- [ ] Ink! 5.1.1 compatibility imethibitishwa au toleo linalofaa limechaguliwa.
- [ ] Weight/deposit limits zinajulikana.

**PASS:** Kila kipengele kinachohitajika kina ushahidi. Vinginevyo deployment ni BLOCKED.

## 3. Contract scope na source comparison

PORTLGuardLite ndiyo contract pekee ya PORTLG. Current interface:
- Constructor `new()`: deployer anakuwa owner.
- `owner()` na `paused()`: read-only messages.
- `pause()` na `unpause()`: owner pekee.
- `protected_action()`: inaruhusiwa tu contract ikiwa haijasimamishwa.
- Events: `Paused(by)`, `Unpaused(by)`, `SecurityAlert(user, action)`.

Automatic Threat Detection ni off-chain. Contract haiwezi kusimamisha kiholela wallet, contract nyingine au PortalDot chain nzima. Protected action haitekelezi credit enforcement, Bridge reward accounting, counter, au fund transfer.

### Test 3.1 — Solidity parity
- [ ] Linganisha constructor, functions, access control na state.
- [ ] Linganisha event names, field order/types na indexed fields.
- [ ] Linganisha revert/error behavior.
- [ ] Rekodi tofauti zote na uamuzi wa kuzikubali au kuzirekebisha.

**PASS:** Hakuna tofauti isiyoelezwa kwenye behavior inayotarajiwa ku-deploy.

## 4. Rust, ink! na build environment

Rekodi versions za Rust, Cargo, wasm target, cargo-contract na ink!. Tumia version matrix iliyothibitishwa na PortalDot/KASM guide. Usichanganye ink! v5/pallet-contracts na ink! v6/pallet-revive bila ushahidi wa runtime.

Commands za ukaguzi:
```bash
rustc --version
cargo --version
rustup show
cargo contract --version
rustup target list --installed
```

### Test 4.1 — Toolchain
- [ ] Commands zina-run bila error.
- [ ] Versions zimerekodiwa.
- [ ] wasm target ipo.
- [ ] cargo-contract inalingana na ink! na runtime.

## 5. Build contract

Kutoka `contracts/portlguard_lite/`:
```bash
cargo check
cargo test
cargo contract build --release
```

### Test 5.1 — Build verification
- [ ] cargo check imefaulu.
- [ ] cargo test imefaulu.
- [ ] cargo contract build --release imefaulu.
- [ ] Wasm na metadata artifacts zipo.
- [ ] Build logs zimehifadhiwa.
- [ ] SHA-256 ya Wasm na metadata imerekodiwa.

**Ushahidi:** Terminal output, artifact names/sizes, checksums na commit SHA.

## 6. Tests

Angalia [test plan](../testing/PORTLGuardLite-TEST-PLAN.md). Unit tests za ink! si mbadala wa Contracts-pallet integration tests. Thibitisha failed call, storage state na event rollback kwenye compatible node.

## 7. Host functions na pallet-contracts

Host functions ni interfaces zinazotolewa na runtime kwa contract kupitia ink! environment. Si smart contracts tofauti za PORTLG. Thibitisha kwamba runtime imewezesha kila host function/chain extension inayohitajika.

KASM guide inaeleza kuwa message inayorudisha `Err` inapaswa kusababisha Contracts call/extrinsic failure na rollback ya transaction changes. Thibitisha kwa integration test kwenye node inayolingana na target runtime; Rust unit test pekee haitoshi.

## 8. Bridge rewards integration

Tazama [Portaldot Bridge integration plan](../bridge/PORTALDOT-BRIDGE-INTEGRATION.md). Integration inabaki BLOCKED hadi official Bridge API/event semantics, finality rules na Mainnet availability zithibitishwe. Points ni off-chain; eligible activity ni Portaldot Bridge pekee, bila swaps. Deduplication ya transaction/message ID ni lazima.

## 9. Mainnet deployment gate

Kabla ya upload:
- [ ] Source review na Solidity parity imekamilika.
- [ ] Current branch build/test evidence imehifadhiwa.
- [ ] Metadata/topics/selectors zimekaguliwa.
- [ ] Wasm checksum imerekodiwa.
- [ ] Mainnet Contracts pallet na ink! compatibility zimethibitishwa.
- [ ] Dry-run, weight, storage deposit na fee zimeeleweka.
- [ ] Owner account, key custody na recovery vimepitiwa.
- [ ] Independent security review imekamilika au risk acceptance imeandikwa.

Deployment sequence, ikiwa runtime inaunga mkono:
1. Upload Code.
2. Instantiate.
3. Query owner na paused state.
4. Test pause/unpause na protected_action kwa kiwango kilichoidhinishwa.
5. Rekodi contract address, code hash, extrinsic hashes, block numbers na metadata.

Usiweke seed phrase/private key kwenye GitHub, Colab au chat. Usitumie development keys kama `//Alice` kwenye Mainnet.

## 10. Post-deployment evidence

- [ ] Contract address na code hash.
- [ ] Upload/instantiate transaction hashes na blocks.
- [ ] Runtime version wakati wa deployment.
- [ ] Query results na event decoding.
- [ ] Explorer links rasmi.
- [ ] Deployment operator na approval record (bila secrets).

**Deployment status ya sasa:** NOT DEPLOYED. Usitangaze deployment au verification mpaka ushahidi huu upatikane.
