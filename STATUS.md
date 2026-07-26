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

`efc61e25dcdb7167f53d40a80ccd1e8d1f8d5eb5`

This local commit contains the independently reviewed and verified Phase 2
Meteora/WSOL evidence closure. The complete Phase 3 change set is currently a
verified, uncommitted working tree based on this commit.

## Phase

Phase 3 — secure Config bootstrap and fixed-WSOL specialization; independent
review and canonical rerun complete, local commit pending.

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
- Committed the exact reviewed Phase 2 set locally as
  `efc61e25dcdb7167f53d40a80ccd1e8d1f8d5eb5`, subject
  `Pin Meteora and WSOL production evidence`, with author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- Re-ran `scripts/verify-meteora-wsol.sh` on that exact clean commit with exit
  `0`; the isolated WSOL runtime and every Phase 2 gate passed.
- Added secure Config initialization using the exact wrapper executable,
  canonical linked ProgramData, upgradeable-loader ownership/state, and the
  current non-null upgrade authority as bootstrap signer.
- Replaced the implicit stored authority with an explicit non-default
  `operational_authority` while preserving the 51-byte Config account layout,
  and required that authority on Launch registration and both Meteora flows.
- Fixed Launch registration to canonical WSOL mint
  `So11111111111111111111111111111111111111112`, legacy SPL Token,
  and nine decimals; base-equals-WSOL and caller-selected quote identity are
  rejected. The canonical WSOL badge sentinel is enforced in both Meteora
  flows where the quote badge account is supplied.
- Captured and stored the validated base-mint profile during registration and
  revalidated it, the fixed WSOL mint/profile, token orientation, canonical
  source ATA, vault, and badge sentinel at every initialization and later-add
  boundary where those accounts are used.
- Kept generic mint-profile parsing in `core/mint.rs`, fixed WSOL mint-account
  validation in `core/wsol.rs`, and Meteora-specific badge/PDA logic inside
  `features/meteora/`.
- Appended stable errors `6063` through `6080` without changing prior error
  numbers. They cover wrapper/ProgramData/bootstrap validation and every
  frozen WSOL identity, orientation, source, vault, badge, and native-state
  result required by Phase 3.
- Preserved the Config data size at 43 bytes, Config total size at 51 bytes,
  Launch data size at 348 bytes, Launch total size at 356 bytes, and the four
  frozen public instructions.
- Added shared exact Config/Launch instruction builders and a standalone
  Phase 3 runtime verifier. The verifier covers wrong wrapper and ProgramData,
  unrelated bootstrap signer, immutable ProgramData, default operational
  authority, duplicate Config and Launch, WSOL-as-base, unrelated Launch
  signer, non-WSOL quote, wrong WSOL program, exact stored state, and unrelated
  signers for both Meteora instruction account shapes with 14 relevant
  accounts unchanged.
- Generated and tracked `idls/alignment_liquidity.json`. It matches the Anchor
  output byte-for-byte at 29,686 bytes, SHA-256
  `6afbee3bb5209f7621d141fa8664b6ea6b54e506e97bc134c1ee6b53dca454ad`.
- Added `scripts/verify-phase3-bootstrap-wsol.sh`. It reruns all Phase 2 gates,
  formatting, 34 program tests, 9 focused support tests, all-target
  compilation, strict workspace Clippy, the pinned Anchor build, exact IDL
  shape/byte checks, the seven-test declaration count, a fresh normal
  validator proof, and a separate finalized-program validator proof.
- The complete Phase 3 verifier exited `0` and printed
  `PHASE2_METEORA_WSOL_EVIDENCE_OK` and
  `PHASE3_BOOTSTRAP_WSOL_VERIFICATION_OK`. The final wrapper ELF is 685,920
  bytes, SHA-256
  `8c6f143b8b5e5e8e393d6100a70cd65f783aa6e88506b4993c1ba64681998a3b`.
- The normal runtime case printed `PHASE3_BOOTSTRAP_WSOL_OK`; the separate
  finalized-program case printed
  `PHASE3_IMMUTABLE_BOOTSTRAP_REJECTION_OK`. All temporary validator ports
  `32000`, `32200`, and `32400` were confirmed stopped after verification.
