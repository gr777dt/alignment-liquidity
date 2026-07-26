# Current Status

## Target version

Meteora Production Closure v3.0 — Base Token / WSOL.

## Starting branch

`agent/meteora-production-closure-v2`

## Starting commit

`acded222a99776ad2d725c66f1f6c7e877330a3a`

The starting commit is local and unpushed. Public `main` remains at
`4121271b4ba86f4e915a90da885f06494288a905`.

## Current branch

`agent/meteora-wsol-production-closure-v3`

## Current working commit

`d84aa22de284d542035b90a3c29bfb5f5847d720`

This local commit contains the independently reviewed Phase 1 v3.0 document
freeze. Phase 2 evidence changes are present in the working tree; no
production-source change has been made.

## Phase

Phase 2 — exact Meteora and WSOL dependency and fixture evidence complete,
verified, and independently reviewed; local phase commit is in progress.

## Frozen product definition

For each registered base mint, register exactly one market whose quote is
canonical WSOL `So11111111111111111111111111111111111111112`, whose quote
program is legacy SPL Token
`TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`, and whose quote decimals are
`9`. Create one canonical Meteora DAMM v2 customizable Compounding pool with
base as token A and WSOL as token B, use one canonical protocol-owned position,
and atomically permanently lock all initial and later liquidity. The final
release also requires secure Config bootstrap, prefunded-account and
token/lamport-surplus liveness, dual-fixture verification, measured headroom,
clean-clone reproduction, one CI workflow, a separate final review, and a local
canary package.

## Completed

- Read the complete 2,180-line v3.0 goal and the complete current `AGENTS.md`,
  `SPEC.md`, `ACCEPTANCE.md`, `UPSTREAM.md`, and `STATUS.md`.
- Verified the clean starting branch
  `agent/meteora-production-closure-v2` at exact commit `acded222…`.
- Created `agent/meteora-wsol-production-closure-v3` directly from that commit.
- Verified `origin` is `https://github.com/gr777dt/alignment-liquidity.git`,
  the repository has 60 tracked files, and the new branch has no upstream push.
- Preserved the former v2.0 branch and its commits as historical evidence.
- Verified production source, manifests, `Anchor.toml`, the broad integration
  harness, and generic support modules remain byte-identical to public baseline
  commit `4121271…`.
- Inventoried the post-baseline tree: five canonical documents, reusable
  Meteora source/deployed evidence, former-quote fixtures and checks, the
  deterministic fixture generator, and one focused former-quote support test.
- Confirmed exactly seven broad integration test functions remain in
  `tests/src/meteora_integration.rs`.
- Created the dedicated `alignment-liquidity-v3` tmux session with
  `execution`, `monitoring`, `upstream`, and `tests` windows.
- Reproduced the locked Phase 0 host baseline in that session. Rust and Cargo
  report `1.93.0`; formatting, locked metadata, workspace check, workspace
  build, strict Clippy, 17/17 native unit tests, and `git diff --check` all
  exited `0`. The log is
  `.codex-logs/v3-phase0-host-baseline.log`; the status file contains `0`.
- Replaced all five canonical durable-memory documents with the v3.0
  base-token/canonical-WSOL target.
- Frozen the exact WSOL mint, legacy token program, nine decimals, and
  base-token-A/WSOL-token-B orientation before production changes.
- Preserved the complete 2,180-line goal in `SPEC.md`.
- Transcribed the 196 section 33 criteria and reconciled every explicit
  requirement elsewhere in the goal through two independent full-goal audits.
- The corrected frozen checklist contains 300 criteria: 196 section 33 plus
  104 cross-cutting requirements.
- Verified the corrected document titles, source hierarchy, exact required
  status-heading sequence, WSOL constants, `300/0/300` checklist counts,
  exactly seven broad test functions, and whitespace with exit `0`.
- Completed independent acceptance and upstream-evidence reviews. The final
  reruns report no remaining document findings.
- Committed the Phase 1 document freeze locally as
  `d84aa22de284d542035b90a3c29bfb5f5847d720` with author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- Re-ran the Phase 1 verifier on that exact commit with exit `0`.
