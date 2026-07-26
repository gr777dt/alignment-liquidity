# Meteora Production Closure v3.0 Upstream Evidence

This file records only facts tied to an exact reviewed source revision,
deterministic derivation, finalized account response, reproducible build,
committed fixture, or recorded hash. A field marked **Pending Phase 2** is not
final release evidence.

## Evidence classes

Every final claim must identify one or more of:

- exact source path, repository, commit, and tree;
- exact command and exit status;
- raw finalized RPC response and shared context slot;
- pinned-library account decode;
- committed artifact path, size, and SHA-256;
- deterministic local-validator proof.

## Frozen toolchain and dependency graph

| Field | Pinned value |
| --- | --- |
| Rust | `1.93.0` |
| Edition | `2021` |
| Anchor CLI | `1.0.2` |
| `anchor-lang` | `=1.0.2` |
| `anchor-spl` | `=1.0.2` |
| Agave/Solana | `3.1.10` |
| Package manager | Cargo |
| Lockfile | Committed `Cargo.lock`, SHA-256 `7c3972ff1f8dd1dd4620ef7979261bfd8603be637cae822aafcfe717f77e3c0d` at the v3.0 starting commit |

The direct Meteora dependency remains:

```text
repository: https://github.com/MeteoraAg/damm-v2.git
commit:     bdd8a1e355f484b3cff131578a662c560b97b72f
release:    0.2.2
program:    cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG
```

The matching IDL artifact commit remains
`85b0e88dca74b5b8ee4d078624baaa29418253ed`.

## Meteora repository and revision

| Field | Pinned value |
| --- | --- |
| Program repository | `https://github.com/MeteoraAg/damm-v2` |
| Exact program-source commit | `bdd8a1e355f484b3cff131578a662c560b97b72f` |
| Exact program-source tree | `7102a49d2324e84ac7c339b7f55e7d156b2dea72` |
| Release identity | `0.2.2` |
| CPI crate | `programs/cp-amm` at the exact source commit |
| SDK repository | `https://github.com/MeteoraAg/damm-v2-sdk` |
| Matching SDK commit | `85b0e88dca74b5b8ee4d078624baaa29418253ed` |
| SDK tree | `9c0b9c0761fd92a54c9a57e33ce33ac76f9cd006` |
| IDL source | `src/idl/cp_amm.json` at the matching SDK commit |
| Program ID | `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG` |

The pinned source checkout is retained under the ignored path
`.codex-logs/source-fixture-audit/damm-v2`.

## Reproducible source-built fixture

| Field | Evidence |
| --- | --- |
| Fixture | `tests/fixtures/cp_amm.so` |
| Feature profile | Production build; no `local` feature |
| Build command | `CARGO_NET_OFFLINE=true anchor build --ignore-keys` |
| Size | `1,523,720` bytes |
| SHA-256 | `b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63` |
| Matching IDL | `idls/cp_amm.json`, `153,207` bytes |
| IDL SHA-256 | `77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7` |
| Source lockfile SHA-256 | `e330ff3ed081aa894cc2b16030d39f6e8bda969ba7459c63aa3b06226be92673` |

The inherited reproducible build completed with Rust 1.93.0, Anchor 1.0.2,
and Agave 3.1.10. The source ELF and IDL compared byte-for-byte with the
committed files. Phase 2 must rerun this proof for v3.0.

## Deployed-program fixture

Inherited evidence at the v3.0 starting commit:

| Field | Recorded value |
| --- | --- |
| Program account | `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG` |
| ProgramData | `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH` |
| ProgramData derivation bump | `253` |
| Finalized capture slot | `435141378` |
| API version | `4.1.0` |
| Deployment slot | `428936648` |
| Observed upgrade authority | `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd` |
| Fixture | `tests/fixtures/cp_amm_live_deploy-428936648_capture-435141378.so` |
| Size | `2,174,352` bytes |
| SHA-256 | `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb` |
| Raw response | `tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.response.json` |
| Raw response SHA-256 | `09241d6a53f5997d0c9d0e059bba836689c148f875ee3df966c1519fd2b8a3bb` |
| Program-show cross-check SHA-256 | `f934c3ce87f509a4dbb014daa5381160aac1e202f87efb0d063729ee17d4befd` |

The inherited deployed ELF differs from the source-built fixture and is
650,632 bytes larger. This is valid historical orientation, but v3.0 requires
a fresh finalized program/ProgramData capture and a separately named pinned
fixture in Phase 2.

The deployed program remains upgradeable unless the fresh ProgramData state
proves otherwise. Its current upgrade authority can change program behavior
after the reviewed snapshot; this remains an explicit production trust
boundary.

