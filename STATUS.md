# Current Status

## Target version

Meteora Production Closure v2.0.

## Starting public commit

The goal names `16870f34be7ca58e286b0bb6cb62340678907fec`.
That public root was subsequently replaced solely to correct Git author
attribution. The active public root is
`4121271b4ba86f4e915a90da885f06494288a905`; both commits have the identical
source tree `bd98f44d03c1b0b095752e634da900b0a824a08f`. All v2.0 work is based on
the current public root so the deleted `Statius` commit is not reintroduced.

## Current working commit

The committed deterministic-fixture result is
`044f3c80e545e6c7b8aaaecdf1e21f8176247e93` on local branch
`agent/meteora-production-closure-v2`; its parent is account-state refresh
commit `9b28ae03466b02a74a446f3cc8b94219e6fd1640`. Production source still matches
public baseline tree `bd98f44…`; Phase 2 Rust changes remain limited to fixture
and support-test code.

## Phase

Phase 2 — production-dependency evidence and independently constructible PUMP
fixtures are captured, but the phase cannot exit because finalized PUMP state
is incompatible with the pinned Meteora badge requirement.

## Frozen product definition

For each launched token, securely register official PUMP mint
`pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn` as the fixed quote/token B,
initialize exactly one canonical Meteora DAMM v2 Compounding pool and one
protocol-owned position, and atomically permanently lock all initial and later
liquidity. The final release must also satisfy secure Config bootstrap,
prefunded-account and vault-surplus liveness, dual Meteora fixture
compatibility, measured transaction headroom, clean-clone verification,
canonical CI, independent final review, and canary-package requirements.

## Completed

- Read the complete 2,037-line v2.0 goal.
- Verified the live public repository is
  `https://github.com/gr777dt/alignment-liquidity`, public, with `main` at
  `4121271b4ba86f4e915a90da885f06494288a905`.
- Verified the current public tree is
  `bd98f44d03c1b0b095752e634da900b0a824a08f`.
- Created a fresh Git repository in the active workspace from the live public
  remote while preserving `shared_chat_transcript.txt` as a local-only,
  untracked-and-excluded user file.
- Restored the five historical canonical documents from the tested development
  checkout as v1 orientation.
- Created persistent `alignment-liquidity-v2` tmux windows named `execution`,
  `monitoring`, `upstream`, and `tests`, with ignored logs under
  `.codex-logs/`.
- Reopened the historical Complete status for Production Closure v2.0.
- Reproduced the current public-root host baseline: formatting, locked
  metadata, workspace check/build, strict Clippy, and 17/17 unit tests.
- Recorded and resolved the first fresh-clone SBF failure: ordinary
  `anchor build` generated a random deploy keypair that did not match the
  declared wrapper ID. `anchor build --ignore-keys` builds the declared program
  without requiring the unavailable production deploy key, while Anchor's
  local-validator configuration loads that ELF at the configured wrapper ID.
- Reproduced the complete validator baseline from this fresh workspace:
  9/9 tests, comprising exactly seven broad behavioral tests and two narrow PDA
  support tests, in 37.94 seconds.
- Reproduced the historical wrapper ELF and IDL hashes exactly.
- Replaced the five historical v1 documents with the frozen v2.0 durable
  memory. `SPEC.md` preserves the complete 2,037-line goal content plus the
  corrected public-root equivalence.
- Created and mechanically counted the fixed 192-item v2.0 acceptance
  checklist. At the Phase 1 document freeze, eight repository/durable-memory
  criteria had complete implementation, deterministic validation, and a
  status record; 184 remained unchecked.
- Verified the required `STATUS.md` structure, source hierarchy, official PUMP
  constant text, exactly-seven test requirement, checklist counts, and
  whitespace validity.
- Committed the document freeze as
  `77d475fd4591fec2215f54b99b6d88e023d20f97`, authored and committed as GitHub
  user `gr777dt`.