- Added exact already-resolved decoder dependencies (`base64 0.22.1`,
  `serde_json 1.0.151`, and `sha2 0.10.9`) to the test crate. The resolved
  graph remains pinned in `Cargo.lock`.
- Captured canonical WSOL mint and badge sentinel in one finalized RPC context
  at slot `435282892`; committed-request, response, and pinned decoder
  regeneration all pass.
- Verified the mint owner, 82-byte legacy layout, raw SHA-256, nine decimals,
  initialized/no-authority profile, absent sentinel lookup, and exact wrapper
  Config/protocol/ATA/sentinel derivations.
- Verified pinned Agave `3.1.10` exposes canonical WSOL without an account
  preload. A local runtime proof covered ATA creation, lamport funding plus
  `sync_native`, exact `2,039,280` reserve, positive unsynchronized surplus,
  underbacking and non-native rejection, and a native transfer that preserved
  the pre-existing surplus.
- Replaced static former-quote token-account generation with retained
  deterministic badge-required base fixtures plus exact WSOL derivation tests.
- Removed ten former-quote-only tracked fixtures/evidence files and the former
  focused compatibility binary. Every deletion remains recoverable from Git
  history.
- Rebuilt the pinned Meteora source fixture and matching IDL. The exact source
  and SDK checkouts were clean, all commit/tree/tool versions matched, and the
  rebuilt ELF and IDL were byte-identical to the committed artifacts.
- Regenerated the retained base mint/badge fixtures byte-for-byte and passed
  two generator tests plus seven focused WSOL/fixture/PDA/native-state tests,
  including independent invalid-reserve, underbacking, and non-native
  rejection.
- Captured the Meteora program and ProgramData together at finalized slot
  `435283743`, parsed both upgradeable-loader states, extracted the
  2,174,352-byte ELF, and independently reproduced the exact ELF with Agave
  `3.1.10`.
- Recorded deployment slot `428936648`, ProgramData
  `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH`, upgrade authority
  `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd`, and every raw and decoded
  artifact hash.
- Replaced the inherited deployed snapshot and ELF with the fresh
  slot-`435283743` capture. The ELF hash remains
  `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb`;
  it differs from the source fixture first at one-based byte `41` and is
  `650,632` bytes larger.
- Replaced the former Phase 2 evidence script with the evolving canonical
  `scripts/verify-meteora-wsol.sh`. Its Phase 2 gates verify all exact
  manifest/lock, Meteora/WSOL/source/base-fixture hashes, request shapes, and
  decoded fields; deterministic regeneration; focused tests; strict Clippy;
  exact `300/0/300` acceptance counts; exactly seven broad test declarations;
  all 16 removed artifacts; and whitespace.
- The canonical script now starts a fresh isolated Agave `3.1.10` ledger after
  checking its complete port range, generates an isolated payer, executes the
  native WSOL runtime proof, and stops only that temporary validator.
- The Phase 2 verifier printed `PHASE2_METEORA_WSOL_EVIDENCE_OK` and exited
  `0`.
- Three independent read-only Phase 2 reviews verified the complete evidence
  and scope diff with no unresolved Critical, High, Medium, or Low finding.

## In progress

- Stage the exact reviewed 38-path Phase 2 set, create the local phase commit
  with the frozen GitHub-linked identity, and verify that exact commit.

## Remaining

- Remaining Phase 2 evidence work followed by Phases 3–10: secure bootstrap and
  WSOL specialization, liveness hardening, the final seven-test suites against
  both fixtures, metrics and canonical verification, clean-clone proof, CI,
  final review, and release/canary freeze.

## Current blocker

None. The former fixed-quote dependency is historical and does not apply to
canonical WSOL. No v3.0 product blocker has been observed.

## Last verified command

```text
printf "running\n" > .codex-logs/v3-phase2-verifier.status; AGAVE_BIN_DIR="$PWD/.codex-logs/tools/agave-3.1.10/bin" bash scripts/verify-meteora-wsol.sh > .codex-logs/v3-phase2-verifier.log 2>&1; phase2_verifier_final_code=$?; printf "%s\n" "$phase2_verifier_final_code" > .codex-logs/v3-phase2-verifier.status
```

