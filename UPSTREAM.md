# Meteora Production Closure v2.0 Upstream Evidence

This file is authoritative only for facts tied to an exact reviewed source
revision, finalized RPC response, reproducible build, committed fixture, or
recorded hash. Fields marked **Pending Phase 2 capture** must not be used as
production assumptions. The selected program release and matching SDK artifact
release both identify themselves as `0.2.2`.

Every final claim in this file must name its evidence class:

- exact source path and commit;
- exact command and exit status;
- raw finalized RPC response and context slot;
- independently decoded account data;
- committed file path, size, and SHA-256; or
- deterministic runtime proof.

Historical v1 observations are orientation only until re-captured for v2.0.

## Official PUMP production snapshot

Frozen mint:

```text
pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn
```

Phase 2 must fill every field below from one finalized mainnet capture. The
mint and canonical TokenBadge should be fetched through one
`getMultipleAccounts` request where possible so they share a context slot.

| Field | Frozen v2.0 evidence |
| --- | --- |
| Finalized RPC endpoint class | **Pending Phase 2 capture** |
| Finalized context slot | **Pending Phase 2 capture** |
| Raw response path and SHA-256 | **Pending Phase 2 capture** |
| Account owner/token program | **Pending Phase 2 capture** |
| Executable flag | **Pending Phase 2 capture** |
| Account data length | **Pending Phase 2 capture** |
| Raw account-data SHA-256 | **Pending Phase 2 capture** |
| Decimals and supply | **Pending Phase 2 capture** |
| Mint authority | **Pending Phase 2 capture** |
| Freeze authority | **Pending Phase 2 capture** |
| Complete Token-2022 extension list | **Pending Phase 2 capture** |
| Decoded state of every extension | **Pending Phase 2 capture** |
| TransferHook authority/program state | **Pending Phase 2 capture** |
| MetadataPointer state | **Pending Phase 2 capture** |
| TokenMetadata state | **Pending Phase 2 capture** |
| Canonical Meteora TokenBadge PDA | **Pending Phase 2 derivation** |
| Badge existence at capture slot | **Pending Phase 2 capture** |
| Badge owner/discriminator/mint/length/hash | **Pending when present** |
| Exact Meteora compatibility conclusion | **Pending Phase 2 source-plus-account proof** |

The final conclusion must state exactly one of:

1. the captured PUMP profile is permissionlessly supported by the pinned
   Meteora rules; or
2. the captured profile requires and has a valid canonical TokenBadge.

If a TransferHook exists, both authority and program ID must be decoded. Only
`None`/`None` is treated as fully disabled and permissionless. An active hook
with a badge is not assumed operational because the reviewed liquidity
instructions do not forward arbitrary hook extra accounts.

## Official PUMP deterministic fixtures

Phase 2 must commit and prove:

- the exact captured mint account at the official address, preserving owner and
  complete raw data bytes;
- a canonical synthetic protocol-authority PUMP ATA with sufficient bounded
  test balance;
- a deterministic unrelated PUMP donor ATA for vault-surplus testing;
- every token-account extension required by the captured mint;
- the exact captured badge when it exists or is required; and
- the canonical uninitialized badge PDA sentinel when no badge exists and none
  is required.

Synthetic account generation must be byte-reproducible. Captured production
mint or badge bytes are immutable snapshot inputs and must never be
reconstructed approximately.

## Repository and revision

| Field | Pinned value |
| --- | --- |
| Meteora DAMM v2 repository | `https://github.com/MeteoraAg/damm-v2` (the former `MeteoraAg/cp-amm` URL redirects here) |
| Exact program-source commit | `bdd8a1e355f484b3cff131578a662c560b97b72f` (`release-0.2.2`, 2026-06-26) |
| Exact program-source tree | `7102a49d2324e84ac7c339b7f55e7d156b2dea72` |
| CPI source | `programs/cp-amm`, exact program-source commit above; direct `cpi` feature and repository SBF integration builds verified |
| Matching SDK repository | `https://github.com/MeteoraAg/damm-v2-sdk` (also reachable through the former `cp-amm-sdk` name) |
| Exact SDK artifact commit | `85b0e88dca74b5b8ee4d078624baaa29418253ed` (`initial commit for release 0.2.2`) |
| IDL source | `src/idl/cp_amm.json` at exact SDK artifact commit |
| DAMM v2 program ID | `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG` |
| Historical mainnet ProgramData address | `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH`; must be rederived and recaptured in Phase 2 |
| Historical mainnet upgrade authority | `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd`; must be recaptured at finalized commitment |
| Finalized v2.0 deployment capture slot | **Pending Phase 2 capture** |
| Finalized v2.0 raw response path/hash | **Pending Phase 2 capture** |

