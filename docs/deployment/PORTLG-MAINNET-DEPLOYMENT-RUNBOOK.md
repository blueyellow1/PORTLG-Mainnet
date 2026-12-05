# PORTLG Mainnet Deployment Runbook

**Lengo:** Kujenga, kupima, kuthibitisha na ku-deploy PORTLGuardLite kwenye PortalDot Mainnet kwa kufuata mwongozo wa Building KASM Applications na nyaraka za mradi.

**Kanuni kuu:** PORTLG itakuwa na contract moja tu ya PORTLGuardLite. EVM/Solidity guide itahifadhiwa kama reference tofauti; haitamaanisha kwamba tutadeploy contract ya pili. Njia ya mwisho ya deployment itachaguliwa baada ya kuthibitisha runtime halisi ya PortalDot Mainnet.

## 0. Hali ya sasa na sheria za kazi

- [ ] NOT STARTED — Thibitisha runtime ya PortalDot Mainnet na uwezo wa pallet-contracts.
- [ ] NOT STARTED — Linganisha ink! source na Solidity source ya awali.
- [ ] NOT STARTED — Rekebisha draft ya ink! kulingana na ulinganisho.
- [ ] NOT STARTED — Endesha tests zote.
- [ ] NOT STARTED — Tengeneza Wasm na metadata.
- [ ] NOT STARTED — Fanya dry-run ya upload na instantiate.
- [ ] NOT STARTED — Upload code na instantiate baada ya idhini.
- [ ] NOT STARTED — Thibitisha contract kwa kusoma na kutuma messages.
- [ ] NOT STARTED — Tathmini upgrade, migration na termination policy.

**Status zinazotumika:** NOT STARTED, IN PROGRESS, PASSED, FAILED, BLOCKED.

Usibadilishe status kuwa PASSED bila output au ushahidi unaoonyesha mafanikio.

## 1. Hifadhi nyaraka na source

Nyaraka za msingi zinazopaswa kubaki kwenye repository:

- Building KASM Applications (Markdown, PDF na Word source copies).
- KVM / EVM development guide.
- CHATGPT-COLAB-GUIDE.md.
- Cargo.toml na lib.rs.
- Solidity source ya awali ya PORTLGuardLite, itakapopatikana.

Kabla ya kuhamisha au kufuta faili, tengeneza backup na hakikisha nakala zake zinafunguka. Usifute nyaraka za awali bila idhini.

### Test 1.1 — Repository integrity

- [ ] Thibitisha kwamba guide za KASM na KVM/EVM zipo.
- [ ] Thibitisha kwamba Cargo.toml na lib.rs zipo.
- [ ] Thibitisha kwamba backup branch ipo.
- [ ] Rekodi commit SHA ya source iliyokaguliwa.

**Ushahidi:** GitHub links, commit SHA na orodha ya mafaili.

## 2. Thibitisha PortalDot Mainnet runtime

Kabla ya build/deployment, pata ushahidi rasmi na wa sasa kuhusu:

- Mainnet RPC/WebSocket endpoint.
- Chain name, chain ID au genesis hash inayotambulisha chain.
- Runtime version na spec version.
- Kama runtime ina Contracts pallet (pallet-contracts).
- Contracts API zinazotumika, ikiwemo upload code, instantiate, call na query.
- Ink! version na contract ABI/metadata compatibility.
- Wasm execution environment na supported imports/host functions.
- Weight limits, gas pricing, storage deposit na existential deposit.
- SS58 address format/prefix na explorer rasmi.
- Kama code replacement, migration na termination vinawezeshwa.

**Usibuni endpoint, chain ID, SS58 prefix, fees au runtime version.** Thibitisha kupitia PortalDot official documentation, official endpoint na chain metadata.

### Test 2.1 — Network compatibility

- [ ] RPC inajibu.
- [ ] Endpoint inatambulisha Mainnet sahihi.
- [ ] Runtime version imerekodiwa.
- [ ] Contracts pallet ipo na APIs zake zinasomeka.
- [ ] Ink! 5.1.1 compatibility imethibitishwa au toleo linalofaa limechaguliwa.
- [ ] Weight/deposit limits zinajulikana.