The command ran inside `alignment-liquidity-v3:execution`.

## Last verified result

Exit `0`. Every Phase 2 evidence gate passed and the script printed
`PHASE2_METEORA_WSOL_EVIDENCE_OK`. The log is
`.codex-logs/v3-phase2-verifier.log`, SHA-256
`fb9682bdc0c041df9915e01742258de6a02a82fcbfaa19c43342c60aa119d644`.
The status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

Post-verifier document-only proof:

- Exact command:
  `bash .codex-logs/run-v3-phase1-docs.sh >
  .codex-logs/v3-phase2-final-doc-check.log 2>&1`.
- Exit status: `0`.
- Result: exact headings, v3.0 titles and hierarchy, WSOL constants,
  `300/0/300`, seven broad test declarations, and whitespace all passed.
- Log SHA-256:
  `b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`.

Phase 2 Meteora-capture correction record:

- First formatting command:
  `cargo +1.93.0 fmt --all -- --check`.
- Exit status: `1`.
- Preserved failure log:
  `.codex-logs/v3-phase2-meteora-decoder-format-check.failure.log`, SHA-256
  `971f809487337389d1f6724cfd6baacd1c769c7b3c22eab2bbda427438ff7929`.
- Classification: repository implementation, limited to the new decoder.
- Narrow root cause: the new decoder required only rustfmt layout changes.
- Correction: run `cargo +1.93.0 fmt --all`.
- Smallest affected rerun: the same formatting check; exit `0`.
- Complete Phase 2 verifier result: exit `0`.

Phase 2 Meteora-decoder correction record:

- First decoder command:
  `CARGO_NET_OFFLINE=true cargo +1.93.0 run --locked -p
  alignment-liquidity-tests --bin decode_meteora_snapshot -- --request
  tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.request.json
  --response
  tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.response.json
  --program-show
  tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.program-show.json
  --cli-dump .codex-logs/v3-phase2-meteora-capture/cli-dump.so
  --cli-version-file
  .codex-logs/v3-phase2-meteora-capture/solana-version.txt --source-elf
  tests/fixtures/cp_amm.so --elf-output
  tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so
  --decoded-output
  tests/fixtures/snapshots/meteora-mainnet-finalized-435283743.decoded.json
  --captured-at-utc 2026-07-26T06:46:57Z`.
- Exit status: `1`.
- Preserved failure log:
  `.codex-logs/v3-phase2-meteora-capture/decode.failure-version-guard.log`,
  SHA-256
  `2c40f79fdf00a0eeb2154a8d8e1d22a2065666d0a5c2ed3f40c6ae404fa58087`.
- Classification: deployed Meteora fixture decoder.
- Narrow root cause: the CLI-version guard expected an incorrect parenthesis
  placement instead of the exact `client:Agave` marker emitted by Agave
  `3.1.10`.
- Correction: match the exact recorded CLI marker.
- Smallest affected rerun: the same decoder invocation; exit `0`, exact ELF
  and decoded output reproduced.
- Complete Phase 2 verifier result: exit `0`.

Phase 2 capture-status summary correction record:

- Exact reporting command:

  ```text
  for path in .codex-logs/v3-phase2-meteora-decoder-format-check.failure.status .codex-logs/v3-phase2-meteora-capture/decode.failure-version-guard.status .codex-logs/v3-phase2-meteora-capture/capture.status .codex-logs/v3-phase2-meteora-capture/decode.status .codex-logs/v3-phase2-meteora-capture/final-check.status; do printf '%s=' "$path"; tr -d '\n' < "$path"; printf '\n'; done
  ```

- Overall shell exit: `0`; each `tr` invocation emitted
  `zsh:1: command not found: tr`, so the intended status values were not
  printed.
- No persistent log or status file was created for this read-only reporting
  command.
- Classification: repository implementation tooling.
- Narrow root cause: the loop variable named `path` shadowed zsh's special
  command-search array.