## Reviewed Meteora source

All paths below refer to source commit
`bdd8a1e355f484b3cff131578a662c560b97b72f`.

| Source path | Reviewed behavior |
| --- | --- |
| `programs/cp-amm/src/lib.rs` | Program ID and public initialization, add-liquidity, permanent-lock, and removal entrypoints |
| `programs/cp-amm/src/constants.rs` | Sqrt-price limits, fee constants, and PDA seed prefixes |
| `programs/cp-amm/src/const_pda.rs` | Pool-authority and event-authority derivations |
| `programs/cp-amm/src/instructions/initialize_pool/ix_initialize_customizable_pool.rs` | Account order, deterministic creation accounts, token A/B badges, transfer-fee-inclusive initial funding, position creation, activation, and alpha-vault behavior |
| `programs/cp-amm/src/params/fee_parameters.rs` | Static/dynamic fee and Compounding-BPS parameters |
| `programs/cp-amm/src/base_fee/fee_time_scheduler.rs` | 27-byte fixed-fee scheduler layout |
| `programs/cp-amm/src/params/activation.rs` | Activation and alpha-vault parameters |
| `programs/cp-amm/src/utils/activation_handler.rs` | Timestamp activation semantics |
| `programs/cp-amm/src/liquidity_handler/compounding_liquidity.rs` | Full-range Compounding initial amounts and dead liquidity |
| `programs/cp-amm/src/instructions/ix_add_liquidity.rs` | Native maximum thresholds, inclusive debits, position authority, and exact liquidity delta |
| `programs/cp-amm/src/instructions/ix_permanent_lock_position.rs` | NFT authority and exact unlocked-to-permanent transition |
| `programs/cp-amm/src/instructions/ix_remove_liquidity.rs` | Removal limited to unlocked liquidity |
| `programs/cp-amm/src/state/pool.rs` | Pool identity, configuration, reserves, protocol fees, liquidity, and permanent-lock totals |
| `programs/cp-amm/src/state/position.rs` | Position identity and unlocked, vested, and permanently locked liquidity |
| `programs/cp-amm/src/state/fee.rs` | Fee storage and Compounding split |
| `programs/cp-amm/src/utils/token.rs` | Legacy/Token-2022 acceptance, extension rules, badges, transfer fees, and ATA validation |
| `programs/cp-amm/src/state/token_badge.rs` | 160-byte badge payload |
| `programs/cp-amm/src/instructions/operator/ix_create_token_badge.rs` | Badge PDA, allocation, and supported-mint rejection |
| SDK `src/idl/cp_amm.json` | Instruction, account, type, and error discriminators |

## Canonical instruction discriminators

```text
initialize_customizable_pool = [20, 161, 241, 24, 189, 221, 180, 2]
add_liquidity                = [181, 157, 89, 67, 143, 182, 52, 72]
permanent_lock_position      = [165, 176, 125, 6, 231, 171, 186, 213]
remove_liquidity             = [80, 85, 209, 72, 24, 206, 177, 108]
```

## Canonical Meteora account order

`initialize_customizable_pool`:

```text
creator
position_nft_mint [w,s]
position_nft_account [w]
payer [w,s]
pool_authority
pool [w]
position [w]
token_a_mint
token_b_mint
token_a_vault [w]
token_b_vault [w]
payer_token_a [w]
payer_token_b [w]
token_a_program
token_b_program
token_2022_program
system_program
event_authority
program
remaining[0] token-A badge/sentinel
remaining[1] token-B badge/sentinel
```

`add_liquidity`:

```text
pool [w]
position [w]
token_a_account [w]
token_b_account [w]
token_a_vault [w]
token_b_vault [w]
token_a_mint
token_b_mint
position_nft_account
signer [s]
token_a_program
token_b_program
event_authority
program
```

`permanent_lock_position`:

```text
pool [w]
position [w]
position_nft_account
signer [s]
event_authority
program
```

`remove_liquidity`:

```text
pool_authority
pool [w]
position [w]
token_a_account [w]
token_b_account [w]
token_a_vault [w]
token_b_vault [w]
token_a_mint
token_b_mint
position_nft_account
signer [s]
token_a_program
token_b_program
event_authority
program
```

## Canonical Meteora derivations

All use program ID `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG`:

```text
pool authority:
  [b"pool_authority"]
  = HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC

customizable pool:
  [b"cpool", max(token_a_mint, token_b_mint), min(token_a_mint, token_b_mint)]

position:
  [b"position", position_nft_mint]

position NFT token account:
  [b"position_nft_account", position_nft_mint]

token vault:
  [b"token_vault", mint, pool]

token badge/sentinel:
  [b"token_badge", mint]

event authority:
  [b"__event_authority"]
  = 3rmHSu74h1ZcmAisVcWerTCiRDQbUrBKmcwptYGjHfet
```