- Rebuilt the source Meteora fixture from clean detached upstream commit
  `bdd8a1e355f484b3cff131578a662c560b97b72f` with the frozen tools. The
  1,523,720-byte ELF and 153,207-byte IDL are byte-identical to the committed
  fixture and IDL; the locked CPI-only check also exits zero.
- Fetched official PUMP and its canonical badge PDA in one finalized
  `getMultipleAccounts` response at slot `435141711`, preserved the exact
  request and response, and decoded all 474 mint bytes with pinned
  `spl-token-2022` 10.0.0.
- Refreshed the same two accounts at finalized slots `435151738` and
  `435155349`. The mint supply changed, but the owner, authorities, decimals,
  extension list, extension payloads, and badge state did not. The canonical
  badge remained absent, so the compatibility result was unchanged.
- Independently derived canonical PUMP badge
  `J6ZTErt5Lg9wT5P9o7GDnSN9eQnbQ52gAbGqTJmMMey`, bump `255`, with pinned Rust
  libraries and Agave 3.1.10. The address is absent in the same finalized
  response.
- Proved the PUMP extensions are exactly `TransferHook`, `MetadataPointer`,
  and `TokenMetadata`; flags `802816`. Hook program ID is `None`, but hook
  authority is
  `DMdBa812dBW1CHVhmTyUyVcrBnSbZbfoFC7U14k4riH1`, so the hook is not fully
  disabled under the exact pinned Meteora rule and a badge is required.
- Added the exact captured mint bytes and validator-form account, plus the raw
  request/response, complete decode, and explicit badge-absence snapshot.
- Extended the deterministic fixture generator to derive the frozen Config and
  protocol-authority PDAs, create the canonical protocol-authority PUMP ATA,
  and create an unrelated deterministic PUMP donor ATA. Both 175-byte
  Token-2022 accounts contain `ImmutableOwner` and `TransferHookAccount`, as
  required by the captured mint profile.
- Added the canonical source ATA
  `2HB7kwBQR1jMUfSwtMBvZxHq4uhYPnKBvLvnfxvgTtcX` with raw amount
  `1000000000000`, and donor ATA
  `AncirqJM62z6Zc4VDz227b4zu7PsAKwDPyQ8hHn1pGaV` with raw amount
  `10000000000`. The generator recreates both JSON files byte-for-byte.
- Added and passed two focused generator tests covering both funded amounts,
  the captured required token-account extensions, initialized account layout,
  exact addresses, Config bump `248`, protocol-authority bump `255`, and frozen
  seed model.
- Fetched the live Meteora program and ProgramData in one finalized response
  at slot `435141378`; decoded the canonical ProgramData, deployment slot
  `428936648`, and current upgrade authority
  `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd`.
- Extracted the live 2,174,352-byte ELF with SHA-256
  `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb`.
  An independent Agave 3.1.10 finalized dump is byte-identical. The live ELF
  does not match the reproducible source fixture.
- Added and ran the tracked local fixture compatibility check
  `verify_local_fixture_compatibility`. Agave 3.1.10 loaded the captured
  program fixture and exact PUMP mint fixture on a fresh ledger with the
  canonical PUMP badge account absent. Both the simulation and recorded
  transaction status returned `InstructionError(1, Custom(3007))`; the program
  log identified `AccountOwnedByWrongProgram`, with System Program ownership
  observed where `cp_amm` ownership was required. The pool account remained
  absent, the check exited `0`, and the validator was stopped after the output
  was captured. The 4,082-byte output is preserved at
  `tests/fixtures/snapshots/meteora-local-fixture-pump-compatibility.log`,
  SHA-256
  `bc8796a65574fbe7e17c0feb20a3c10a8962b1517acaeeb74607e1a86d4fee2b`.
- Added `scripts/verify_phase2_evidence.sh`, which verifies every committed
  capture/fixture hash and decoded invariant, re-extracts the live ELF from the
  raw ProgramData response, validates the recorded local fixture result, and
  runs the exact wrapper mint/badge result path.