## Reproducible source-built fixture provenance

| Field | Pinned value |
| --- | --- |
| Selected program binary source | Production-feature build of exact program-source commit (`anchor build --ignore-keys`, no `local`) |
| Selected program binary SHA-256 | `b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63` |
| Selected program binary size | `1,523,720` bytes |
| IDL SHA-256 | `77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7` |
| Required program-owned accounts | No shared Config account; unsupported-mint coverage uses the canonical deterministic TokenBadge below |
| Required configs/token badges | Canonical badge `DWLtSWtFCF81ABs5cEAuUJKg5Cp5xrUoYBdJEwbHKxqf` for mint `Gx94yFBPZ4bQu5EtAqG6zPNuxEFpT2BtvWGYhMjSbC2c` |

The matching SDK IDL remains byte-identical on the SDK's inspected current
`main`, but the exact artifact commit above is the only IDL pin used here.

The selected production binary and generated IDL were reproduced from the exact
source using Rust 1.93.0, Anchor 1.0.2, and Agave 3.1.10. It loads and dumps back
byte-identically under the selected validator.

The SDK artifact commit also contains a deterministic `local`-feature bankrun
binary at `tests/fixtures/cp_amm.so`, size `1,522,368` bytes, SHA-256
`271b1fd4e490ad73fdb4382543ce6f45fb6583fbd523d88a11ce0cce944c160b`.
That build changes the admin identity and activation timing constants, so it is
recorded but not selected.

The historical mainnet program dump at slot `428936648`
(2026-06-26T03:02:13Z) is
`2,174,352` bytes with SHA-256
`16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb`.
The deployment is 57 seconds before the source release commit timestamp, but it
is not source-verified and does not byte-match the selected reproducible build.
It is recorded as historical orientation only. It is not the required fresh
v2.0 live fixture and is not final evidence.

## Fresh live-deployed Meteora fixture

Phase 2 must obtain a new finalized deployment capture and fill this table:

| Field | Frozen v2.0 evidence |
| --- | --- |
| Canonical program account | `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG` |
| Finalized RPC endpoint class | **Pending Phase 2 capture** |
| Finalized context slot | **Pending Phase 2 capture** |
| Raw program/ProgramData response path/hash | **Pending Phase 2 capture** |
| Program owner and executable state | **Pending Phase 2 capture** |
| Canonical ProgramData address | **Pending Phase 2 derivation and capture** |
| ProgramData owner/state | **Pending Phase 2 capture** |
| Current upgrade authority | **Pending Phase 2 capture** |
| Dumped live ELF path | **Pending Phase 2 capture** |
| Live ELF size and SHA-256 | **Pending Phase 2 capture** |
| Source/live hash comparison | **Pending Phase 2 comparison** |
| Interface/IDL compatibility conclusion | **Pending source, IDL, binary, and runtime evidence** |

The live ELF must be preserved under a name that cannot be confused with the
source fixture. The same exactly seven broad test functions and assertions must
pass against both.

A source/live binary difference is acceptable only if both identities and
metadata are recorded, the wrapper-used instruction/account interface is
verified, and the complete suite passes against both.

The deployed program remains upgradeable unless the finalized ProgramData
capture proves otherwise. Its current upgrade authority can replace live code
after this review; that is an explicit production trust boundary even when the
pinned snapshot passes.

## Reviewed source files and symbols

The release's root toolchain/manifests pin Rust `1.93.0`, edition `2021`, Anchor
`1.0.2`, and Agave `3.1.10`, exactly matching `SPEC.md`.

All paths below refer to program-source commit
`bdd8a1e355f484b3cff131578a662c560b97b72f`.