- Corrected smallest rerun:

  ```text
  for status_path in .codex-logs/v3-phase2-meteora-decoder-format-check.failure.status .codex-logs/v3-phase2-meteora-capture/decode.failure-version-guard.status .codex-logs/v3-phase2-meteora-capture/capture.status .codex-logs/v3-phase2-meteora-capture/decode.status .codex-logs/v3-phase2-meteora-capture/final-check.status; do printf '%s=' "$status_path"; /usr/bin/tr -d '\n' < "$status_path"; printf '\n'; done
  ```

- Rerun exit `0`; statuses confirmed as `1, 1, 0, 0, 0`.
- No tracked artifact was changed by this reporting error.

Phase 2 reused-ledger runtime correction record:

- Exact failed command:

  ```text
  bash .codex-logs/run-v3-phase2-wsol-runtime.sh > .codex-logs/v3-phase2-wsol-runtime.log 2>&1
  ```

- Runtime-script exit status: `1`.
- The surrounding status-recording shell command stored that `1` in
  `.codex-logs/v3-phase2-wsol-runtime.status` and itself exited `0` after its
  final `printf`.
- Preserved failure log:
  `.codex-logs/v3-phase2-wsol-runtime.reused-ledger.failure.log`, SHA-256
  `5f8c3190c28bca06e58085052a02c95cf166d7789bdfa46a346eb4bd5c687f4d`.
- Classification: validator/runtime test assumption.
- Narrow root cause: the ignored helper reused a persistent ledger whose
  canonical protocol-authority WSOL ATA retained the first proof's funded
  state, while the proof intentionally requires a fresh initial ATA.
- Immediate validator restart command:

  ```text
  /Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin/solana-test-validator --reset --ledger .codex-logs/v3-phase2-wsol-native/ledger --bind-address 127.0.0.1 --rpc-port 18899 --faucet-port 18900 --gossip-port 29001 --dynamic-port-range 29002-29100 --limit-ledger-size 50000 > .codex-logs/v3-phase2-wsol-native/validator.log 2>&1
  ```

- Corrected proof command:

  ```text
  printf "running\n" > .codex-logs/v3-phase2-wsol-runtime.status; bash .codex-logs/run-v3-phase2-wsol-runtime.sh > .codex-logs/v3-phase2-wsol-runtime.log 2>&1; phase2_wsol_runtime_corrected_code=$?; printf "%s\n" "$phase2_wsol_runtime_corrected_code" > .codex-logs/v3-phase2-wsol-runtime.status
  ```

- Corrected rerun exit: `0`; three focused native-state tests and the complete
  runtime proof passed. Log:
  `.codex-logs/v3-phase2-wsol-runtime.log`, SHA-256
  `7d5e84e1b1acd8553b56a427879c74303c07e0f1deb6f318571e5879169d74c3`.
- Durable correction: the tracked canonical verifier now creates, checks,
  uses, and stops its own isolated fresh validator and payer every run.

Phase 2 source-fixture build correction record:

- First exact command: `CARGO_NET_OFFLINE=true anchor build --ignore-keys`.
- Exit status: `1`.
- Preserved log:
  `.codex-logs/v3-phase2-source-fixture-reverify.log`.
- Classification: source fixture build environment.
- Narrow root cause: exported `RUSTUP_TOOLCHAIN=1.93.0` overrode Anchor
  `1.0.2`'s required nightly IDL subprocess and produced 18 account-resolution
  errors.
- Correction: leave `RUSTUP_TOOLCHAIN` unset, separately verify Rust `1.93.0`,
  and retain the exact pinned Anchor and Agave tools.
- Smallest affected rerun: the same exact build command.
- Rerun result: exit `0`, exact committed ELF/IDL bytes reproduced.
- Complete Phase 2 and final verification remain required.

Phase 2 binary-file removal correction record:

- The first multi-file patch attempt returned a tool error before changing any
  file because the tracked binary fixture is not UTF-8 text.
- No shell command ran, so this pre-execution tool error has no process exit
  status or persistent command log.