- Added and passed the narrow deterministic reproduction
  `finalized_pump_snapshot_requires_the_absent_canonical_badge`. The existing
  `inspect_mint` returns `requires_badge = true`; validation of the canonical
  absent account returns `MissingTokenBadge` (`6020`).
- Advanced the fixed checklist to 31/192 complete evidence-backed criteria;
  161 remain unchecked.

## Toolchain and source verification record

The exact version commands were:

```text
rustc +1.93.0 --version
cargo +1.93.0 --version
PATH="/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin:/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin:$PATH" anchor --version
PATH="/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin:/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin:$PATH" solana --version
cargo +1.93.0 metadata --locked --format-version 1 --no-deps
```

All exited `0`. The outputs were Rust `1.93.0`, Cargo `1.93.0`,
`anchor-cli 1.0.2`, and `solana-cli 3.1.10`. Locked metadata reported edition
`2021`, `anchor-lang =1.0.2`, `anchor-spl =1.0.2`, the exact Meteora Git
revision, and the committed workspace `Cargo.lock`.

The source revision and clean source-build commands were:

```text
git -C .codex-logs/source-fixture-audit/damm-v2 rev-parse HEAD HEAD^{tree}
cd .codex-logs/source-fixture-audit/damm-v2
CARGO_NET_OFFLINE=true anchor build --ignore-keys
CARGO_NET_OFFLINE=true cargo +1.93.0 check --locked -p cp-amm --no-default-features --features cpi
cmp -s target/deploy/cp_amm.so /Users/statius/Desktop/meteora_init_contract/tests/fixtures/cp_amm.so
cmp -s target/idl/cp_amm.json /Users/statius/Desktop/meteora_init_contract/idls/cp_amm.json
```

Every command exited `0`. `rev-parse` returned commit
`bdd8a1e355f484b3cff131578a662c560b97b72f` and tree
`7102a49d2324e84ac7c339b7f55e7d156b2dea72`. The clean offline build completed
in 84 seconds, the CPI check completed in 44.73 seconds, both byte comparisons
matched, and the source checkout remained clean with its `Cargo.lock` unchanged
at SHA-256
`e330ff3ed081aa894cc2b16030d39f6e8bda969ba7459c63aa3b06226be92673`.

## In progress

- Phase 2 work independent of the external account state is complete. No Phase
  3 production implementation has started.

## Remaining

- A compatible finalized PUMP/Meteora state or an explicit product/dependency
  scope change remains required. Every Phase 3–10 production change, broad
  PUMP test, metric, CI run, review, and canary proof remains pending behind
  the fixed phase order.

## Current blocker

The official PUMP mint cannot initialize the required canonical Meteora DAMM
v2 pool at the captured finalized state:

1. Exact PUMP data has a `TransferHook` with program ID `None` but non-null
   authority `DMdBa812…`.
2. Exact Meteora source commit `bdd8a1e…` accepts that extension
   permissionlessly only when both fields are `None`.
3. Therefore the canonical PUMP TokenBadge is required.
4. The canonical badge `J6ZTErt…` is absent at finalized slot `435141711` and
   remained absent at finalized refresh slots `435151738` and `435155349`.
5. The wrapper validation path returns `MissingTokenBadge` (`6020`), and the
   local fixture compatibility check returns `AccountOwnedByWrongProgram`
   (`3007`) before pool initialization.

No wrapper-only code change can supply the required program-owned Meteora
account while preserving the frozen canonical and atomic guarantees. The
production requirements can proceed only after an external state change—PUMP's
hook authority clearing itself or an authorized Meteora operator creating the
canonical badge—or after explicit authorization to change the frozen product
or dependency requirements.

## Finalized account-state refresh record

The exact read-only refresh command was:

```text
curl --fail-with-body --silent --show-error --max-time 30 --request POST 'https://api.mainnet-beta.solana.com' --header 'Content-Type: application/json' --data-binary @.codex-logs/pump-blocker-repro/getMultipleAccounts.request.json --dump-header .codex-logs/phase2-state-refresh-20260725/response-headers.txt --output .codex-logs/phase2-state-refresh-20260725/response.json
```

It exited `0`. The response had no JSON-RPC error, API version `4.1.0`, and
finalized context slot `435151738`. HTTP date was
`Sat, 25 Jul 2026 15:23:09 GMT`. The request SHA-256 remained
`416e7f947d41567f4fffc968e3af04aae89eafeda80966a528b4459695b540b0`;
the response SHA-256 is
`4d54dcaffbb92794fc519b134e77f5bbcfdd72ffd47227e15d4f06efe001fed3`.

The pinned decoder command was:

```text
cargo +1.93.0 run --quiet --locked --manifest-path .codex-logs/pump-capture/Cargo.toml -- .codex-logs/phase2-state-refresh-20260725/response.json > .codex-logs/phase2-state-refresh-20260725/decoded.json
```

It exited `0`. The decoded output SHA-256 is
`08ee634149911f6d6b9b25df578586a1a1eb4567afaa64edc2f0737116d4507f`.
The current 474-byte mint SHA-256 is
`901c0ed24dd6487f893874715ec2049eddf24101d0819c464d6604060075c036`
and raw supply is `846688787053488359`. Compared with the committed
slot-`435141711` mint, only one base-mint field changed: raw supply decreased by
`14432738736419`. Byte comparison reported differences only at one-based bytes
`37` through `42`.

The token program, six decimals, null mint and freeze authorities, extension
flags `802816`, extension order, and all three extension payload hashes remain
unchanged. TransferHook authority remains `DMdBa812…`, its program ID remains
`None`, and the canonical badge result remains JSON `null`. The immutable
slot-`435141711` fixture is therefore retained; the refresh changes neither its
historical integrity nor the recorded compatibility result.

After recording this result, `scripts/verify_phase2_evidence.sh` was rerun in
the `alignment-liquidity-v2` tmux session. It exited `0`, printed
`PHASE2_EVIDENCE_OK`, and preserved its output at
`.codex-logs/phase2-state-refresh-20260725/verifier.log`.

After fixture commit `044f3c8`, the same finalized two-address request was run
again:

```text
curl --fail-with-body --silent --show-error --max-time 30 --request POST https://api.mainnet-beta.solana.com --header 'Content-Type: application/json' --data-binary @/Users/statius/Desktop/meteora_init_contract/tests/fixtures/snapshots/pump-mainnet-finalized-435141711.request.json --dump-header .codex-logs/phase2-state-refresh-after-044f3c8.IuUaz7/response-headers.txt --output .codex-logs/phase2-state-refresh-after-044f3c8.IuUaz7/response.json
cargo +1.93.0 run --quiet --locked --manifest-path .codex-logs/pump-capture/Cargo.toml -- .codex-logs/phase2-state-refresh-after-044f3c8.IuUaz7/response.json > .codex-logs/phase2-state-refresh-after-044f3c8.IuUaz7/decoded.json
```

Both commands exited `0`. The response had no JSON-RPC error, API version
`4.1.0`, finalized slot `435155349`, and HTTP date
`Sat, 25 Jul 2026 15:48:30 GMT`. Request, response, decoded-output, and current
mint-data SHA-256 values are respectively
`416e7f947d41567f4fffc968e3af04aae89eafeda80966a528b4459695b540b0`,
`6a2b9f2727c617279be632e8ceb00cdefa9a6d02e68ca56904f3e4a155bda5d0`,
`db4d36c2b46c01c3fa21cf154879f11eca807200c53cc394820aebfea9b90bc5`,
and `20cab43810d01038baa41e5bfb6bbddf6296b08ffab9cc134b8f94e236a6d1b0`.
Raw supply is `846681231917488145`, a decrease of `7555136000214` from the
prior refresh and `21987874736633` from the pinned snapshot. Raw-byte
differences remain limited to one-based bytes `37` through `42`. A normalized
comparison excluding capture metadata, raw-data hash, and the two supply
representations exited `0`: every other decoded field matched the pinned
snapshot. The badge remained absent and the compatibility result was
unchanged.

