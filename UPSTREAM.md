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

The mint and canonical TokenBadge were fetched through one finalized
`getMultipleAccounts` request, so both results share one context slot. The raw
response, exact request, complete pinned-library decode, and validator-form
mint fixture are committed under `tests/fixtures/`.

| Field | Frozen v2.0 evidence |
| --- | --- |
| Finalized RPC endpoint class | Unauthenticated public Solana mainnet-beta JSON-RPC, `https://api.mainnet-beta.solana.com` |
| Finalized context slot | `435141711`; RPC API version `4.1.0` |
| Exact request | `tests/fixtures/snapshots/pump-mainnet-finalized-435141711.request.json`; SHA-256 `416e7f947d41567f4fffc968e3af04aae89eafeda80966a528b4459695b540b0` |
| Raw response path and SHA-256 | `tests/fixtures/snapshots/pump-mainnet-finalized-435141711.response.json`; SHA-256 `0fa0f5eb8b7727e931de1c5e99b3d772278e79a79eb3b10206f1b618be341628` |
| Account owner/token program | Token-2022, `TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb` |
| Executable flag | `false` |
| Lamports / rent epoch | `8,276,749,021` / `18446744073709551615` |
| Account data length | `474` bytes |
| Raw account-data SHA-256 | `6fc17c1fae0fe33bcb2cf0c9e56efea6b080c625108a18bdd130fd9eb62c800b` |
| Decimals and supply | `6`; raw supply `846703219792224778`, exact UI supply `846703219792.224778` |
| Mint authority | `None` |
| Freeze authority | `None` |
| Complete Token-2022 extension list | `TransferHook` (type `14`), `MetadataPointer` (type `18`), `TokenMetadata` (type `19`); frozen flags `802816` |
| TransferHook state | Authority `DMdBa812dBW1CHVhmTyUyVcrBnSbZbfoFC7U14k4riH1`; program ID `None`; therefore **not fully disabled** under pinned Meteora rules |
| MetadataPointer state | Authority `None`; metadata address is the PUMP mint itself |
| TokenMetadata state | Update authority `None`; mint is PUMP; name `Pump`; symbol `PUMP`; URI `https://ipfs.io/ipfs/bafkreibcglldkfdekdkxgumlveoe6qv3pbiceypkwtli33clbzul7leo4m`; no additional fields |
| Complete pinned-library decode | `tests/fixtures/snapshots/pump-mainnet-finalized-435141711.decoded.json`; SHA-256 `d61703021b4f1fe2bc35c87960bcd0774064e6fba6a60b5dec235a49e4e52119` |
| Canonical Meteora TokenBadge PDA | `J6ZTErt5Lg9wT5P9o7GDnSN9eQnbQ52gAbGqTJmMMey`, bump `255` |
| Badge existence at capture slot | Absent: the second result in the shared finalized response is JSON `null` |
| Badge owner/discriminator/mint/length/hash | Not applicable because the canonical account does not exist; committed absence record `tests/fixtures/snapshots/pump-badge-absence-435141711.json`, SHA-256 `64ab9f5d63aacd010338a52ec2ca0a936e7c5b2276acffc3942ec16ed8234911` |
| Exact Meteora compatibility conclusion | **Unsupported at the capture slot.** The non-null TransferHook authority makes PUMP badge-required, while its canonical badge is absent. Repository wrapper validation returns `MissingTokenBadge` (`6020`), and the local fixture compatibility check returns `AccountOwnedByWrongProgram` (`3007`) before pool initialization. |

The intended successful conclusion would have had to state exactly one of:

1. the captured PUMP profile is permissionlessly supported by the pinned
   Meteora rules; or
2. the captured profile requires and has a valid canonical TokenBadge.

The finalized capture disproves both successful branches: PUMP is not
permissionlessly supported, and its required badge is absent. This is not
treated as an implementation detail or approximated away.

If a TransferHook exists, both authority and program ID must be decoded. Only
`None`/`None` is treated as fully disabled and permissionless. An active hook
with a badge is not assumed operational because the reviewed liquidity
instructions do not forward arbitrary hook extra accounts.

## Official PUMP deterministic fixtures

The exact captured mint is committed as
`tests/fixtures/pump_mint.json` (SHA-256
`64999a8fb24caf926892e4458f610273fcbc8666bdce856130662c66aed36d5d`);
its embedded 474 data bytes have the same
`6fc17c1f…c800b` hash as the finalized response.

The deterministic generator now derives and emits the canonical
protocol-authority PUMP ATA and an unrelated donor ATA directly from the
captured mint profile:

| Fixture | Frozen evidence |
| --- | --- |
| Config / protocol authority | Config `522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a`, bump `248`; protocol authority `6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN`, bump `255` |
| Canonical protocol-authority PUMP ATA | `2HB7kwBQR1jMUfSwtMBvZxHq4uhYPnKBvLvnfxvgTtcX`; token authority is the protocol authority; account owner program is Token-2022; raw amount `1000000000000` |
| Source fixture file | `tests/fixtures/pump_protocol_authority_ata.json`; SHA-256 `26b5682858bf7478e3893a6d9396ddc5096d29ca142533919c949da0cd35b374`; raw account-data SHA-256 `f03cbcf987d74c47aaf681a881e54da34c8c986776149691396b75844690f672` |
| Donor token authority / canonical PUMP ATA | Token authority `DDcVPDdHQVGWdsDoTZWmTtgeT2sBKtDCfZyGHwvFBG2S`; account owner program is Token-2022; ATA `AncirqJM62z6Zc4VDz227b4zu7PsAKwDPyQ8hHn1pGaV`; raw amount `10000000000` |
| Donor fixture file | `tests/fixtures/pump_donor_ata.json`; SHA-256 `7eedcbda3cd17f4771be510f8b07f58d6bda0948861d8678647a38395438cfc2`; raw account-data SHA-256 `2bb9f8eda944892603640bd356eb87380a85c84bcd29d683ca55574658163e4a` |
| Token-account owner and layout | Token-2022; 175 data bytes; initialized base account; `ImmutableOwner` and `TransferHookAccount` extensions; the hook-account transferring flag is false |
| Generator | `tests/src/bin/generate_fixtures.rs`; SHA-256 `3a6e4e687cb1bdb3d51f19ffe6921494364773f5f0ddb103cc3240e6c652198b` |

The generator decodes the committed 474-byte mint, requires the exact
`TransferHook`, `MetadataPointer`, `TokenMetadata` extension order, derives the
required `TransferHookAccount` extension through pinned Token-2022 10.0.0, and
adds `ImmutableOwner` to match associated-token-account initialization. Its two
focused tests prove the decoded account layout, amounts, addresses, Config and
protocol-authority bumps, and frozen seed model. The Phase 2 verifier regenerates
all four synthetic fixtures into a fresh ignored directory and compares them
byte-for-byte.

These funded fixtures are independently valid and support later bounded tests,
but they do not change the current compatibility result. A successful pool path
still requires either an exact valid canonical PUMP badge or a finalized PUMP
profile that no longer requires that badge. Captured production mint or badge
bytes remain immutable snapshot inputs and are never reconstructed
approximately.

The wrapper validation result is deterministically reproduced by
`support::fixtures::tests::finalized_pump_snapshot_requires_the_absent_canonical_badge`.
That test passes the exact committed 474 bytes through the repository's
existing `inspect_mint` and `validate_mint_and_badge` functions. It proves
flags `802816`, `has_non_disabled_transfer_hook == true`,
`requires_badge == true`, canonical PDA/bump equality, and exact
`MissingTokenBadge` error `6020` for the absent canonical account.
`scripts/verify_phase2_evidence.sh` hashes and cross-checks all snapshot inputs,
re-extracts both binary/account payloads, and runs that test.

The tracked source is
`tests/src/bin/verify_local_fixture_compatibility.rs`, SHA-256
`7f0fe066dc6c903940f1e81b48f779f5e29e470c0efe3a40d7370aeb7e8f37f3`.
The check uses the captured program fixture and exact PUMP mint fixture on a
fresh Agave 3.1.10 ledger. Its simulation and recorded transaction status both
return `InstructionError(1, Custom(3007))`; the program log reports
`AccountOwnedByWrongProgram`, the pool account remains absent, and the check
exits `0`. The 4,082-byte output is preserved at
`tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log`,
SHA-256
`bc8796a65574fbe7e17c0feb20a3c10a8962b1517acaeeb74607e1a86d4fee2b`.

This satisfies the exact evidence standard in `SPEC.md`: finalized RPC
evidence, exact source/IDL/binary evidence, deterministic reproduction, and a
narrow unsupported condition. A wrapper-only change cannot create a valid
`cp_amm`-owned badge. The two compatible external state changes are:

1. PUMP's current TransferHook authority clears itself so both hook fields are
   `None`; or
2. a Meteora operator authorized for `CreateTokenBadge` creates the canonical
   badge for PUMP.