- Classification: repository implementation tooling.
- Narrow root cause: the text patch mechanism cannot read the binary fixture.
- Correction command: `git rm -- tests/fixtures/pump_mint.bin`.
- Exit status: `0`.
- Smallest proof: `test ! -e tests/fixtures/pump_mint.bin` and
  `git status --short -- tests/fixtures/pump_mint.bin`, exit `0`, report the
  exact staged deletion.
- Complete Phase 2 and final verification remain required.

Phase 1 document-check correction record:

- Exact command:
  `bash .codex-logs/run-v3-phase1-docs.sh > .codex-logs/v3-phase1-documents.log 2>&1`
- Exit status: `1`
- Preserved log: `.codex-logs/v3-phase1-documents.log`
- Classification: repository implementation, limited to documentation.
- Narrow root cause: `ACCEPTANCE.md` required the exact WSOL mint but did not
  print its literal address in the frozen checklist header.
- Correction: add the literal WSOL mint, token program, and decimals to the
  checklist header without changing the then-current 230-criterion count.
- Smallest affected proof: rerun
  `.codex-logs/run-v3-phase1-docs.sh`.
- Smallest proof result: exit `0`, with exact checklist count `230/0/230`.
- Complete verification remains required before final completion.

Independent Phase 1 completeness-audit correction record:

- Result: the 230 boxes were arithmetically correct but omitted 23 explicit
  cross-cutting goal requirements.
- Classification: repository implementation, limited to canonical documents.
- Narrow root cause: the first transcription treated several detailed fixture,
  stable-error, CI, start-of-turn, and final-report requirements as implicit
  in broader boxes.
- Correction: add 23 non-overlapping explicit boxes, making the frozen total
  `253`, strengthen the matching `AGENTS.md` rules, and restore the exact
  required `STATUS.md` top-level heading sequence.
- Smallest affected proof: rerun the Phase 1 document verifier with exact
  `253/0/253` checklist and top-level-heading assertions.
- Complete verification remains required before final completion.

Final Phase 1 checklist-reconciliation record:

- Result: a stricter second comparison identified detailed process, account,
  flow, test-content, release, and canary requirements represented too
  implicitly in the 253-item draft.
- Classification: repository implementation, limited to canonical documents.
- Narrow root cause: aggregate boxes did not name every independently
  verifiable requirement from the complete goal.
- Correction: reconcile both independent audits into 47 additional
  non-overlapping boxes, producing `300` total criteria: 196 section 33 and 104
  cross-cutting.
- Final wording review found and corrected two scope statements: canonical
  WSOL source cardinality is one shared protocol-authority ATA, while the base
  source is per base mint; pool orientation, vault, and sentinel validation
  applies only at boundaries where each item is supplied, stored, or relevant.
- Independent upstream review found and corrected five evidence omissions:
  exact `remove_liquidity` account order, full ATA derivation, maximum
  transfer-fee-inclusive threshold semantics, bytewise pool-seed ordering, and
  explicit pending status for the provisional numeric native reserve. It also
  clarified the 10,000-BPS Compounding consequence.
- Smallest affected proof: rerun the Phase 1 document verifier for exact
  `300/0/300`, exact top-level headings, and seven broad test functions.
- Complete verification remains required before final completion.

## Current repository state

- Branch: `agent/meteora-wsol-production-closure-v3`
- HEAD: `d84aa22de284d542035b90a3c29bfb5f5847d720`
- Remote: `https://github.com/gr777dt/alignment-liquidity.git`
- Public `main`: `4121271b4ba86f4e915a90da885f06494288a905`
- The Phase 1 v3.0 commit is local and unpushed.
- Phase 2 evidence, support, canonical-document, fixture, lockfile, and script
  changes are accepted and uncommitted pending the local phase commit.
- `shared_chat_transcript.txt` remains local-only and excluded through
  `.git/info/exclude`.
- Ignored logs remain under `.codex-logs/`.

## Files changed

- `AGENTS.md` — v3.0 working agreement, source hierarchy, fixed phase and
  verification rules.
