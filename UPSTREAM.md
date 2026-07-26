# Meteora Production Closure v3.0 Upstream Evidence

This file records only facts tied to an exact reviewed source revision,
deterministic derivation, finalized account response, reproducible build,
committed fixture, or recorded hash.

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
| Lockfile | Committed `Cargo.lock`; Phase 2 SHA-256 `490f0e4fc4dd9ab0b48d7a60d689b12fde32b822ad1b535eb668c6d4cfcde197` (`7c3972ff1f8dd1dd4620ef7979261bfd8603be637cae822aafcfe717f77e3c0d` at the v3.0 starting commit) |

The direct Meteora dependency remains:

```text
repository: https://github.com/MeteoraAg/damm-v2.git
commit:     bdd8a1e355f484b3cff131578a662c560b97b72f
release:    0.2.2
program:    cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG
```

The matching IDL artifact commit remains
`85b0e88dca74b5b8ee4d078624baaa29418253ed`.

Phase 2 adds only direct test-decoder declarations for versions already
resolved in the workspace graph: `base64 =0.22.1`, `serde_json =1.0.151`, and
`sha2 =0.10.9`. Phase 8 additionally enables the existing `no-entrypoint`
feature on the exact direct test dependencies `spl-associated-token-account
8.0.0`, `spl-token 9.0.0`, and `spl-token-2022 10.0.0` so native host tests
link consistently on Linux. Default features remain enabled, including
Token-2022 `zk-ops`; versions and `Cargo.lock` are unchanged. The
test-manifest SHA-256 is
`aa117c4818e5fcfcb36ab41fbb7040c01220c3ecfd53b6a7dbca729f5345b178`;
no unrelated dependency was upgraded.

### Phase 8 hosted-runner tool artifacts

The single Linux CI job uses these exact official release artifacts:

| Tool | Official asset | Size | SHA-256 |
| --- | --- | ---: | --- |
| Anchor CLI 1.0.2 | `solana-foundation/anchor` tag `v1.0.2`, `anchor-1.0.2-x86_64-unknown-linux-gnu` | `14,956,192` | `51c158a7b66db6d9802afe59cd73e6d78928791114b55567de5c0732e88770eb` |
| Agave 3.1.10 | `anza-xyz/agave` tag `v3.1.10`, `solana-release-x86_64-unknown-linux-gnu.tar.bz2` | `215,216,606` | `a7205ff29bcf0f7199740225ecae2b85a28ea9668892d5ec21bd9749882984a1` |
| SBF platform tools 1.52 | `anza-xyz/platform-tools` tag `v1.52`, `platform-tools-linux-x86_64.tar.bz2` | `519,270,959` | `8b3861e93daf085ec12b65c4fac374d9bec4587a3de16871da6b08ab0c1d907e` |

The workflow downloads each archive from the listed release, compares its
literal SHA-256 before installation, and then verifies the exact installed
version. Agave source tag `v3.1.10`,
`platform-tools-sdk/cargo-build-sbf/src/toolchain.rs`, selects platform-tools
`v1.52` and SBF Rust `1.89.0`. The workflow installs the verified archive at
`$HOME/.cache/solana/v1.52/platform-tools`, the exact cache path selected by
that source, and requires its `rustc` to report `rustc 1.89.0-dev`. No CI cache
is restored.

Anchor 1.0.2 resolves `anchor-lang-idl 0.1.2` from the committed lockfile with
registry checksum
`32e8599d21995f68e296265aa5ab0c3cef582fd58afec014d01bd0bce18a4418`.
Its reviewed `src/build.rs`, SHA-256
`670781cbc64b8eb4992602ff045cfacdd624861d1572359ff2e6e0d2d762c915`,
uses the toolchain named `+nightly` for the IDL subprocess when
`RUSTUP_TOOLCHAIN` is unset. The hosted job installs exact dated toolchain
`nightly-2025-07-13`, maps the `nightly` name to that installation on the clean
runner, and requires:

```text
rustc 1.90.0-nightly (bfc046a4b 2025-07-12)
cargo 1.90.0-nightly (eabb4cd92 2025-07-09)
```

The official dated channel manifest has SHA-256
`6291d51c9f5a1697e5817cbe076de1cb415e2959f4db0deda6d6f848d963f41d`
and records those Rust and Cargo source revisions. Rustup validates the dated
toolchain component downloads. Primary workspace compilation remains pinned
to Rust and Cargo 1.93.0; the dated nightly is used only by Anchor's IDL
subprocess.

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