- Focused production architecture review found no unresolved Critical, High,
  or behavioral Medium finding. It also confirmed the two Low corrections:
  the wrapper executable and fresh WSOL vault now return their dedicated
  stable errors.

## In progress

- Commit the exact reviewed Phase 3 change set locally, rerun the canonical
  verifier on that exact commit, and then begin Phase 4.

## Remaining

- Remaining Phases 4–10: liveness hardening, the final seven-test suites
  against both fixtures, metrics and final canonical verification,
  clean-clone proof, CI, final review, and release/canary freeze.

## Current blocker

None. The former fixed-quote dependency is historical and does not apply to
canonical WSOL. No v3.0 product blocker has been observed.

## Last verified command

```text
printf 'running\n' > .codex-logs/v3-phase3-verifier.status; AGAVE_BIN_DIR="$PWD/.codex-logs/tools/agave-3.1.10/bin" ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor bash scripts/verify-phase3-bootstrap-wsol.sh > .codex-logs/v3-phase3-verifier.log 2>&1; phase3_verifier_code=$?; printf '%s\n' "$phase3_verifier_code" > .codex-logs/v3-phase3-verifier.status
```

The command ran inside `alignment-liquidity-v3:phase3-verifier`.

## Last verified result

Exit `0`. Every Phase 2 and Phase 3 gate passed. The script printed
`PHASE2_METEORA_WSOL_EVIDENCE_OK` and
`PHASE3_BOOTSTRAP_WSOL_VERIFICATION_OK`. The log is
`.codex-logs/v3-phase3-verifier.log`, SHA-256
`cdc822496903b04911379551c8e4e1a11df646d6973b38a6650e7c8f8a84079c`.
The status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

Final Phase 3 artifact and runtime results:

- Wrapper ELF: `target/deploy/alignment_liquidity.so`, 685,920 bytes,
  SHA-256
  `8c6f143b8b5e5e8e393d6100a70cd65f783aa6e88506b4993c1ba64681998a3b`.
- Generated and tracked IDL: 29,686 bytes each, SHA-256
  `6afbee3bb5209f7621d141fa8664b6ea6b54e506e97bc134c1ee6b53dca454ad`;
  `cmp` passed.
- Normal validator log:
  `.codex-logs/v3-phase3-runtime.MfhIuh/validator.log`, SHA-256
  `304c1c4663b507d30c84b7be89c987115c625a42acf8246c86d340a5733b43f4`.
- Separate finalized-program validator log:
  `.codex-logs/v3-phase3-immutable.n46JPs/validator.log`, SHA-256
  `6de545a37e0dbc3c69eb42ce3da540fe04cbab8867c8b4767bfa4a69ddca1ba5`.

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

Phase 3 bootstrap integration correction record:

- Exact command:
  `cargo +1.93.0 test --locked -p alignment-liquidity --lib
  features::config:: -- --nocapture`.
- Exit status: `101`.
- Preserved log:
  `.codex-logs/v3-phase3-bootstrap-integration-failure.log`, SHA-256
  `233dd42ce31abe3429e0d9027718159e485354d3966d83d1b308f1e3e4cda041`.
- Status file:
  `.codex-logs/v3-phase3-bootstrap-integration-failure.status`, SHA-256
  `39b8dc3fc8b44765c8e6f1adee04c5b465e555ab791cc42d0d9e810d5b64297c`.
- Classification: repository integration during the Config field rename.
- Narrow root cause: secure bootstrap renamed the stored Config field to
  `operational_authority` before the Launch account constraint was updated
  from its former field name.
- Correction: updated every privileged instruction account to the explicit
  operational-authority relationship.
- Smallest affected rerun: the same focused Config test; exit `0`.
- Complete Phase 3 verifier result: exit `0`.

Phase 3 Anchor-account syntax correction record:

- First exact test command:
  `cargo +1.93.0 check --locked -p alignment-liquidity-tests --all-targets`.