- `SPEC.md` — complete frozen v3.0 product and execution specification.
- `ACCEPTANCE.md` — corrected counted 300-criterion v3.0 checklist.
- `UPSTREAM.md` — exact completed Phase 2 Meteora, WSOL, source-fixture, and
  runtime evidence.
- `STATUS.md` — exact branch, baseline, Phase 0, Phase 1, and Phase 2 records.
- `Cargo.lock`, `tests/Cargo.toml` — exact direct decoder dependencies.
- `tests/src/bin/decode_wsol_snapshot.rs` and three slot-`435282892` snapshot
  files — finalized WSOL evidence.
- `tests/src/bin/verify_wsol_native_account.rs`,
  `tests/src/support/{constants,fixtures,pda,token}.rs`, and
  `tests/src/lib.rs` — deterministic WSOL derivation/native-state proofs.
- `tests/src/bin/generate_fixtures.rs` — retained base fixtures and canonical
  WSOL derivations without static WSOL token accounts.
- `tests/src/bin/decode_meteora_snapshot.rs`, the fresh slot-`435283743`
  request, response, program-show, decoded files, and deployed ELF — finalized
  Meteora evidence.
- `scripts/verify-meteora-wsol.sh` — evolving canonical verifier; the
  superseded Phase 2 script was removed.
- Ten former-quote-only fixture/evidence files, the inherited slot-`435141378`
  Meteora snapshot/ELF set, and
  `tests/src/bin/verify_local_fixture_compatibility.rs` — removed.

No production source, broad integration test, workflow, or release file has
changed through this Phase 2 checkpoint.

## WSOL evidence

Frozen constants from the v3.0 goal:

- Mint: `So11111111111111111111111111111111111111112`
- Token program:
  `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`
- Decimals: `9`

Fresh same-context finalized capture:

- Slot/API: `435282892` / `4.1.0`
- Request:
  `tests/fixtures/snapshots/wsol-mainnet-finalized-435282892.request.json`
- Request SHA-256:
  `f1723e0827a1ecdd457634100d8633586c0bf7f0c74a686ffe8c321ffd280936`
- Response SHA-256:
  `4b164f0112f2e6b1727fed8659d775046393038a60e687ae246b98eee5ec3a33`
- Decoded SHA-256:
  `b3fc526340993ff3721536919f53f3d37db31da569af3817fe2db3accfafd631`
- Raw mint-data SHA-256:
  `b0f919425a529f4971ef8dabd535aec34947d5c8c4885df80dae91635b98c5f3`
- Badge sentinel:
  `8dnhmayAP3LA957YgSdP3Nw48ZJM6C4248qfFeyfnxTP`, absent in the same
  finalized response, as expected for canonical legacy WSOL.
- Protocol-authority WSOL ATA:
  `5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK`.

The local Agave `3.1.10` proof measured reserve `2,039,280`, synchronized
`20,000,000` raw units, preserved `777,777` unsynchronized lamports, then
transferred `3,000,000` native units while retaining that surplus. Decoder
tests, deterministic regeneration, exact invalid-reserve, underbacking, and
non-native cases, and strict Clippy all exit `0`. Runtime log:
`.codex-logs/v3-phase2-wsol-runtime.log`, SHA-256
`7d5e84e1b1acd8553b56a427879c74303c07e0f1deb6f318571e5879169d74c3`.

## Base-mint fixture profiles

The reusable baseline provides legacy SPL Token, permissionless Token-2022,
transfer-fee Token-2022, and badge-required Token-2022 paths. The committed
badge-required fixture mint and canonical Meteora badge regenerate
byte-for-byte. Two generator tests and seven focused fixture/PDA/WSOL support
tests pass. Full production-profile integration remains pending Phase 5.

## Meteora source fixture

Reusable source-built fixture:

- Source commit: `bdd8a1e355f484b3cff131578a662c560b97b72f`
- Source tree: `7102a49d2324e84ac7c339b7f55e7d156b2dea72`
- Program ID: `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG`
- ELF: `tests/fixtures/cp_amm.so`, 1,523,720 bytes
- ELF SHA-256:
  `b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63`