For the customizable-pool seeds, `max` and `min` use bytewise Pubkey ordering,
matching the pinned source's `max_key` and `min_key` behavior.

The wrapper position-NFT mint uses wrapper program ID
`EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv` and seeds:

```text
[b"meteora_position_nft", launch]
```

## Frozen pool behavior

The v3.0 wrapper must encode:

```text
product:                 customizable DAMM v2
liquidity mode:          full-range Compounding
token A:                 registered base
token B:                 canonical WSOL
base trading fee:        25 BPS
CollectFeeMode:          Compounding = 2
compounding fee share:   10,000 BPS
dynamic fee:             disabled
activation type:         timestamp = 1
activation point:        current transaction timestamp
alpha vault:             disabled
stored range:            0 to u128::MAX
creator/position owner:  wrapper protocol-authority PDA
```

At 10,000 Compounding BPS, 100% of the LP-owned trading-fee share compounds
into pool reserves. Protocol fees remain separate, and this mode does not use
the ordinary pending-position-fee path.

The fixed fee scheduler stores:

```text
u64 cliff_fee_numerator = 2_500_000
u16 number_of_period    = 0
u64 period_frequency    = 0
u64 reduction_factor    = 0
u8  base_fee_mode       = 0
```

## Dead liquidity and permanent locking

Pinned dead liquidity:

```rust
pub const DEAD_LIQUIDITY: u128 = 100 << 64;
```

Initialization requires liquidity greater than this value. The position
initially receives:

```text
initial_unlocked = initial_liquidity - DEAD_LIQUIDITY
```

The wrapper must reload the position, permanently lock that exact observed
amount, then prove:

```text
unlocked_liquidity = 0
vested_liquidity = 0
permanent_locked_liquidity = initial_unlocked
```

Later `add_liquidity` adds exactly `liquidity_delta` as unlocked liquidity.
Its `token_a_amount_threshold` and `token_b_amount_threshold` arguments are
maximums. Meteora computes each transfer-fee-inclusive token total and requires
that total to be less than or equal to its corresponding threshold before
transfer. `permanent_lock_position` must move the exact liquidity delta to
permanent locked liquidity. `remove_liquidity` can subtract only from unlocked
liquidity and therefore cannot remove permanently locked units.

## Base-mint validation

The pinned `utils/token.rs` accepts every initialized legacy SPL Token mint.
For Token-2022, permissionless acceptance allows only:

```text
TransferFeeConfig
MetadataPointer
TokenMetadata
TransferHook with both program_id and authority unset
```

Any other Token-2022 profile requires its canonical Meteora TokenBadge. The
badge is a 168-byte Anchor account owned by the Meteora program:

```text
8-byte TokenBadge discriminator
32-byte embedded mint
128-byte zero padding
```

The badge PDA uses `[b"token_badge", mint]`. Both token-A and token-B sentinel
addresses are supplied in fixed remaining-account order even when initialized
badge data is not required.

Initial and later token debits include transfer fees according to pinned SPL
and Meteora calculations.

## Canonical WSOL identity

Frozen constants:

```text
mint:
  So11111111111111111111111111111111111111112

owner/token program:
  TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA

decimals:
  9
```

Pinned source locations:

| Fact | Source |
| --- | --- |
| Native mint constant and decimals | Workspace-resolved `spl-token-interface-2.0.0/src/native_mint.rs` |
| Legacy Mint and Account layouts | Workspace-resolved `spl-token-interface-2.0.0/src/state.rs` |
| Native-account initialization, transfer, and synchronization | Workspace-resolved `spl-token-9.0.0/src/processor.rs` |
| `SyncNative` instruction | Workspace-resolved `spl-token-interface-2.0.0/src/instruction.rs` |
| ATA derivation | Workspace-resolved `spl-associated-token-account-interface-2.0.0/src/address.rs` |
| Meteora legacy-mint acceptance | Pinned `programs/cp-amm/src/utils/token.rs` |
| Badge remaining-account order | Pinned `ix_initialize_customizable_pool.rs` |
| Meteora WSOL fixture | Pinned `tests/helpers/svm.ts` |
| Lamport funding plus `sync_native` | Pinned `tests/helpers/token.ts` |

The canonical WSOL mint is an initialized 82-byte legacy SPL Token mint with:

```text
mint authority:   None
supply:           0
decimals:         9
initialized:      true
freeze authority: None
extensions:       none
```