- Exit status: `101`.
- Classification: repository implementation.
- Narrow root cause: the first executable-account constraint used invalid
  Anchor attribute syntax, `executable @ AlignmentError::InvalidWrapperProgram`.
- Correction: express executable validation as a custom `constraint` with the
  same stable error.
- Smallest affected rerun: the same all-target check; exit `0`.
- The same parser error also caused the exact strict command
  `cargo +1.93.0 clippy --locked --workspace --all-targets -- -D warnings`
  to exit `101`; its identical corrected rerun exited `0`.
- No persistent logs were created for these two short parser diagnostics.
- Complete Phase 3 verifier result: exit `0`.

Phase 3 formatting correction record:

- Exact command: `cargo +1.93.0 fmt --all -- --check`.
- Exit status: `1`.
- Classification: repository implementation formatting.
- Narrow root cause: the dedicated WSOL-vault error mapping required only
  rustfmt layout changes.
- Correction: `cargo +1.93.0 fmt --all`.
- Smallest affected rerun: the same formatting check; exit `0`.
- No persistent failure log was created for this short formatting result.
- Complete Phase 3 verifier result: exit `0`.

Phase 3 Anchor PATH correction records:

- First exact command:
  `CARGO_NET_OFFLINE=true anchor build --ignore-keys`.
- Exit status: `127`.
- Classification: build environment.
- Narrow root cause: `anchor` was not present in the tmux window's `PATH`.
- Preserved log:
  `.codex-logs/v3-phase3-anchor-build.command-not-found.failure.log`,
  SHA-256
  `0d2525ad82c67b2eaec36dd0735f16bfaafb154c5b83122244417ab0dfd0ac7d`.
- Status SHA-256:
  `743c7850cccfba5e53a9002663ec1ddd1079315a98bdbfdde10e6044f56abefe`.
- Correction: use exact pinned executable
  `/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor`.
- Corrected build and final build both exited `0`; final build log
  `.codex-logs/v3-phase3-final-anchor-build.log`, SHA-256
  `c19e0a2402610346aeb15baced888cc9416bb44142bcde72fc67c53f23afc00e`.
- The focused authority-proof rebuild independently repeated the same
  unqualified command and exit `127` before using the exact pinned path. Its
  single build log was replaced by the successful rerun, SHA-256
  `15ea5e076531fad1ac2fe6f1bbc7760123dc7fb1a94de6f1a4e71dceaf1dce21`.
- Complete Phase 3 verifier result: exit `0`.

Phase 3 finalized-program fixture correction record:

- First fixture setup used `--upgradeable-program ... none`, followed by the
  standalone immutable-mode proof.
- Proof exit status: `1`.
- Preserved proof log:
  `.codex-logs/v3-phase3-immutable/proof.log`, SHA-256
  `fec421508799b6f7967fc930e1598dad4719f7c8a7067f6909f7baf6cbc17f7f`.
- Classification: validator/runtime fixture.
- Narrow root cause: Agave encoded the literal `none` argument as
  `Some(11111111111111111111111111111111)` rather than absent authority.
- Correction: start with a real local authority, fund it, and finalize the
  wrapper ProgramData before Config initialization.
- Corrected standalone proof exited `0` and printed
  `PHASE3_IMMUTABLE_BOOTSTRAP_REJECTION_OK`; log
  `.codex-logs/v3-phase3-immutable-corrected/proof.log`, SHA-256
  `75ff1709a485871f9ca1d8ddf2511fecc15a498e1e960430e847d65a7b698a01`.
- Finalization log SHA-256:
  `15b7c09f2c6cdd10a2fb1ba5f8554872668c412637431295a1134523027e6cc8`.

Phase 3 authority-proof placeholder correction record:

- Exact failed command:
  `ANCHOR_WALLET="$authority_runtime_dir/wallet.json"
  LOCAL_VALIDATOR_RPC_URL=http://127.0.0.1:33200 cargo +1.93.0 run --quiet
  --locked -p alignment-liquidity-tests --bin
  verify_phase3_bootstrap_wsol`.