Phase 2 reran `CARGO_NET_OFFLINE=true anchor build --ignore-keys` from a clean
checkout at the exact source commit and tree. Rust/Cargo 1.93.0, Anchor 1.0.2,
Agave 3.1.10, `cargo-build-sbf` 3.1.10, platform tools 1.52, and SBF rustc
1.89 were recorded. The source checkout remained clean; the rebuilt ELF was
byte-identical to `tests/fixtures/cp_amm.so`; and the generated IDL was
byte-identical to both `idls/cp_amm.json` and the fresh clean SDK checkout at
commit `85b0e88dca74b5b8ee4d078624baaa29418253ed`, tree
`9c0b9c0761fd92a54c9a57e33ce33ac76f9cd006`. The preserved verification log
is `.codex-logs/v3-phase2-source-fixture-reverify.log`, SHA-256
`e93d2d739487a6e0d74f68826679b8b71e2a9be50a987a647075299fb2292518`,
exit `0`.

## Deployed-program fixture

Fresh Phase 2 finalized evidence:

| Field | Evidence |
| --- | --- |
| Program account | `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG` |
| ProgramData | `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH` |
| ProgramData derivation bump | `253` |
| Finalized capture slot | `435283743` |
| API version | `4.1.0` |
| Deployment slot | `428936648` |
| Observed upgrade authority | `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd` |
| Upgradeable-loader metadata boundary | `45` bytes, parsed with the pinned Anchor/Solana loader state |
| Fixture | `tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so` |
| Size | `2,174,352` bytes |
| SHA-256 | `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb` |
| Request | `tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.request.json`, SHA-256 `91636b6af3221c6da5ab61aa0da2b13ff1974bd7004a60654893a6c9b271419b` |
| Raw response | `tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.response.json`, SHA-256 `79026e6f5ad501a507997e1ceb7418a03411ef44fad33c8a08e64c4c263c65db` |
| Decoded evidence | `tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.decoded.json`, SHA-256 `bcfb0f59778444303d0a1c6dedb812d91b769538fdd00b2125b085e66c20e111` |
| Program-account data SHA-256 | `d89bd2858dbb1cb6a191743f008b38d58d43247b77c2a3705694aef3c0aada66` |
| ProgramData-account data SHA-256 | `799087473df1cc71fb95ae0eee3086deaed94264f8732c9cf479fc5af65fc2b1` |
| Program-show cross-check SHA-256 | `f934c3ce87f509a4dbb014daa5381160aac1e202f87efb0d063729ee17d4befd` |
| Decoder | `tests/src/bin/decode_meteora_snapshot.rs`, SHA-256 `80f0a424974c3dadc970f01620d5f0780966365585fa2fd3510037207e78455e` |

The decoder parsed both upgradeable-loader states, derived and matched the
ProgramData address, extracted the ELF after the parsed 45-byte metadata
boundary, and reproduced the decoded JSON deterministically. An independent
Agave 3.1.10 program dump was byte-identical to the response extraction. The
deployed ELF differs from the source-built fixture first at one-based byte 41
and is 650,632 bytes larger. The preserved final capture check is
`.codex-logs/v3-phase2-meteora-capture/final-check.log`, SHA-256
`e7e67246a2142c84ee697f635d18fbff31ef15b5455233c48dc95047e3dda500`,
exit `0`.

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

Phase 2 captured the mint and badge sentinel in one finalized
`getMultipleAccounts` response:

| Field | Evidence |
| --- | --- |
| Finalized slot / API | `435282892` / `4.1.0` |
| Request | `tests/fixtures/snapshots/wsol-mainnet-finalized-435282892.request.json`, SHA-256 `f1723e0827a1ecdd457634100d8633586c0bf7f0c74a686ffe8c321ffd280936` |
| Response | `tests/fixtures/snapshots/wsol-mainnet-finalized-435282892.response.json`, SHA-256 `4b164f0112f2e6b1727fed8659d775046393038a60e687ae246b98eee5ec3a33` |
| Decoded evidence | `tests/fixtures/snapshots/wsol-mainnet-finalized-435282892.decoded.json`, SHA-256 `b3fc526340993ff3721536919f53f3d37db31da569af3817fe2db3accfafd631` |
| Decoder | `tests/src/bin/decode_wsol_snapshot.rs`, SHA-256 `03ff9af80bf6d5bb370ec9b039058e57012eaa05d63884d04b0d4fd2595c9438` |
| Mint account metadata | owner legacy Token Program; executable `false`; lamports `1,624,669,089,593`; rent epoch `u64::MAX`; space `82` |
| Raw mint-data SHA-256 | `b0f919425a529f4971ef8dabd535aec34947d5c8c4885df80dae91635b98c5f3` |

The pinned decoder independently confirmed the complete profile above and
reproduced the decoded file byte-for-byte.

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