| Source path | Reviewed symbols and authoritative behavior |
| --- | --- |
| `programs/cp-amm/src/lib.rs` | `declare_id!`; public `initialize_customizable_pool`, `add_liquidity`, `permanent_lock_position`, and `remove_liquidity` entrypoints |
| `programs/cp-amm/src/constants.rs` | `MIN_SQRT_PRICE`, `MAX_SQRT_PRICE`, fee denominator/BPS constants, and all Meteora seed prefixes |
| `programs/cp-amm/src/const_pda.rs` | constant pool authority and event-authority derivations |
| `programs/cp-amm/src/instructions/initialize_pool/ix_initialize_pool.rs` | bytewise `max_key` / `min_key` used for the unordered mint pair |
| `programs/cp-amm/src/instructions/initialize_pool/ix_initialize_customizable_pool.rs` | exact initializer args/accounts; pool/position/vault init constraints; badge remaining-account indices; transfer-fee-inclusive initial debits; creator/position creation; activation and alpha-vault behavior |
| `programs/cp-amm/src/params/fee_parameters.rs` | `PoolFeeParameters`, `BaseFeeParameters`, `dynamic_fee: Option`, and Compounding BPS validation |
| `programs/cp-amm/src/base_fee/fee_time_scheduler.rs` | 27-byte `BorshFeeTimeScheduler` layout and static-fee validation |
| `programs/cp-amm/src/base_fee/base_fee_serde.rs` | Borsh-to-zero-copy base-fee translation and mode byte offsets |
| `programs/cp-amm/src/params/activation.rs` | `None` activation handling and alpha-vault activation validation |
| `programs/cp-amm/src/utils/activation_handler.rs` | `ActivationType::{Slot=0, Timestamp=1}` and current timestamp selection |
| `programs/cp-amm/src/liquidity_handler/compounding_liquidity.rs` | constant-product initial amounts, `DEAD_LIQUIDITY`, and returned initial position liquidity |
| `programs/cp-amm/src/instructions/ix_add_liquidity.rs` | native maximum-token thresholds, transfer-fee-inclusive debits, position authority, and exact `liquidity_delta` addition |
| `programs/cp-amm/src/instructions/ix_permanent_lock_position.rs` | NFT-owner/delegate authority, unlocked-to-permanent transition, and pool/position locked-liquidity increments |
| `programs/cp-amm/src/instructions/ix_remove_liquidity.rs` | removal is limited to `position.unlocked_liquidity`, providing the negative path for permanently locked liquidity |
| `programs/cp-amm/src/state/pool.rs` | `CollectFeeMode`, pool layout, stored creator/configuration/vaults/liquidity, and permanent-lock totals |
| `programs/cp-amm/src/state/position.rs` | canonical position fields and exact unlocked, vested, permanently locked, authority, add, and lock behavior |
| `programs/cp-amm/src/state/fee.rs` | stored fee layout, Compounding fee split, and dynamic-fee initialized flag |
| `programs/cp-amm/src/utils/token.rs` | legacy/Token-2022 program flags, exact permissionless extensions, fully disabled hook rule, badge deserialization, transfer-fee calculations, and ATA validation |
| `programs/cp-amm/src/state/token_badge.rs` | 160-byte zero-copy badge payload containing its mint |
| `programs/cp-amm/src/instructions/operator/ix_create_token_badge.rs` | badge PDA seeds, allocation, and ownership/discriminator source |
| SDK `src/idl/cp_amm.json` at artifact commit | exact instruction/account/type discriminators and generated-client layout |
| SDK `src/helpers/common.ts` at artifact commit | fixed-fee SDK encoding: equal start/end BPS uses linear mode with all scheduler fields zero |

### Frozen initializer values tied to source

`CollectFeeMode` is `#[repr(u8)]` in this order:

```text
BothToken  = 0
OnlyB      = 1
Compounding = 2
```

`ActivationType` is `#[repr(u8)]` in this order:

```text
Slot      = 0
Timestamp = 1
```

The fixed 25-bps base fee uses the 27-byte Borsh layout:

```text
u64 cliff_fee_numerator = 2_500_000
u16 number_of_period    = 0
u64 period_frequency    = 0
u64 reduction_factor    = 0
u8  base_fee_mode       = 0 // FeeTimeSchedulerLinear
```

`2_500_000 = 25 * 1_000_000_000 / 10_000`. With all scheduler values zero,
the fee remains static. `dynamic_fee = None` produces a default
`DynamicFeeStruct` with `initialized == 0`. Compounding requires
`0 < compounding_fee_bps <= 10_000`; the frozen value is `10_000`.

For no alpha vault, `has_alpha_vault = false` makes stored
`whitelisted_vault = Pubkey::default()`. With timestamp activation and
`activation_point = None`, the initializer stores the current transaction Clock
Unix timestamp. For Compounding pools, supplied min/max range is ignored and
the initialized stored range returned by the liquidity handler is `0` to
`u128::MAX`; this wrapper supplies those exact canonical values.