Any other route changes the frozen product/dependency scope and requires
explicit authorization.

## Repository and revision

| Field | Pinned value |
| --- | --- |
| Meteora DAMM v2 repository | `https://github.com/MeteoraAg/damm-v2` (the former `MeteoraAg/cp-amm` URL redirects here) |
| Exact program-source commit | `bdd8a1e355f484b3cff131578a662c560b97b72f` (commit subject `Release 0.2.2 (#210)`, 2026-06-26; no matching Git tag or GitHub Release exists) |
| Exact program-source tree | `7102a49d2324e84ac7c339b7f55e7d156b2dea72` |
| CPI source | `programs/cp-amm`, exact program-source commit above; direct `cpi` feature and repository SBF integration builds verified |
| Matching SDK repository | `https://github.com/MeteoraAg/damm-v2-sdk` (also reachable through the former `cp-amm-sdk` name) |
| Exact SDK artifact commit | `85b0e88dca74b5b8ee4d078624baaa29418253ed` (`initial commit for release 0.2.2`), tree `9c0b9c0761fd92a54c9a57e33ce33ac76f9cd006` |
| IDL source | `src/idl/cp_amm.json` at exact SDK artifact commit |
| DAMM v2 program ID | `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG` |
| Historical mainnet ProgramData address | `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH`; rederived with bump `253` and recaptured at finalized slot `435141378` |
| Historical mainnet upgrade authority | `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd`; recaptured at finalized slot `435141378` and unchanged |
| Finalized v2.0 deployment capture slot | `435141378`; RPC API version `4.1.0` |
| Finalized v2.0 raw response path/hash | `tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.response.json`; SHA-256 `09241d6a53f5997d0c9d0e059bba836689c148f875ee3df966c1519fd2b8a3bb` |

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

The selected production binary and generated IDL were freshly reproduced from
the exact source using Rust 1.93.0, Anchor 1.0.2, and Agave 3.1.10. The
84-second clean detached build exited zero; direct comparisons against
`tests/fixtures/cp_amm.so` and `idls/cp_amm.json` both exited zero. The exact
upstream `Cargo.lock` remained unchanged at SHA-256
`e330ff3ed081aa894cc2b16030d39f6e8bda969ba7459c63aa3b06226be92673`.
A separate locked CPI-only check also exited zero.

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

The following accounts were obtained through one new finalized
`getMultipleAccounts` response:

| Field | Frozen v2.0 evidence |
| --- | --- |
| Canonical program account | `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG` |
| Finalized RPC endpoint class | Unauthenticated public Solana mainnet-beta JSON-RPC, `https://api.mainnet-beta.solana.com` |
| Finalized context slot | `435141378`; RPC API version `4.1.0` |
| Exact request | `tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.request.json`; SHA-256 `91636b6af3221c6da5ab61aa0da2b13ff1974bd7004a60654893a6c9b271419b` |
| Raw program/ProgramData response path/hash | `tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.response.json`; SHA-256 `09241d6a53f5997d0c9d0e059bba836689c148f875ee3df966c1519fd2b8a3bb` |
| Program owner and executable state | Upgradeable loader `BPFLoaderUpgradeab1e11111111111111111111111`; executable `true`; state tag `2`; data length `36`; embedded ProgramData link matches the canonical PDA |
| Canonical ProgramData address | `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH`, independently derived with bump `253` |
| ProgramData owner/state | Upgradeable loader; executable `false`; state tag `3`; data length `2,174,397`; last deployment slot `428936648` |
| Current upgrade authority | `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd` |
| Dumped live ELF path | `tests/fixtures/cp_amm_live_deploy-428936648_capture-435141378.so` |
| Live ELF size and SHA-256 | `2,174,352` bytes; `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb` |
| Independent dump cross-check | Agave 3.1.10 `solana program dump --commitment finalized` was byte-identical (`cmp` exit `0`); `program show` output is committed at `tests/fixtures/snapshots/meteora-mainnet-finalized-435141378.program-show.json`, SHA-256 `f934c3ce87f509a4dbb014daa5381160aac1e202f87efb0d063729ee17d4befd` |
| Source/live hash comparison | Different: source fixture `b25ffdc…2d63`, live fixture `16eeb0…bfb`; first difference at one-based byte `41`; live is `650,632` bytes larger |
| Interface/IDL compatibility conclusion | Account metadata, source pin, IDL pin, and both binaries are exact. The local fixture compatibility check returns custom error `3007` for the absent PUMP badge account before pool initialization. The required seven-test fixture suite remains pending Phase 6. |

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