- IDL SHA-256:
  `77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7`

Phase 2 reverified:

- source checkout clean at the exact commit/tree above;
- source build command `CARGO_NET_OFFLINE=true anchor build --ignore-keys`;
- Rust/Cargo `1.93.0`, Anchor `1.0.2`, Agave `3.1.10`;
- ELF byte-identical at 1,523,720 bytes and the SHA-256 above;
- IDL byte-identical at 153,207 bytes and the SHA-256 above; and
- fresh SDK checkout `85b0e88dca74b5b8ee4d078624baaa29418253ed`,
  tree `9c0b9c0761fd92a54c9a57e33ce33ac76f9cd006`, matched the IDL.

Verification log:
`.codex-logs/v3-phase2-source-fixture-reverify.log`, SHA-256
`e93d2d739487a6e0d74f68826679b8b71e2a9be50a987a647075299fb2292518`,
exit `0`.

## Meteora deployed fixture

Fresh v3.0 capture:

- Finalized slot/API: `435283743` / `4.1.0`
- Program: `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG`
- ProgramData:
  `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH`, bump `253`
- Deployment slot: `428936648`
- Upgrade authority:
  `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd`
- ELF:
  `tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so`,
  2,174,352 bytes, SHA-256
  `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb`
- Request/response SHA-256:
  `91636b6af3221c6da5ab61aa0da2b13ff1974bd7004a60654893a6c9b271419b`
  /
  `79026e6f5ad501a507997e1ceb7418a03411ef44fad33c8a08e64c4c263c65db`
- Decoded SHA-256:
  `bcfb0f59778444303d0a1c6dedb812d91b769538fdd00b2125b085e66c20e111`
- Program/ProgramData raw-data SHA-256:
  `d89bd2858dbb1cb6a191743f008b38d58d43247b77c2a3705694aef3c0aada66`
  /
  `799087473df1cc71fb95ae0eee3086deaed94264f8732c9cf479fc5af65fc2b1`
- Independent Agave dump: byte-identical.
- Source relationship: first difference at one-based byte `41`; deployed ELF
  is `650,632` bytes larger.
- Final capture-check log:
  `.codex-logs/v3-phase2-meteora-capture/final-check.log`, SHA-256
  `e7e67246a2142c84ee697f635d18fbff31ef15b5455233c48dc95047e3dda500`,
  exit `0`.

## Compute and transaction metrics

Pending Phase 7.

## Review findings

Phase 1 independent document reviews have no remaining findings.

Phase 2 independent evidence review:

- Medium, resolved — `tests/src/support/token.rs` originally accepted any
  encoded native reserve when lamports covered reserve plus amount. This did
  not independently prove rejection of a reserve different from Agave's
  165-byte rent requirement. The helper now requires the expected reserve,
  and `native_account_rejects_invalid_reserve` injects a mismatched reserve.
  Exact focused command:

  ```text
  printf "running\n" > .codex-logs/v3-phase2-invalid-reserve-fix.status; { cargo +1.93.0 fmt --all; cargo +1.93.0 fmt --all -- --check; cargo +1.93.0 test --locked -p alignment-liquidity-tests --lib support::token::tests::native_account_rejects_invalid_reserve -- --exact; } > .codex-logs/v3-phase2-invalid-reserve-fix.log 2>&1; invalid_reserve_fix_code=$?; printf "%s\n" "$invalid_reserve_fix_code" > .codex-logs/v3-phase2-invalid-reserve-fix.status
  ```

  The focused test exited `0`; log
  `.codex-logs/v3-phase2-invalid-reserve-fix.log`, SHA-256
  `3e6a2b660e0036d5de9073ebde5172ce1995ba40aae2e92ea7dc9f935c733dee`.
  The status file contains `0`, SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Medium, resolved — the first ignored runtime helper assumed a fresh
  pre-existing validator and failed on a reused ledger. The preserved
  reproduction exited `1` with log SHA-256
  `5f8c3190c28bca06e58085052a02c95cf166d7789bdfa46a346eb4bd5c687f4d`.
  The canonical verifier now checks an isolated port range, starts a fresh
  pinned Agave ledger and payer, runs the proof, confirms its process, and
  stops it. The stable final verifier exited `0`.