### Dead liquidity and initial position

The exact source constant is:

```rust
pub const DEAD_LIQUIDITY: u128 = 100 << 64;
```

Compounding initialization requires `liquidity > DEAD_LIQUIDITY`. The pool keeps
the dead amount, while the newly initialized position receives:

```text
initial_position_unlocked_liquidity = liquidity - DEAD_LIQUIDITY
```

The initializer itself creates the position and its NFT. The wrapper must reload
that actual position after the initializer CPI and pass its observed unlocked
amount to `permanent_lock_position`; afterward both observed unlocked liquidity
and the exact permanent-lock delta are verified.

### Mint-validation semantics

`is_supported_mint` returns true for every legacy SPL Token mint. Token-2022's
native mint is rejected. For other Token-2022 mints, permissionless acceptance
allows only:

```text
TransferFeeConfig
MetadataPointer
TokenMetadata
TransferHook where both program_id and authority are None
```

Any other extension or any non-fully-disabled hook returns false and requires a
badge. A badge is an Anchor zero-copy account owned by the DAMM v2 program with
the `TokenBadge` discriminator and `token_mint == mint`. The canonical badge PDA
uses `[b"token_badge", mint]`.

The initializer reads badge candidates from fixed remaining-account indices:
base/token-A at index 0 and quote/token-B at index 1. The exact SDK helper
`getTokenBadgeAccounts` always appends both canonical badge PDA addresses in A/B
order, even when a supported mint does not need its badge data. The wrapper
mirrors that behavior: both supplied addresses must be canonical; a supported
mint's canonical address may be uninitialized, while an unsupported mint's
address must contain a fully validated badge.

A badge can authorize an extension profile that includes an active TransferHook,
but the reviewed initializer/add instructions do not forward hook extra accounts
to their `transfer_checked` calls. Such a transfer may still fail in the token
program. Badge validity is not a promise that arbitrary hook execution is
operational.

Initial and later additions calculate transfer-fee-inclusive source debits.
Later `add_liquidity` enforces its `token_a_amount_threshold` and
`token_b_amount_threshold` against those inclusive values before transfers.

## Canonical derivations

All Meteora addresses use program ID
`cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG`:

```text
pool authority:
  [b"pool_authority"]
  = HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC

customizable pool:
  [b"cpool", max(token_a_mint, token_b_mint), min(token_a_mint, token_b_mint)]
  where max/min use Pubkey's bytewise ordering

position:
  [b"position", position_nft_mint]

position NFT token account:
  [b"position_nft_account", position_nft_mint]

token A vault:
  [b"token_vault", token_a_mint, pool]

token B vault:
  [b"token_vault", token_b_mint, pool]

token badge:
  [b"token_badge", mint]

event authority:
  [b"__event_authority"]
  = 3rmHSu74h1ZcmAisVcWerTCiRDQbUrBKmcwptYGjHfet
```

The wrapper's position NFT mint is its own PDA:

```text
[b"meteora_position_nft", launch]
```

That final derivation uses the wrapper program ID, not the Meteora program ID.

## Instruction account layouts and enum discriminants

The matching IDL and generated CPI surface agree on these discriminators:

```text
initialize_customizable_pool = [20, 161, 241, 24, 189, 221, 180, 2]
add_liquidity                = [181, 157, 89, 67, 143, 182, 52, 72]
permanent_lock_position      = [165, 176, 125, 6, 231, 171, 186, 213]
remove_liquidity             = [80, 85, 209, 72, 24, 206, 177, 108]
```

Account order (`w` writable, `s` signer):