**PASS condition:** Vipengele vinavyohitajika vimehakikiwa kwa ushahidi. Vinginevyo deployment inabaki BLOCKED.

## 3. Kagua architecture na source code

### 3.1 Contract scope

PORTLGuardLite ndiyo contract pekee ya PORTLG. Scope yake ya sasa:

- Constructor: deployer anakuwa owner.
- owner(): kusoma owner.
- paused(): kusoma pause state.
- pause(): owner pekee anaruhusiwa kusimamisha protected operation.
- unpause(): owner pekee anaruhusiwa kurudisha protected operation.
- protected_action(): inaruhusiwa tu contract ikiwa haijasimamishwa.
- Events na errors zilingane na specification iliyokubaliwa.

Automatic Threat Detection ni off-chain. Contract hii haiwezi kusimamisha kiholela wallet, contract nyingine au PortalDot chain nzima. Haitafanya kila security scan kuwa transaction ya blockchain.

### 3.2 Source comparison — lazima kabla ya final build

Solidity source imepatikana kwenye repository ya awali ya PORTLG. Ink! draft imesasishwa ili SecurityAlert iwe na caller/user kama topic pamoja na action string. protected_action() haitumii counter. Bado tunahitaji kuthibitisha generated metadata/topics na E2E revert/rollback.

- [x] Pata Solidity source ya awali kutoka https://github.com/blueyellow1/portaldot-hackathon-2026-portlg-wilkris/blob/main/contracts/PORTLGuardLite.sol.
- [x] Linganisha functions, access control, state changes na event declarations.
- [x] Thibitisha protectedAction haina counter; inatoa SecurityAlert(user, action) pekee.
- [x] Thibitisha Paused/Unpaused na indexed fields zake.
- [ ] Thibitisha metadata/topics na transaction-level revert/rollback kwa E2E tests.

**PASS condition:** Hakuna TODO ya behavior iliyobaki kwenye contract inayotarajiwa ku-deploy; tofauti zote zimeelezwa na kuidhinishwa.

## 4. Rust, ink! na build environment

Tumia mazingira safi na rekodi versions za:
- Rust toolchain.
- Cargo.
- wasm target.
- cargo-contract.
- ink! dependency.
- PortalDot runtime compatibility.

Fuata version matrix ya PortalDot na KASM guide. Usichanganye ink! v5/pallet-contracts na ink! v6/pallet-revive bila uthibitisho wa runtime.

### Commands za awali

~~~bash
rustc --version
cargo --version
rustup show
cargo contract --version
~~~

### Test 4.1 — Toolchain check

- [ ] Commands zote zina-run bila error.
- [ ] Versions zimerekodiwa.
- [ ] wasm target ipo.
- [ ] cargo-contract version inalingana na ink!/runtime compatibility.

**Ushahidi:** Output ya versions na mazingira yaliyotumika.

## 5. Build contract

Kwenye folder ya contract yenye Cargo.toml:

~~~bash
cargo check
cargo test
cargo contract build --release
~~~

Build inapaswa kutoa Wasm na metadata/artifact zinazohitajika na cargo-contract. Majina na paths halisi zithibitishwe kwa output ya build, si kudhaniwa.

### Test 5.1 — Build verification

- [ ] cargo check imefaulu.
- [ ] cargo test imefaulu.
- [ ] cargo contract build --release imefaulu.
- [ ] Wasm artifact ipo na si tupu.
- [ ] Metadata artifact ipo.
- [ ] Build logs zimehifadhiwa.
- [ ] SHA-256 ya Wasm imehesabiwa na kurekodiwa.

**Ushahidi:** Terminal output, artifact names, Wasm SHA-256 na commit SHA.

## 6. Contract unit tests

Tests zilizopo kwenye draft ya lib.rs ni mwanzo tu. Baada ya source comparison, endesha na kupanua tests zifuatazo:

| ID | Test | Matokeo yanayotakiwa |
|---|---|---|
| UT-01 | Constructor | Deployer anakuwa owner; paused inaanza false |
| UT-02 | owner query | Inarudisha owner sahihi |
| UT-03 | pause by owner | Inabadilisha paused kuwa true |
| UT-04 | pause by non-owner | Inarudisha NotOwner; state haibadiliki |
| UT-05 | unpause by owner | Inabadilisha paused kuwa false |
| UT-06 | unpause by non-owner | Inarudisha NotOwner; state haibadiliki |
| UT-07 | double pause | Inarudisha AlreadyPaused |
| UT-08 | unpause while active | Inarudisha NotPaused |
| UT-09 | protected action active | Inafaulu na kufanya state change iliyokubaliwa |
| UT-10 | protected action paused | Inarudisha ContractPaused; state haibadiliki |
| UT-11 | action after unpause | Inafaulu baada ya unpause |
| UT-12 | events | Paused/Unpaused na SecurityAlert zina fields sahihi |
| UT-13 | overflow/edge cases | Hakuna arithmetic/state behavior isiyotarajiwa |
| UT-14 | storage invariants | Calls zilizokataliwa hazibadilishi storage |

### Test 6.1 — Test suite acceptance

- [ ] Tests zote zime-run.
- [ ] Hakuna failed test.
- [ ] Output ya kila test suite imehifadhiwa.
- [ ] Tests zinaendana na Solidity source/specification.

**Muhimu:** Test zilizopo sasa ni tano tu; UT-01 hadi UT-14 ni acceptance checklist, si madai kwamba zote tayari zimeandikwa au zimefaulu.

## 7. Host Functions na pallet-contracts checks

Host functions ni interfaces za runtime ambazo contract hutumia kupitia ink! environment. Hatutaziandika kama smart contracts tofauti. Kwa mujibu wa *Building KASM Applications*, contract inaendesha Wasm ndani ya sandbox na haiwezi kufikia moja kwa moja OS, database au Storage API za runtime. Inatumia ink! Environment API kama wrapper ya host functions zinazotolewa na runtime.

Kabla ya kutumia host function au chain extension maalum, hakiki kwamba runtime ya target imeiwezesha na kwamba API/version yake inalingana. Mwongozo unaorodhesha account/environment, storage, hashing, contract calls, code hash, code replacement na termination; pia unaonya kuwa runtime calls na XCM/chain extensions zinahitaji kuwezeshwa upande wa chain.

**Error/revert semantics:** Mwongozo wa KASM unasema kuwa ink! message inayorudisha `Err` husababisha contract call/extrinsic kushindwa na state/event changes za transaction hiyo kurudishwa nyuma. Kwa hiyo tests zetu lazima zithibitishe failure ya transaction na rollback, si kuangalia tu kuwa return value ni `Err`.

Kagua mahitaji ya contract kuhusu:
- Caller/account identity.
- Storage read/write.
- Event emission.
- Environment information (block/time ikiwa inahitajika).
- Hashing/cryptographic interfaces ikiwa zinahitajika.
- Cross-contract calls ikiwa zitatumika.
- Weight metering na storage deposit.

Kagua upande wa runtime:
- Wasm execution.
- Contract upload.
- Contract instantiation.
- Contract message call na read-only query.
- Weight/gas limits.
- Storage deposit rules.
- Code hash na code replacement policy.
- Termination support na restrictions.

### Test 7.1 — Runtime interface compatibility

- [ ] Imports zinazohitajika na Wasm zinaungwa mkono na runtime.
- [ ] Contract metadata inakubalika na tooling.
- [ ] Contracts APIs zinapatikana.
- [ ] Weight na deposit limits zimeeleweka.
- [ ] Dry-run/query inafanya kazi kwenye mazingira yanayofaa.

## 8. Upload Code

Upload huweka Wasm code kwenye chain na kutoa code hash; haimaanishi contract instance tayari imeundwa.

Mtiririko:
1. Chagua Wasm artifact iliyojengwa na kupimwa.
2. Hakiki SHA-256 na commit source.
3. Unganisha wallet/account ya deployment kwa njia salama.
4. Fanya dry-run/weight estimation.
5. Kagua fee, storage deposit na destination chain.
6. Pata idhini ya mtumiaji kabla ya transaction halisi.
7. Upload code.
8. Rekodi code hash, transaction hash na block number.