## Local fixture compatibility command

The validator was started on a fresh isolated ledger with Agave 3.1.10:

```text
/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin/solana-test-validator --reset --ledger /Users/statius/Desktop/meteora_init_contract/.codex-logs/live-gate-repro/ledger --bind-address 127.0.0.1 --rpc-port 8899 --faucet-port 9900 --gossip-port 9901 --dynamic-port-range 9902-9950 --limit-ledger-size 50000 --upgradeable-program cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG /Users/statius/Desktop/meteora_init_contract/tests/fixtures/cp_amm_live_deploy-428936648_capture-435141378.so /Users/statius/.config/solana/id.json --account pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn /Users/statius/Desktop/meteora_init_contract/tests/fixtures/pump_mint.json
```

The tracked check command was:

```text
ANCHOR_WALLET=/Users/statius/.config/solana/id.json LOCAL_VALIDATOR_RPC_URL=http://127.0.0.1:8899 cargo +1.93.0 run --locked --offline --quiet -p alignment-liquidity-tests --bin verify_local_fixture_compatibility
```

## Last verified command

```text
cargo +1.93.0 fmt --all -- --check
cargo +1.93.0 check --locked --workspace --all-targets --quiet
cargo +1.93.0 clippy --locked --workspace --all-targets --quiet -- -D warnings
cargo +1.93.0 test --locked -p alignment-liquidity --lib --quiet
cargo +1.93.0 test --locked -p alignment-liquidity-tests --bin generate_fixtures --quiet
scripts/verify_phase2_evidence.sh
```

## Last verified result

The verifier exits zero and prints `PHASE2_EVIDENCE_OK`. It proves all PUMP and
Meteora request/response, decoded snapshot, captured mint, source ELF, live
ELF, program-show, local fixture result, tracked check source, and IDL hashes;
confirms both accounts in each RPC request share the recorded finalized
context; re-extracts the committed live ELF byte-for-byte; proves source/live
are different; validates the exact local result `3007`, pool absence, and exit
`0`; regenerates all four synthetic account fixtures into a fresh ignored
directory and compares them byte-for-byte; validates the source and donor raw
account-data hashes; runs the two generator tests and deterministic badge-state
test; confirms exactly 192 checklist items (31 checked, 161 unchecked);
confirms exactly seven broad test functions; and passes `git diff --check`.
Formatting, locked all-target checks, strict Clippy, and the wrapper's 17/17
unit tests also exit zero. The complete sequence ran in the
`alignment-liquidity-v2` tmux session, exited `0`, and is preserved at
`.codex-logs/phase2-fixture-final-sequence-20260725.log`; its status file
contains `0`.

The exact nonzero setup results and their corrections were:

1. `CARGO_NET_OFFLINE=true anchor build` exited `1`. Classification:
   repository implementation. A newly generated local keypair contained
   `BAzPUb…`, while the source declares `EqEyjz…`. The build command was changed
   to `CARGO_NET_OFFLINE=true anchor build --ignore-keys`; rerunning
   `bash .codex-logs/run-phase0-validator.sh` exited `0` and the validator suite
   passed 9/9 in 37.94 seconds.
2. `shasum -a 256 Cargo.lock | awk "{print \\$1}"` exited `2`.
   Classification: source Meteora fixture. Shell expansion produced an invalid
   awk expression, leaving four report fields blank even though the source
   build itself exited `0`. The reporting commands were changed to direct
   `shasum -a 256`, `stat`, and `cmp -s` calls. The smallest rerun recorded the
   lock, ELF, and IDL hashes, both comparison statuses as `0`, and the complete
   values in `.codex-logs/source-fixture-audit/post-build-facts.txt`.