- Exit status: `1`.
- Preserved log:
  `.codex-logs/v3-authority-runtime.gD3juB/verifier.log`, SHA-256
  `f287ac7a2be140dc35eeeb8d171e87e4186010dfa856bb83ed8a904ad792643f`.
- Classification: test assumption.
- Narrow root cause: the first add-and-lock authority proof reused writable
  source accounts in three typed account positions, so Anchor returned
  `ConstraintDuplicateMutableAccount` before the stored-authority constraint.
- Correction: create three distinct initialized token-account placeholders and
  include all relevant accounts in unchanged snapshots.
- Smallest fresh-ledger rerun exited `0`, printed both Meteora authority
  rejection labels and `PHASE3_BOOTSTRAP_WSOL_OK`; log
  `.codex-logs/v3-authority-runtime.gD3juB/verifier-rerun.log`, SHA-256
  `2cd4268a147af3cdb3474886504e0c9f92922ee2653571a9bdf0400a5a0b986e`.
- Complete Phase 3 verifier result: exit `0`.

Phase 3 canonical-verifier regex correction record:

- Exact command was the canonical Phase 3 command shown under
  `Last verified command`.
- Exit status: `2`.
- Preserved log:
  `.codex-logs/v3-phase3-verifier-regex.failure.log`, SHA-256
  `e0460eace4a9b3b94041501e8c19b64bd602ddf366afd16c39016b163040c126`.
- Status SHA-256:
  `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3`.
- Classification: verification-script implementation.
- Narrow root cause: the Launch authority source-shape regex contained double
  escaping inside single quotes and therefore returned no count.
- Correction: use the single regex escapes required for `key\(\)`.
- Smallest affected source-shape check and script syntax check exited `0`.

Phase 3 canonical-verifier authority-funding correction record:

- Exact command was the canonical Phase 3 command shown under
  `Last verified command`.
- Exit status: `1`.
- Preserved log:
  `.codex-logs/v3-phase3-verifier-immutable-funding.failure.log`, SHA-256
  `45d6940178c42d4e71d0f0f33e5838cb5fa01cd737de8ba823b5710b82966dfe`.
- Status SHA-256:
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
- Classification: validator/runtime fixture.
- Narrow root cause: the newly generated finalization authority had no local
  fee balance before the ProgramData finalization transaction.
- Correction: airdrop two SOL to that exact isolated authority after validator
  readiness and before finalization.
- Smallest setup check passed; the complete canonical verifier rerun exited
  `0` with both Phase 3 runtime markers.

## Current repository state

- Branch: `agent/meteora-wsol-production-closure-v3`
- HEAD: `efc61e25dcdb7167f53d40a80ccd1e8d1f8d5eb5`
- Remote: `https://github.com/gr777dt/alignment-liquidity.git`
- Public `main`: `4121271b4ba86f4e915a90da885f06494288a905`
- The Phase 1 and Phase 2 v3.0 commits are local and unpushed.
- The worktree contains only the reviewed Phase 3 implementation, generated
  IDL, focused proof, canonical Phase 3 verifier, and this status update.
- The complete Phase 3 verifier passed on this exact working tree.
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
- `programs/alignment-liquidity/src/core/{constants,mint,wsol}.rs`,
  `core/{errors,mod}.rs` — shared fixed-WSOL constants and exact mint/profile
  validation with appended stable errors.
- `programs/alignment-liquidity/src/features/config/{mod,bootstrap}.rs` —
  secure ProgramData bootstrap and explicit operational authority.
- `programs/alignment-liquidity/src/features/launch/mod.rs` — fixed-WSOL
  registration and stored base/quote profiles.
- `programs/alignment-liquidity/src/features/meteora/{accounts,fee,flow,mint,pda,validation}.rs`
  and `programs/alignment-liquidity/src/lib.rs` — privileged account
  relationships, fixed orientation, WSOL source/vault/sentinel validation, and
  boundary revalidation.