Phase 1 source audit observed raw mint-data SHA-256
`b0f919425a529f4971ef8dabd535aec34947d5c8c4885df80dae91635b98c5f3`.
Phase 2 must preserve a same-context finalized WSOL mint/badge response and
independently decode the bytes before this becomes final capture evidence.

## WSOL badge sentinel

Canonical Meteora WSOL badge/sentinel derivation:

```text
seeds:   [b"token_badge", WSOL_MINT]
address: 8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP
bump:    255
```

Pinned Meteora accepts legacy SPL Token mints before reading badge data. The
initializer therefore requires this canonical sentinel address in token-B
remaining-account position, but no initialized TokenBadge data for WSOL.
Pinned badge creation rejects supported mints.

The Phase 1 source audit observed the sentinel account absent in a provisional
same-context finalized response at slot `435277768`. Phase 2 must recapture and
commit the exact response.

## Canonical protocol-authority WSOL ATA

Wrapper derivations at the v3.0 starting program ID:

```text
Config:
  522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a
  bump 248

protocol authority:
  6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN
  bump 255

canonical protocol-authority WSOL ATA:
  5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK
  bump 255
```

The ATA derivation uses:

```text
Associated Token Program:
  ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL

owner:
  6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN

token program:
  TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA

mint:
  So11111111111111111111111111111111111111112

seeds:
  [owner, token_program, mint]
```

## WSOL native-account semantics

A legacy token account is 165 bytes. Relevant fields:

```text
amount:    bytes 64..72, synchronized raw WSOL units
state:     byte 108
is_native: bytes 109..121, COption<u64>
```

`is_native = Some(reserve)` marks a native WSOL account and stores its
rent-exempt reserve. The provisional Phase 1 runtime observation for 165 bytes
is `2,039,280` lamports; this exact numeric value is **Pending Phase 2 runtime
proof**.

Native-account initialization sets:

```text
amount = account_lamports - native_reserve
```

After later System Program funding, `SyncNative` recomputes the synchronized
amount. It rejects a reduction below the current raw amount and rejects a
non-native token account.

Wrapper validation must require:

```text
lamports >= native_reserve + synchronized_raw_amount
unsynchronized_surplus =
    lamports - native_reserve - synchronized_raw_amount
```

Only `synchronized_raw_amount` is WSOL for debit, liability, and cumulative
accounting. Positive unsynchronized surplus is harmless. Native token transfer
changes synchronized raw amount and lamports together and therefore preserves
pre-existing unsynchronized surplus.

## WSOL capture fields required in Phase 2

The committed Phase 2 evidence must contain:

- finalized endpoint class and shared context slot;
- exact request and response;
- owner, executable flag, lamports, rent epoch, space, and raw bytes;
- raw mint-data SHA-256;
- pinned-library decoded mint fields;
- canonical badge-sentinel derivation and lookup result;
- canonical ATA derivation;
- runtime-created native WSOL source proof;
- transfer, `sync_native`, positive unsynchronized-surplus, underbacking,
  invalid-reserve, and non-native results.

## Local deterministic base fixtures

The existing generic badge-required fixture remains reusable:

| Address | Owner | Data | Purpose |
| --- | --- | --- | --- |
| `Gx94yFBPZ4bQu5EtAqG6zPNuxEFpT2BtvWGYhMjSbC2c` | Token-2022 | 202-byte initialized mint with `MintCloseAuthority` | Badge-required base-mint profile |
| `DWLtSWtFCF81ABs5cEAuUJKg5Cp5xrUoYBdJEwbHKxqf` | Meteora DAMM v2 | 168-byte canonical TokenBadge | Valid badge-required base proof |

Their committed JSON SHA-256 values at the v3.0 start are respectively
`83b67810450fb6a947b8b220ac5f21dec1fcb89034cc7041abb6d67e9b6215cd`
and `bdffb3b6b8e28946475161f15cec3aeb99ac9e926360f0b58560d404683b637a`.

The final fixture set must also exercise:

- legacy base;
- permissionless Token-2022 base;
- transfer-fee base;
- badge-required Token-2022 base;
- donor base account;
- runtime-created donor WSOL account.

## Phase 2 exit evidence

Phase 2 is complete only when:

- the source fixture and IDL are freshly rebuilt and byte-compared;
- a fresh finalized deployed-program/ProgramData capture and ELF are committed;
- a finalized WSOL mint/sentinel response and pinned decode are committed;
- exact WSOL native-account semantics are exercised locally;
- former-quote-only active fixtures and checks are removed;
- the retained base-mint fixtures regenerate and validate deterministically;
- every command, status, path, slot, address, size, and hash is recorded in
  `STATUS.md`.