3. `cargo +1.93.0 test --locked -p alignment-liquidity-tests support::fixtures::tests::finalized_pump_snapshot_requires_the_absent_canonical_badge -- --exact`
   initially exited `101`. Classification: test assumption. The assertion
   compared an Anchor error value containing source-location metadata. It was
   changed to compare the stable error name, number, and message. The same
   command then exited `0` with 1/1 test passing.
4. `zsh .codex-logs/run-phase2-evidence.sh` exited `127`. Classification:
   repository implementation. A function-local variable named `path` changed
   zsh's command lookup path. Renaming it to `artifact_path`, then moving the
   verifier to the tracked Bash script, corrected the command lookup.
   `scripts/verify_phase2_evidence.sh` now exits `0` and prints
   `PHASE2_EVIDENCE_OK`.
5. `cargo +1.93.0 fmt --all -- --check` exited `1`. Classification: repository
   implementation. The new support-test imports required rustfmt layout.
   `cargo +1.93.0 fmt --all` exited `0`, and the same check then exited `0`.
6. `cargo +1.93.0 test --workspace --lib` reached the seven tests that require
   a local validator and was manually stopped with status `130`.
   Classification: test assumption. The bounded host command was corrected to
   `cargo +1.93.0 test --locked -p alignment-liquidity --lib --quiet`; it exited
   `0` with 17/17 unit tests passing. Validator suites remain separate.
7. `bash .codex-logs/pump-blocker-repro/run-decode.sh` exited `101`.
   Classification: PUMP fixture. The first temporary lock selected
   `spl-token-group-interface 0.7.2`, which did not compile with the pinned
   `spl-token-2022 10.0.0` types. Pinning
   `spl-token-group-interface =0.7.1`, regenerating the temporary lock offline,
   and rerunning the same command produced exit `0` and the recorded complete
   mint decode.
8. `bash .codex-logs/pump-blocker-repro/run-exact-path.sh` exited `101`.
   Classification: frozen dependency graph. Its standalone graph did not
   reproduce the workspace's feature-unified Anchor context, and `cp-amm`
   stopped at the `CpiReturnData` type. The check was moved into
   `tests/src/support/fixtures.rs` under the repository lockfile. The targeted
   command in item 3 then exited `0`.
9. `cargo +1.93.0 check --manifest-path .codex-logs/live-gate-repro/Cargo.toml`
   initially exited `101`. Classification: frozen dependency graph. The
   temporary manifest and lock differed from the repository test package.
   Aligning them with `tests/Cargo.toml` and the repository lockfile made
   `cargo +1.93.0 check --locked --offline --manifest-path .codex-logs/live-gate-repro/Cargo.toml`
   exit `0`. The final check was moved to
   `tests/src/bin/verify_local_fixture_compatibility.rs`; its recorded run
   exited `0`.
10. `cmp .codex-logs/phase2-state-refresh-20260725/pump_mint.bin tests/fixtures/pump_mint.bin`
    exited `1`. Classification: PUMP fixture.
    The finalized mint supply changed between slots `435141711` and
    `435151738`, so full account-byte equality was not expected after decoding.
    The comparison was narrowed to the compatibility-relevant decoded fields
    while the complete byte difference was preserved. The pinned decoder
    exited `0`; `cmp -l` located differences only at bytes `37`–`42`; all
    extension payload hashes matched; and the badge remained absent.
11. `cargo +1.93.0 test --locked -p alignment-liquidity-tests --bin generate_fixtures -- --nocapture`
    initially exited `101`. Classification: test assumption. The first address
    assertion expected Config bump `254`; both the pinned Rust derivation and
    independent Agave 3.1.10 derivation returned bump `248` and the same Config
    address. The expected bump was corrected to `248`, and the same command
    then exited `0` with 2/2 tests passing. The independent commands were:

    ```text
    /Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin/solana find-program-derived-address EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv string:config --output json-compact
    /Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin/solana find-program-derived-address EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv string:protocol_authority pubkey:522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a --output json-compact
    ```

    They exited `0` and returned Config `522eYq37…`, bump `248`, and protocol
    authority `6zdt5QKZ…`, bump `255`.