The sentinel account is absent in the same finalized response as the canonical
WSOL mint at slot `435282892`. The pinned decoder derived the exact address and
bump and recorded `initializedBadgeDataRequired = false`.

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
rent-exempt reserve. Agave 3.1.10 returned an exact 165-byte account reserve of
`2,039,280` lamports in the Phase 2 runtime proof.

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

## WSOL runtime evidence

Pinned Agave 3.1.10 exposed the canonical native mint without a preload.
`.codex-logs/run-v3-phase2-wsol-runtime.sh` created the canonical
protocol-authority WSOL ATA, funded it with lamports, synchronized the raw
amount, added `777,777` unsynchronized lamports, and transferred another
`3,000,000` native units from a runtime-created donor account. The final
synchronized amount was `23,000,000`; the unsynchronized surplus remained
`777,777`. Focused support cases accepted exact backing and positive surplus
and independently rejected an encoded reserve mismatch, underbacking, and
non-native state. The runtime required the encoded reserve to equal Agave's
rent-exemption result. The corrected local runtime log is
`.codex-logs/v3-phase2-wsol-runtime.log`, SHA-256
`7d5e84e1b1acd8553b56a427879c74303c07e0f1deb6f318571e5879169d74c3`,
exit `0`.

## Local deterministic base fixtures

The existing generic badge-required fixture remains reusable:

| Address | Owner | Data | Purpose |
| --- | --- | --- | --- |
| `Gx94yFBPZ4bQu5EtAqG6zPNuxEFpT2BtvWGYhMjSbC2c` | Token-2022 | 202-byte initialized mint with `MintCloseAuthority` | Badge-required base-mint profile |
| `DWLtSWtFCF81ABs5cEAuUJKg5Cp5xrUoYBdJEwbHKxqf` | Meteora DAMM v2 | 168-byte canonical TokenBadge | Valid badge-required base proof |

Their committed JSON SHA-256 values at the v3.0 start are respectively
`83b67810450fb6a947b8b220ac5f21dec1fcb89034cc7041abb6d67e9b6215cd`
and `bdffb3b6b8e28946475161f15cec3aeb99ac9e926360f0b58560d404683b637a`.

Phase 2 regenerated both files byte-for-byte, passed the two generator tests,
and passed seven focused fixture, PDA, WSOL-profile, and native-account support
tests. Static WSOL token-account fixtures are intentionally absent; canonical
WSOL ATAs and donor accounts are created by the pinned runtime path.

The final fixture set must also exercise:

- legacy base;
- permissionless Token-2022 base;
- transfer-fee base;
- badge-required Token-2022 base;
- donor base account;
- runtime-created donor WSOL account.

## Phase 2 exit evidence

All Phase 2 exit requirements are represented by exact artifacts above. The
Phase 2 form of `scripts/verify-meteora-wsol.sh`, SHA-256
`5f070de95acb7ff71abbeeed3966641fb3ae6a9698783fd7a90a3395fbfe3487`,
verifies the exact manifest/lockfile graph; every captured hash, request shape,
and decoded field; source ELF/IDL hashes; retained base fixtures; deterministic
regeneration; decoder and seven support tests; and strict Clippy. It also
starts a fresh isolated Agave 3.1.10 ledger after checking its complete port
range, generates an isolated payer, runs the native WSOL proof, stops that
validator, checks exact acceptance counts `300/0/300`, checks exactly seven
broad test declarations, checks absence of all 16 superseded artifacts, and
checks whitespace. It printed
`PHASE2_METEORA_WSOL_EVIDENCE_OK` and exited `0`; the preserved log is
`.codex-logs/v3-phase2-verifier.log`, SHA-256
`fb9682bdc0c041df9915e01742258de6a02a82fcbfaa19c43342c60aa119d644`.
At Phase 2 closure, that script remained the single evolving verification
entry point and still had to gain the later Phase 3–10 gates.

## Phase 7 transaction-size ceiling

The locked dependency graph resolves `solana-packet 3.0.0` with registry
checksum
`6edf2f25743c95229ac0fdc32f8f5893ef738dbf332c669e9861d33ddb0f469d`.
Its reviewed registry source is
`solana-packet-3.0.0/src/lib.rs`, SHA-256
`b8073c147808f1ae172971fc1f71b22421272765a313bb2747ba54732fee1088`.
Line 27 asserts `PACKET_DATA_SIZE == 1232`; line 32 defines it as
`1280 - 40 - 8`, the IPv6 minimum MTU less its IPv6 and fragment headers.
Therefore Phase 7 uses exactly `1,232` bytes as the effective serialized
transaction ceiling and requires at least `62` bytes remaining to exceed the
frozen 5% headroom requirement.

The Phase 2 evidence body is now retained in
`scripts/verify-phase2-evidence.sh`; `scripts/verify-meteora-wsol.sh` is the
outer canonical verifier that invokes it in the fixed Phase 7 order.