### Test 8.1 — Upload acceptance

- [ ] Dry-run imefaulu.
- [ ] Wasm hash inalingana na artifact iliyoidhinishwa.
- [ ] Code hash imerudishwa.
- [ ] Explorer inaonyesha upload transaction iliyofaulu.
- [ ] Code hash inasomwa/inaonekana kwenye chain.

Usitumie account ya majaribio kama //Alice kwenye Mainnet. Usishiriki seed phrase, mnemonic au private key.

## 9. Instantiate

Instantiate hutumia code hash iliyopakiwa kuunda contract instance na address yake.

Mtiririko:
1. Hakiki code hash.
2. Kagua constructor na initial storage.
3. Fanya dry-run.
4. Kagua weight, gas, endowment na storage deposit.
5. Thibitisha deployer/owner account.
6. Omba idhini kabla ya instantiate halisi.
7. Rekodi contract address, transaction hash na block.

### Test 9.1 — Instantiate acceptance

- [ ] Instantiation dry-run imefaulu.
- [ ] Constructor imekamilika bila error.
- [ ] Contract address imerudishwa.
- [ ] owner query inarudisha deployer.
- [ ] is_paused query inarudisha false.
- [ ] Contract inaonekana kwenye explorer ikiwa explorer inaunga mkono hilo.

## 10. Execute na query messages

Tumia contract address na metadata sahihi.

### Read-only queries
- [ ] owner() inarudisha owner.
- [ ] paused() inarudisha hali sahihi.

### State-changing messages
- [ ] protected_action() inafaulu ikiwa active.
- [ ] pause() inafaulu kwa owner.
- [ ] protected_action() inakataliwa ikiwa paused.
- [ ] unpause() inafaulu kwa owner.
- [ ] protected_action() inafaulu tena baada ya unpause.
- [ ] Non-owner hawezi kuita pause/unpause.
- [ ] Events zinaonekana na data yake ni sahihi.

Kwa kila transaction hifadhi: method, caller role (si secret), dry-run result, transaction hash, block, event na final state.

## 11. Upgrade policy

Upgrade si hatua ya lazima na haimaanishi kwamba kila pallet-contracts runtime inaunga mkono upgrade kwa namna ileile.

Kabla ya upgrade:
- [ ] Thibitisha runtime inaunga mkono code replacement.
- [ ] Thibitisha contract ina njia sahihi ya kuruhusu upgrade.
- [ ] Owner authorization imejaribiwa.
- [ ] Storage compatibility imechambuliwa.
- [ ] Toleo jipya limepitisha tests zote.
- [ ] Backup ya source, Wasm, metadata na state muhimu imehifadhiwa.
- [ ] Dry-run na impact review zimekamilika.

### Test 11.1 — Upgrade acceptance

- [ ] Unauthorized upgrade imekataliwa.
- [ ] Authorized upgrade inafanya kazi tu ikiwa imewezeshwa.
- [ ] State muhimu imebaki salama.
- [ ] Queries na messages zote zinafanya kazi baada ya upgrade.

Ikiwa upgrade mechanism haipo au runtime hairuhusu, weka status BLOCKED/NOT SUPPORTED; usibuni njia ya kuzunguka.

## 12. Migration policy

Migration ni mabadiliko ya storage/data ili kuendana na schema mpya. Si sawa moja kwa moja na upload ya Wasm au kubadilisha code hash.

- [ ] Andika storage schema ya zamani na mpya.
- [ ] Tambua fields zinazoongezwa, kuondolewa au kubadilishwa.
- [ ] Tengeneza migration strategy inayolingana na ink!/runtime.
- [ ] Jaribu migration kwenye local/test environment yenye data ya mfano.
- [ ] Hakiki owner, paused state na data zote muhimu baada ya migration.
- [ ] Hifadhi rollback/recovery plan inayowezekana.

### Test 12.1 — Migration acceptance