- `tests/src/support/{constants,instruction,mod,pda}.rs`,
  `tests/src/bin/verify_phase3_bootstrap_wsol.rs`, and
  `tests/src/meteora_integration.rs` — exact Phase 3 instruction builders,
  runtime proof, and compile adaptation while preserving seven broad tests.
- `idls/alignment_liquidity.json` — generated wrapper IDL.
- `scripts/verify-phase3-bootstrap-wsol.sh` — canonical Phase 3 verification.

No workflow or release file has changed through this Phase 3 checkpoint.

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

Phase 3 production code now validates the exact canonical WSOL mint account,
owner, 82-byte initialized legacy layout, zero supply, absent authorities,
nine decimals, fixed token program, canonical source ATA, vault, badge
sentinel, and stored legacy profile at every applicable registration and
Meteora flow boundary. Phase 4 adds the remaining native-token-account backing
and harmless unsynchronized-lamport-surplus behavior.

## Base-mint fixture profiles

The reusable baseline provides legacy SPL Token, permissionless Token-2022,
transfer-fee Token-2022, and badge-required Token-2022 paths. The committed
badge-required fixture mint and canonical Meteora badge regenerate
byte-for-byte. Two generator tests and seven focused fixture/PDA/WSOL support
tests pass. Phase 3 Launch registration captures and stores the validated base
profile. Full successful production-profile integration remains pending
Phase 5.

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

Phase 3 implementation review:

- Medium, resolved — the first Phase 3 runtime verifier did not cover the
  operational-authority constraint on both Meteora instruction shapes. It now
  supplies complete account lists for initialization and later add, uses a
  deterministic unrelated signer, requires the exact stored-authority error,
  and verifies 14 relevant account snapshots unchanged.
- Low, resolved — the first wrapper executable constraint used the generic
  Anchor executable result. It now uses the dedicated stable
  `InvalidWrapperProgram` result in both the account constraint and handler.
- Low, resolved — the first fresh quote-vault validation returned the generic
  Meteora-vault result. It now returns the dedicated stable
  `InvalidWsolVault` result.
- Medium, resolved — the fixed base-token-A/WSOL-token-B rule was enforced in
  production but lacked its required focused reversed-orientation test.
  `reversed_base_wsol_pool_orientation_is_rejected` now requires the exact
  `InvalidTokenOrientation` result. The focused command exited `0`; log
  `.codex-logs/v3-phase3-orientation-test.log`, SHA-256
  `88d1c9815f26128293962edef35ee4cf1330df370b8c82538aba46648bbbe6b9`.
- The focused runtime and orientation corrections passed. The integrated
  independent review found no remaining Critical, High, or Medium production
  finding. The complete post-correction verifier rerun exited `0`.

Phase 3 review-tooling correction record:

- Exact command:
  `rg -n '^#' STATUS.md && test "$(rg -c '^## ' STATUS.md)" -eq 24;
  printf 'status_heading_count_check=%s\n' "$?"`.
- Overall shell exit: `0` because the final `printf` succeeded; the printed
  heading-test status was `1`.
- Classification: read-only review assumption.
- Narrow root cause: the review used an incorrect expected count of 24; the
  mandated `STATUS.md` sequence has 23 `##` headings.
- Corrected command counted the headings into a variable and tested for 23;
  it printed `heading_count=23` and status `0`.
- No file changed and no persistent log was created.

## Open implementation risks

- Phase 3 is verified but not yet committed and reverified at an exact commit.
- WSOL native token-account backing and harmless unsynchronized-lamport-surplus
  acceptance remain Phase 4 work.
- Valid prefunded deterministic accounts are currently rejected when their
  lamport balance is positive.
- Existing vault coherence rejects harmless positive token surplus.
- The same seven final WSOL tests have not passed against both Meteora
  fixtures.
- Required metrics, the remaining Phase 4–10 canonical-verifier gates,
  clean-clone proof, CI, final review, and canary package do not exist.

## Exact next action

Receive the final integrated Phase 3 review, resolve any material finding,
commit the exact Phase 3 change set with the required identity, rerun
`scripts/verify-phase3-bootstrap-wsol.sh` on that exact commit, and then begin
Phase 4 liveness hardening.