```text
initialize_customizable_pool:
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

add_liquidity:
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

permanent_lock_position:
  pool [w]
  position [w]
  position_nft_account
  signer [s]
  event_authority
  program

remove_liquidity:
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

The reviewed instructions have no declared optional accounts. Anchor's
`event_cpi` macro adds `event_authority` and `program`; both must be supplied to
every wrapper CPI listed above.

The public CPI surface was compile-proved under the frozen toolchain for
`initialize_customizable_pool`, `add_liquidity`, `permanent_lock_position`, and
`create_position`. In Anchor 1.0.2, `CpiContext::new` and
`CpiContext::new_with_signer` take the CPI program ID (`cp_amm::ID`) rather than
the executable program `AccountInfo`; the generated CPI accounts still contain
the required trailing `program: AccountInfo` field.

## Dead liquidity and permanent locking

`Position` stores distinct `unlocked_liquidity`, `vested_liquidity`, and
`permanent_locked_liquidity`. `permanent_lock_position` proves the NFT account
contains one NFT for the position mint, proves the signer is its owner or an
authorized zero-delegated-amount delegate with Lock permission, subtracts the
requested value only from unlocked liquidity, adds the same value to position
permanent locked liquidity, and adds it to pool permanent locked liquidity.

`remove_liquidity` accepts only a positive value no greater than
`position.unlocked_liquidity`. It cannot remove permanently locked liquidity.

## Mint and badge behavior

Confirmed above from exact `utils/token.rs`, `state/token_badge.rs`, and
`ix_create_token_badge.rs`. The wrapper reproduces the same exact parsing rules,
revalidates the mint owner and profile before both flows, validates the badge
PDA/owner/discriminator/mint, and stores which path was accepted.

## Local-validator fixture accounts

The production-feature program fixture is loaded by `[[test.genesis]]`. Two
deterministic data accounts are loaded by `[[test.validator.account]]` to prove
the unsupported Token-2022 badge path:

| Address | Owner | Data | File and SHA-256 | Purpose |
| --- | --- | --- | --- | --- |
| `Gx94yFBPZ4bQu5EtAqG6zPNuxEFpT2BtvWGYhMjSbC2c` | Token-2022 `TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb` | 202-byte initialized mint with `MintCloseAuthority`; authority `DDcVPDdHQVGWdsDoTZWmTtgeT2sBKtDCfZyGHwvFBG2S` | `tests/fixtures/unsupported_token_2022_mint.json`; `83b67810450fb6a947b8b220ac5f21dec1fcb89034cc7041abb6d67e9b6215cd` | Unsupported extension profile requiring a Meteora badge |
| `DWLtSWtFCF81ABs5cEAuUJKg5Cp5xrUoYBdJEwbHKxqf` | DAMM v2 `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG` | 168-byte zero-copy `TokenBadge`, discriminator plus the mint above | `tests/fixtures/unsupported_token_2022_badge.json`; `bdffb3b6b8e28946475161f15cec3aeb99ac9e926360f0b58560d404683b637a` | Canonical badge proof for negative substitution tests |

The generator at `tests/src/bin/generate_fixtures.rs` recreated both JSON files
byte-for-byte. Agave 3.1.10 loaded both into a fresh ledger, SPL Token decoded
the expected extension, and the badge PDA bump is `255`.

## Compatibility observations

- The target repository is greenfield.
- Initial host inventory found Rust/Cargo 1.87.0, no Anchor executable, and
  Solana/Agave 2.2.11 active; none may substitute for the frozen versions.
- Rust/Cargo 1.93.0 is installed and directly selectable.
- In a clean temporary checkout of the exact program-source commit,
  `cargo +1.93.0 check --locked -p cp-amm --no-default-features --features cpi`
  exited zero in 49.74 seconds (warnings only). This proves the official CPI
  crate itself compiles, but not yet that this wrapper or runtime fixture works.
- The direct dependency graph pulls a legacy Anchor 0.31.1 transitively through
  pinned `protocol-zap` revision
  `064c58b317b9a85f212c0de72caea286fc72fdb4` alongside the release's Anchor
  1.0.2. Locked host, Clippy, SBF, and validator runs verify that the duplicate
  Anchor line does not create a wrapper type/API conflict.
- A fresh July-2026 Cargo solve with only top-level
  `anchor-lang = "=1.0.2"` / `anchor-spl = "=1.0.2"` can select Anchor
  procedural crates 1.1.2 and fail with a missing `CpiReturnData` type. The
  committed target `Cargo.lock` must retain
  `anchor-attribute-{access-control,account,constant,error,event,program}`,
  `anchor-derive-{accounts,serde,space}`, and `anchor-syn` at 1.0.2, plus
  `anchor-lang-idl` at 0.1.2.
- The official SDK uses a 400,000-compute-unit limit for initialization. The
  wrapper test transactions use an explicit 1,400,000-unit limit for the
  combined initialization-plus-permanent-lock transaction; the behavioral suite
  completes without compute exhaustion.
- Customizable-pool initialization does not require a pre-existing Meteora-owned
  Config. Deterministic production-layout genesis data supplies the unsupported
  Token-2022 mint and its canonical badge without selecting Meteora's `local`
  feature.
- Compatibility claims require exact commands in `STATUS.md`.