Relevant local logs remain under `.codex-logs/phase0-*`,
`.codex-logs/source-fixture-audit/`, `.codex-logs/pump-blocker-repro/`, and
`.codex-logs/live-gate-repro/`. The current refresh is preserved under
`.codex-logs/phase2-state-refresh-after-044f3c8.IuUaz7/`; fixture-generation and
verification outputs are preserved in `.codex-logs/pump-ata-fixture-test*.log`,
`.codex-logs/phase2-fixture-final-sequence-20260725.log`, and
`.codex-logs/phase2-post-commit-044f3c8.log`. None of these setup corrections
affected captured bytes or production source.

## Current repository state

- Branch: `agent/meteora-production-closure-v2`, created from `origin/main`.
- Remote: `https://github.com/gr777dt/alignment-liquidity.git`.
- The five canonical v2.0 documents were frozen in `77d475f`; Phase 2 evidence
  updates to `UPSTREAM.md`, `ACCEPTANCE.md`, and `STATUS.md` are committed in
  `7aaa9fd`; the first finalized account-state refresh is committed in
  `9b28ae0`; deterministic PUMP account fixtures are committed in `044f3c8`.
- No production source has been changed. Phase 2 adds immutable evidence,
  deterministic fixture material, focused fixture tests, a narrow support test,
  a local fixture compatibility binary, and an evidence verifier.
- The pre-existing `shared_chat_transcript.txt` remains local-only and is
  excluded through `.git/info/exclude`; it is not a project dependency.

## Files changed

- `UPSTREAM.md` — exact finalized PUMP/live Meteora evidence, complete PUMP
  profile, source rebuild, deterministic account fixtures, and compatibility
  conclusion.
- `ACCEPTANCE.md` — still exactly 192 items; now 31 checked and 161 unchecked.
- `STATUS.md` — this evidence and blocker record.
- `scripts/verify_phase2_evidence.sh` — deterministic committed Phase 2 proof.
- `tests/src/bin/generate_fixtures.rs` — byte-exact synthetic fixture
  generation and two focused tests.
- `tests/src/bin/verify_local_fixture_compatibility.rs` — tracked local fixture
  compatibility check.
- `tests/src/support/fixtures.rs` — exact captured-state failure regression.
- `tests/fixtures/pump_mint.{json,bin}` — immutable captured PUMP account.
- `tests/fixtures/pump_protocol_authority_ata.json` — canonical funded PUMP
  source account.
- `tests/fixtures/pump_donor_ata.json` — deterministic funded PUMP donor
  account.
- `tests/fixtures/cp_amm_live_deploy-428936648_capture-435141378.so` — exact
  finalized live Meteora ELF.
- `tests/fixtures/snapshots/` — exact requests/responses, independent decodes,
  program-show evidence, badge-absence record, and local fixture output.

## PUMP snapshot

Finalized slot `435141711`, API `4.1.0`. The mint is a 474-byte initialized
Token-2022 mint, SHA-256
`6fc17c1fae0fe33bcb2cf0c9e56efea6b080c625108a18bdd130fd9eb62c800b`,
with 6 decimals, raw supply `846703219792224778`, and no mint or freeze
authority. Its complete extensions are:

- `TransferHook`: authority `DMdBa812…`, program ID `None`;
- `MetadataPointer`: authority `None`, address is PUMP itself; and
- `TokenMetadata`: update authority `None`, name `Pump`, symbol `PUMP`,
  self-mint, frozen URI, no additional fields.