- [ ] Data ya awali haijapotea.
- [ ] Data mpya inasomeka.
- [ ] Contract inafanya kazi baada ya migration.
- [ ] Failure path imejaribiwa kabla ya Mainnet.

Usifanye migration kwenye Mainnet bila rehearsal na backup plan.

## 13. Termination policy

Termination inaweza kusitisha contract instance na kuathiri upatikanaji wa code/state na salio kulingana na runtime. Si sawa na pause.

- [ ] Thibitisha kama runtime inaunga mkono termination.
- [ ] Thibitisha masharti na mamlaka yanayoweza kuiita.
- [ ] Elewa kinachotokea kwa storage na salio.
- [ ] Weka policy ya project na approval requirement.
- [ ] Jaribu kwenye local/test environment pekee.

### Test 13.1 — Termination acceptance

- [ ] Termination behavior imeeleweka kutoka runtime implementation/docs.
- [ ] Unauthorized termination imekataliwa pale inapohusika.
- [ ] Madhara kwa storage na balance yameandikwa.
- [ ] Hakuna termination ya Mainnet bila idhini maalum.

**Default policy:** usiite terminate kwenye Mainnet kama sehemu ya deployment ya kawaida.

## 14. Mainnet deployment gate

Deployment halisi inaruhusiwa tu baada ya checklist hii yote kupita:

- [ ] Mainnet endpoint na chain identity zimethibitishwa.
- [ ] pallet-contracts na ink! compatibility zimethibitishwa.
- [ ] Solidity-to-ink! behavior comparison imekamilika.
- [ ] Unit tests zote zimefaulu.
- [ ] Build release imefaulu.
- [ ] Wasm na metadata zimehifadhiwa.
- [ ] Security review imekamilika kwa scope iliyokubaliwa.
- [ ] Weight, fees na storage deposits zimekaguliwa.
- [ ] Dry-run upload na instantiate zimefaulu.
- [ ] Deployment account imeandaliwa salama.
- [ ] Mtumiaji ametoa idhini ya transaction halisi.

Ikiwa kipengele chochote muhimu hakijathibitishwa, deployment inabaki BLOCKED.

## 15. Deployment evidence log

Jaza baada ya kila hatua; usiweke secrets.

| Field | Value |
|---|---|
| Repository | https://github.com/blueyellow1/PORTLG-Mainnet |
| Source commit SHA | TODO |
| Rust version | TODO |
| cargo-contract version | TODO |
| ink! version | 5.1.1 draft; compatibility pending |
| PortalDot runtime/spec version | TODO |
| Mainnet RPC source | TODO |
| Chain identity | TODO |
| Wasm SHA-256 | TODO |
| Code hash | TODO |
| Upload transaction | TODO |
| Contract address | TODO |
| Instantiate transaction | TODO |
| Deployment block | TODO |
| Test report location | TODO |
| Deployment status | NOT STARTED |

## 16. Project scope boundaries

- Contract moja tu: PORTLGuardLite.
- Automatic Threat Detection inafanya kazi off-chain.
- Contract inalinda operations zake tu; haisimamishi arbitrary external wallets/contracts au chain nzima.
- Hakuna Swap feature.
- Market data na PORTLG POT Market Cap ni huduma za backend/frontend; hazihitaji contract nyingine kwa sababu tu ya kuonyesha data.
- Rewards/points ni off-chain isipokuwa design tofauti iidhinishwe baadaye.
- Hakuna private keys, mnemonic au seed phrases kwenye GitHub, Colab, logs au ChatGPT.
- Usidai build, test, upload, deployment, audit au verification imefaulu bila ushahidi.

## 17. Kumbukumbu ya kila session

Baada ya kila kazi, ongeza:
- Tarehe na muda.
- Hatua iliyofanyiwa kazi.
- Commands zilizotumika.
- Output muhimu (ondoa secrets).
- PASS/FAIL/BLOCKED.
- Commit SHA au transaction hash.
- Kazi inayofuata.

**Msimamo wa sasa:** ink! source ni draft; haijathibitishwa kwa build/tests/deployment. Kwanza tunakamilisha source comparison na runtime compatibility, kisha tunasonga hatua kwa hatua kuelekea Mainnet.