- Low, resolved — the earlier verifier hashed the WSOL request but did not
  assert its method/account ordering, checked only one superseded path, did
  not pin the test manifest/lock hashes, and did not assert exact
  `300/0/300`. Explicit gates now cover each item.

Phase 2 review-tooling correction record:

- Broad read-only scan:

  ```text
  target=3e6a2b660e0036d5de9073ebde5172ce1995ba40aae2e92ea7dc9f935c733dee
  find .codex-logs -type f -size -2M ! -path '*/ledger/*' -print0 2>/dev/null | while IFS= read -r -d '' f; do h=$(shasum -a 256 "$f" | cut -d ' ' -f 1); if test "$h" = "$target"; then printf '%s\n' "$f"; fi; done
  ```

  It was manually interrupted after more than 60 seconds, exit `130`, with no
  output, persistent log/status, or mutation. Classification: read-only
  evidence-audit tooling. Root cause: unnecessarily broad hashing of the
  ignored log tree.
- Narrow optional-glob lookup:

  ```text
  find .codex-logs -maxdepth 2 -type f -newermt '2026-07-26 14:00:00' ! -path '*/ledger/*' -size -2M -print | sort | sed -n '1,240p'
  printf '%s\n' 'KNOWN REVIEW LOG HASHES'
  for f in .codex-logs/v3-phase2-*support*.log .codex-logs/v3-phase2-*review*.log .codex-logs/*artifact*.log; do test -f "$f" && shasum -a 256 "$f"; done
  ```

  The listing succeeded, then zsh rejected the unmatched optional review glob;
  overall exit `1`, with no persistent log/status or mutation. Classification:
  read-only evidence-audit tooling. Root cause: an unguarded optional glob
  under zsh `nomatch`.
- Corrected smallest command:

  ```text
  shasum -a 256 .codex-logs/v3-phase2-invalid-reserve-fix.log .codex-logs/v3-phase2-invalid-reserve-fix.status .codex-logs/v3-phase2-wsol-runtime.reused-ledger.failure.log .codex-logs/v3-phase2-wsol-runtime.reused-ledger.failure.status
  printf '%s\n' 'STATUSES'
  for f in .codex-logs/v3-phase2-invalid-reserve-fix.status .codex-logs/v3-phase2-wsol-runtime.reused-ledger.failure.status; do printf '%s=' "$f"; tr -d '\n' < "$f"; printf '\n'; done
  ```

  Exit `0`; it confirmed invalid-reserve log/status SHA-256 values
  `3e6a2b660e0036d5de9073ebde5172ce1995ba40aae2e92ea7dc9f935c733dee`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`
  with status `0`, and reused-ledger failure log/status SHA-256 values
  `5f8c3190c28bca06e58085052a02c95cf166d7789bdfa46a346eb4bd5c687f4d`
  /
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`
  with status `1`.

Three independent final Phase 2 reviews report no unresolved Critical, High,
Medium, or Low finding. No v3.0 final implementation review has occurred; the
required separate review remains Phase 9.

## Open implementation risks

- Secure ProgramData/upgrade-authority bootstrap is not implemented.
- Fixed WSOL identity and A/B orientation are not enforced in production code.
- WSOL native-account and unsynchronized-lamport-surplus validation do not yet
  exist in production code.
- Valid prefunded deterministic accounts are currently rejected when their
  lamport balance is positive.
- Existing vault coherence rejects harmless positive token surplus.
- The same seven final WSOL tests have not passed against both Meteora
  fixtures.
- Required metrics, the remaining Phase 3–10 canonical-verifier gates,
  clean-clone proof, CI, final review, and canary package do not exist.

## Exact next action

Stage the exact reviewed Phase 2 set, create the local phase commit, verify
that exact commit with `scripts/verify-meteora-wsol.sh`, and only then begin
Phase 3 production work.