The canonical badge is `J6ZTErt…`, bump `255`, and is absent. Raw response
SHA-256 is
`0fa0f5eb8b7727e931de1c5e99b3d772278e79a79eb3b10206f1b618be341628`.
At the latest finalized refresh slot `435155349`, only the mutable supply field
differed: raw supply was `846681231917488145`, current mint SHA-256 was
`20cab43810d01038baa41e5bfb6bbddf6296b08ffab9cc134b8f94e236a6d1b0`,
and the badge remained absent. The pinned profile and compatibility result were
unchanged.

The synthetic source fixture is canonical ATA
`2HB7kwBQR1jMUfSwtMBvZxHq4uhYPnKBvLvnfxvgTtcX`, with token authority
`6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN`, Token-2022 account owner
program, and raw amount `1000000000000`. Its JSON SHA-256 is
`26b5682858bf7478e3893a6d9396ddc5096d29ca142533919c949da0cd35b374`;
its 175 raw data bytes hash to
`f03cbcf987d74c47aaf681a881e54da34c8c986776149691396b75844690f672`.
The donor ATA is `AncirqJM62z6Zc4VDz227b4zu7PsAKwDPyQ8hHn1pGaV`, with
raw amount `10000000000`; its JSON and raw-data hashes are
`7eedcbda3cd17f4771be510f8b07f58d6bda0948861d8678647a38395438cfc2`
and `2bb9f8eda944892603640bd356eb87380a85c84bcd29d683ca55574658163e4a`.
Both accounts are initialized Token-2022 accounts with `ImmutableOwner` and
`TransferHookAccount`; the hook-account transferring flag is false.

## Meteora source fixture

The fixture at `tests/fixtures/cp_amm.so` was freshly rebuilt from clean exact
commit `bdd8a1e…`. Its 1,523,720-byte size and SHA-256 are
`b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63`
and it compares byte-for-byte equal. The matching freshly generated and exact
SDK-commit 153,207-byte IDL hash is
`77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7`.

## Meteora deployed fixture

Finalized capture slot `435141378`, API `4.1.0`. ProgramData
`AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH` was independently derived,
linked by the program account, and captured in the same response. Deployment
slot is `428936648`; current upgrade authority is `JADaUV8…`. The exact live
ELF is 2,174,352 bytes, SHA-256 `16eeb0…bfb`, and is byte-identical to an
independent finalized CLI dump. It differs from the source fixture by 650,632
bytes, first differing at one-based byte 41. The local fixture compatibility
check used this ELF and the exact PUMP fixture on a fresh ledger. It returned
custom error `3007`, recorded the expected `cp_amm` owner and observed System
Program owner for the absent badge account, confirmed the pool remained
absent, and exited `0`.

## Compute and transaction metrics

Pending instrumentation and measurement in Phase 7.

## Security review findings

No v2.0 final adversarial review has occurred. The isolated review is Phase 9.

## Open implementation risks

- Finalized official PUMP does not satisfy the pinned Meteora badge
  requirement because the canonical badge account is absent. This is the
  current external-state dependency.
- Secure ProgramData/upgrade-authority bootstrap is not implemented.
- Official PUMP is not yet hard-enforced as token B.
- Prefunded downstream-account liveness is not yet implemented or verified.
- Existing vault coherence rejects harmless positive surplus.
- The required seven-test fixture compatibility suite remains pending Phase 6;
  the completed Phase 2 check covers only the current PUMP badge state during
  pool initialization.
- Required compute/size/account metrics, canonical verification script, CI,
  clean-clone proof, final review, and canary package do not yet exist.

## Exact next action

Wait for and re-capture one of the two compatible external states—PUMP hook
authority cleared to `None`, or canonical Meteora badge `J6ZTErt…` created by
an authorized Meteora operator—or obtain explicit authorization to revise the
frozen PUMP/Meteora requirement. The latest finalized refresh at slot
`435155349` shows neither change. Re-run
`scripts/verify_phase2_evidence.sh` after any new finalized capture before
beginning production code changes.
