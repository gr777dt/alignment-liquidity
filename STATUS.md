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

Exact Phase 10 verification parent checkpoint:
`ad61c22bf7b832a1186a2c172cd5d83c00d14663`, tree
`efc8f1923d1edc4fbdfd449467768cf3e7364c14`, parent
`85ab081c03707b6d3d8d79d6fb97fdbef9a4472c`.

The commit and its Phase 10 ancestors use author and committer
`gr777dt <302641503+gr777dt@users.noreply.github.com>`. This checkpoint passed
the complete development verifier, a new complete fresh-clone verifier,
artifact comparison, final history/scope audit, and three independent release,
canary, and status/acceptance reviews. The current working tree changes only
`ACCEPTANCE.md` and `STATUS.md` to record the resulting `292/300` locally
supportable acceptance state. The commit containing this record is the intended
local release candidate and must receive the same complete development and
fresh-clone verification before local handoff. The remote branch remains at
Phase 9 commit `e52a9ed8308a76ae2acc46d81e4ebba967c73e94`; all Phase 10 work is
local and publication is not authorized. A Git commit cannot contain its own
hash, so the exact hash/tree of the commit containing this record are bound by
the post-commit verifier logs and local handoff report rather than asserted
inside this parent-checkpoint record.

## Phase

Phase 10 — freeze and handoff. Phase 9 is closed on exact published commit
`e52a9ed8308a76ae2acc46d81e4ebba967c73e94`: the separate review has no
unresolved Critical, High, Medium, or Low finding; complete development and
fresh clean-clone verification pass; and hosted run `30213925614`, job
`89824690052`, passed the sole canonical workflow on that exact commit.

The operator supplied the Phase 10 release/canary values. A fresh local-only
canary authority was generated, and the primary deployed-fixture canary passed
with an exact measured initialization rent debit of `22,606,080` lamports.
The release manifest, deterministic validator, local canary, complete
development verifier, complete fresh-clone verifier, artifact comparison,
history/scope audit, and independent reviews all pass through exact checkpoint
`ad61c22bf7b832a1186a2c172cd5d83c00d14663`.

The tracked checklist now records the locally supportable endpoint:
`292/300` completed and `8/300` unchecked. The eight open items require the
final candidate's hosted CI result and run ID, the final 22-field completion
report, complete Phase 10 closure, zero incomplete criteria, or the final
freeze declaration. The local release-candidate record and complete verifier
runs on that exact commit are in progress. The module is not yet frozen, and
no Phase 10 publication action is authorized.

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

For the future canonical WSOL vault, let `P` be its lamports immediately before
initialization and `R` the runtime-validated rent reserve for the initialized
165-byte native SPL Token account. Every canonical System-owned, zero-data,
non-executable future vault remains eligible at any `P`. The required initial
synchronized WSOL surplus is `max(P - R, 0)`. It is valid donated vault value,
not protocol liquidity, a protocol deposit, a tracked reserve, a source debit,
Launch cumulative WSOL deposited, or permanently locked liquidity. Later
operations must preserve it exactly and keep it separate from unsynchronized
lamport surplus.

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
- Committed the exact reviewed Phase 3 set locally as
  `047bd1e9dda1e78b31922d259282975d9eae039a`, subject
  `Secure bootstrap and specialize Meteora to WSOL`, with author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- Re-ran `scripts/verify-phase3-bootstrap-wsol.sh` on that exact clean commit
  with exit `0`; all Phase 2/3 gates, 34 program tests, 9 focused support
  tests, both isolated runtime cases, and both artifact byte checks passed.
- Added one shared creation-account eligibility check for every deterministic
  Meteora account created during initialization. Canonical System-owned,
  zero-data, non-executable accounts now remain eligible at every lamport
  balance, while wrong-owner, populated, and executable accounts fail. The
  focused proof exited `0`; log
  `.codex-logs/v3-phase4-creation-eligibility.log`, SHA-256
  `af9a840b0cd92ca9983ec6c47a11863784dbed425ab6ef28f8027d40611bedf6`.
- Added checked vault accounting for reserve plus protocol-fee liabilities,
  positive physical token surplus, deficits, arithmetic overflow, and exact
  surplus preservation. Six focused tests, formatting, and strict library
  Clippy exited `0`; log
  `.codex-logs/v3-phase4-vault-accounting.log`, SHA-256
  `6f3c97131b22d59af11a2b3d650e2b1076d5b89fb4d50451feb67bb59fc24cdc`.
- Added a shared native-WSOL account validator for exact legacy layout,
  initialized WSOL identity, expected authority and runtime reserve, checked
  synchronized backing, and positive unsynchronized lamport surplus. The
  complete program library suite passed `41/41`, and strict library Clippy
  exited `0`.
- Wired the native-WSOL validator through every initialization and later-add
  source/vault boundary using the runtime rent reserve. Debit snapshots now use
  only synchronized WSOL and require source lamport surplus to remain exact.
  The later-add flow captures reserve-plus-protocol-fee token surplus before
  the first CPI and requires it to remain exact before locking and after the
  final reload; WSOL-vault lamport surplus is also preserved.
- Removed the alternate generic quote-source validation path. Base and WSOL
  sources now use separate narrow APIs, so every production WSOL source check
  includes native-account validation.
- Added shared integration support for checked raw legacy/Token-2022
  transfers, WSOL funding plus synchronization, and unsynchronized lamport
  donation. Test-library compilation and strict Clippy exited `0`; log
  `.codex-logs/v3-phase4-token-support-rerun3.log`, SHA-256
  `2226d4e84eb0d9c00f4acc60580be84d26689700777c381a59c0f45967820c7b`.
- Regenerated the wrapper IDL with stable errors `6081` `VaultDeficit` and
  `6082` `VaultSurplusChanged`. The tracked/generated IDLs are byte-identical
  at 29,969 bytes, SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
  The post-review Phase 4 Anchor build exited `0`; its 698,216-byte ELF has
  SHA-256
  `3e4bfb4d049e5ed5533e8097c22937b2531c869f5d5b9c6dfd1f7bcb61c3e35d`.
- Revised Broad Test 1 to place six ordinary one-lamport System transfers
  immediately before the normal wrapper initialization in the same
  transaction. The test first proves all six deterministic addresses are
  absent; the wrapper then proves System ownership, empty data, and
  non-executable state at its instruction boundary. The pinned Agave `3.1.10`
  run passed, all six accounts reached their exact final owners and lengths,
  actual rent debit was lower by exactly six lamports, the position was fully
  locked, and the Launch became Active.
- Broad Test 1 now also fixes the exact deterministic initial debits at
  `1,010,000` raw transfer-fee base units and `1,000,000` raw WSOL units, and
  validates the exact Pool, Position, position-mint, NFT-account, base-vault,
  and WSOL-vault layouts.
- Revised Broad Test 3 to transfer `7,777` raw base units and `8,888` raw WSOL
  units from unrelated donors into the two vaults, add `333` unsynchronized
  lamports to the WSOL source and `444` to the WSOL vault, and prove all four
  surplus values remain exact across later add-and-lock. The later source
  debits are exactly `10,000` raw units on each side, one canonical position
  remains, and the full liquidity delta is permanently locked.
- Added `scripts/verify-phase4-liveness.sh`. It rejects an inherited
  `RUSTUP_TOOLCHAIN`, reuses all Phase 2/3 gates, builds the wrapper, verifies
  the exact two selected broad-test declarations, starts a fresh source
  fixture, runs Broad Tests 1 and 3, stops only its validator, hashes the
  resulting artifacts, and checks the diff.
- The final post-review Phase 4 verifier exited `0` and printed
  `PHASE4_LIVENESS_IMPLEMENTED_GATES_OK`. It passed all `46` program library
  tests, all `9` focused support tests, strict workspace Clippy, both Phase 3
  runtime cases, wrapper ELF/IDL byte checks, and Broad Tests 1 and 3. Log
  `.codex-logs/v3-phase4-verifier-post-review.log`, SHA-256
  `6c0fc6d29f4dcca3f1826293a39c49c9a41c56be374b2a82cdebaabd85261140`.
  All validator ports were free afterward.
- Added the deterministic local result required for the remaining
  WSOL-vault-prefund compatibility conclusion. A fresh source-fixture run used
  a `2,039,281`-lamport WSOL-vault prefund, exactly one lamport above the
  measured native reserve. The wrapper returned exact error `6062`
  `MeteoraPostconditionFailed`; all 14 captured accounts were unchanged, the
  Launch remained Uninitialized, and all six future creation accounts remained
  absent after rollback. The temporary test-only source was then restored to
  its verified SHA-256
  `27d5d54608809f30e730c1b0a85909a2d2bf8d90f34bfc47c03710aefc144e98`.
- Received explicit authorization to choose Option 1: accept every eligible
  future WSOL-vault prefund, derive expected initial synchronized surplus as
  `max(P - R, 0)`, require the exact observed result, exclude it from protocol
  deposits/liquidity/accounting, and preserve it across every later addition.
- Amended only the directly affected frozen language in `SPEC.md` and
  `ACCEPTANCE.md`. The acceptance total remains 300 and the broad-test count
  remains exactly seven. The initialization-specific user-directed
  reserve-minus-protocol-fee calculation is scoped to initialization; the
  existing later-operation reserve-plus-protocol-fee liability rule remains
  unchanged.
- Ran the existing document proof after the Option 1 amendment. It exited `0`,
  retained exact `300/0/300` acceptance counts, retained exactly seven broad
  tests, preserved the required status-heading sequence and constants, and
  passed `git diff --check`.
- Added the initialization-only accounting helper. It snapshots the future
  WSOL-vault lamports, derives `max(P - R, 0)`, keeps initial base surplus at
  zero, uses the directed checked reserve-minus-protocol-fee WSOL calculation,
  and requires the exact expected physical surplus both before and after the
  permanent lock. The later reserve-plus-protocol-fee accounting is unchanged,
  and cumulative WSOL remains the measured source-account debit.
- The focused fee command
  `cargo +1.93.0 test --locked -p alignment-liquidity --lib
  features::meteora::fee::tests:: -- --nocapture` exited `0` with `8/8`
  passing tests. It covers all five `P`/`R` boundaries, checked initial
  physical/tracked/surplus accounting, deficits, arithmetic failure, and the
  retained later-operation liability rule. Log
  `.codex-logs/v3-phase4-option1-fee-tests.log`, SHA-256
  `48b6b8a9e0c99161f0adde534ed7ce65926a3f2387a2b084579511da0d6eafb2`.
- Reworked Broad Test 1 as five compact initialization subcases using
  `P = 0`, `P = 1`, `P = R`, `P = R + 1`, and
  `P = R + 777,777`, while retaining exactly seven broad test functions.
  Every case retains the permissionless transfer-fee base profile and the
  five other one-lamport creation-account prefunds. The test crate's locked
  library-test compilation exited `0`; log
  `.codex-logs/v3-phase4-option1-integration-compile.log`, SHA-256
  `563a2c794ae1eb6db150a4f68d3c3c57fe1e81251c888f8efd4d448fe60a333b`.
- Rebuilt the wrapper with the pinned Anchor CLI using
  `anchor build --ignore-keys`; exit `0`. The new 699,288-byte ELF has
  SHA-256
  `bd791f56ab4326be0b27c3f518e3c17f9f54ce8dbb501a932b2d7dd713d23a2e`.
  The public interface is unchanged: generated and tracked 29,969-byte IDLs
  remain byte-identical at SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
  Build log `.codex-logs/v3-phase4-option1-anchor-build.log`, SHA-256
  `bb469703e5b5e5a2e033d5290704809b6a8fd2f5039c40c525095ac5b8d8cc78`.
- The first complete Option 1 verifier run reached Broad Test 1, and all five
  runtime cases succeeded with exact observed surpluses `0`, `0`, `0`, `1`,
  and `777,777`. The verifier then exited `1` because its result-line check
  required a start-of-line marker while the Rust test runner prefixes the
  first marker with the test name. The output check now matches the marker
  anywhere on its line. The smallest syntax-and-five-result check exited `0`.
- The corrected complete Phase 4 verifier exited `0`. It passed `48/48`
  program library tests, `9/9` focused support tests, formatting, locked
  metadata/check/build, strict workspace Clippy, every Phase 2/3 gate, the
  byte-identical IDL check, Broad Test 1 with all five Option 1 runtime cases,
  and Broad Test 3 with later token/native-surplus preservation. It printed
  `PHASE2_METEORA_WSOL_EVIDENCE_OK`,
  `PHASE3_BOOTSTRAP_WSOL_VERIFICATION_OK`, and
  `PHASE4_LIVENESS_IMPLEMENTED_GATES_OK`. Main log
  `.codex-logs/v3-phase4-option1-verifier.log`, SHA-256
  `ac84bac1cd61f1b6eb8595de194e8049cabf6428185e4aae1ad35ebf6c2d6e35`.
- Two independent read-only Option 1 reviews found no unresolved Critical,
  High, Medium, or Low finding. The production review confirmed the exact
  `P` snapshot, runtime `R`, initialization-only checked arithmetic, zero base
  surplus, two initialization result checks, later surplus preservation, and
  source-debit-only cumulative accounting. The test/verifier review confirmed
  all five runtime boundaries, exact rent and vault measurements, retained
  Broad Test 3 preservation, exactly seven broad declarations, strict marker
  counting, and validator cleanup. Both reviews ran read-only syntax/diff
  checks successfully and changed no file.
- The final post-review complete Phase 4 verifier exited `0`. It again passed
  `48/48` program tests, `9/9` focused support tests, every Phase 2/3 gate,
  formatting, locked build/check, strict Clippy, IDL equality, all five Broad
  Test 1 boundary cases, and Broad Test 3. Main log
  `.codex-logs/v3-phase4-option1-final-verifier.log`, SHA-256
  `78202678f5b2da6331cfa3edda9c92dbc14bbe1f410026ec932a9636dcd0785e`;
  status `0`, status SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`;
  validator log
  `.codex-logs/v3-phase4-runtime.G9YFTW/validator.log`, SHA-256
  `923a2d6473068d940080d565679db6c43d64735040117a1ffd99875758c6bd51`;
  Broad Test 1 log
  `.codex-logs/v3-phase4-runtime.G9YFTW/broad-test-1.log`, SHA-256
  `66f27d66f1ba6648b729e561f1b42a3847cd13a6f95f00b01b75f7c0bfafe106`.
- Committed the reviewed Phase 4 closure as
  `2f539ddd95583a172029036846800293d1561bc6` with author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The seven intended
  files were staged explicitly, the staged diff check passed, the commit
  created successfully, and the worktree was clean immediately afterward.
  No branch or commit was pushed.
- Completed the read-only Phase 5 suite and runner maps. Broad Tests 1 and 3
  were already canonical-WSOL cases; Tests 2 and 4–7 required conversion.
  The runner map confirmed that a fresh source-fixture validator must also
  load the two committed badge-required fixture accounts and use a separately
  selectable RPC URL.
- Converted all seven broad functions to the canonical-WSOL product while
  retaining the four required base profiles: permissionless Token-2022 in
  Broad Test 1, legacy SPL Token in Broad Tests 2/3/6/7, badge-required
  Token-2022 in Broad Test 4, and transfer-fee Token-2022 in Broad Test 5.
  Test 2 now covers fixed quote identity, base/quote orientation, duplicate
  initialization, and a separately initialized canonical-pool collision.
  Test 4 covers every frozen canonical substitution. Tests 5–7 now use native
  WSOL for rollback, swap/post-swap add, and permanent-lock state evidence.
- Added `scripts/verify-phase5-source-suite.sh`. It reuses the complete Phase 4
  gates, builds the wrapper, validates the pinned source fixture and badge
  hashes, starts a fresh Agave validator on the Phase 5 port range, loads the
  source-built Meteora fixture and badge accounts, runs the seven exact test
  names serially with individual logs/statuses, hashes the evidence, and
  cleans up the validator.
- Ran formatting, script syntax, diff, and locked integration-library compile
  checks after the Phase 5 implementation. They exited `0`; the integration
  test binary compiled successfully without executing a broad test.
- Completed the first seven-test source-fixture pass after correcting the
  Test 4 alternate-mint decimals. All seven exact broad tests exited `0`
  serially against one fresh source-built Meteora fixture. This is retained as
  pre-review evidence; two review findings require a narrow test assertion and
  verifier-evidence correction before the clean Phase 5 closure run.
- Added the review corrections. Broad Test 5 now proves the exact `1,010,000`
  transfer-fee-inclusive base source debit, `1,000,000` tracked/physical base
  vault amount, zero protocol A fee, matching Launch cumulative deposits,
  exact WSOL debit/reserve, and unchanged native source surplus. The Phase 5
  verifier now requires the exact unique seven-name set, one named passing
  execution per filter, a tracked verifier file, `git diff HEAD --check`,
  immediate runtime-directory output, and available runtime log/status hashes
  on every exit. It also requires a clean tracked worktree both before and
  after the closure run.
- The post-correction formatting check, script syntax check, HEAD diff check,
  and exact seven-declaration check exited `0` and printed
  `PHASE5_REVIEW_CORRECTION_STATIC_OK`. No persistent log was created.
- The combined post-review formatting, verifier syntax, locked integration
  compile, document proof, acceptance-count, exact-seven-test, heading-order,
  and HEAD diff checks exited `0` and printed
  `PHASE5_REVIEW_STATIC_AND_COMPILE_OK`. Log
  `.codex-logs/v3-phase5-review-static.log` has SHA-256
  `a327804a711b5f13e7011ea9af16b91919e1263302f0a862bf21661f28554f8c`;
  its status contains `0`, SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The final verifier syntax, HEAD diff, and exact-seven declaration check after
  adding the clean-worktree assertions exited `0` and printed
  `PHASE5_RUNNER_FINAL_STATIC_OK`. No persistent log was created.
- Staged exactly `STATUS.md`, the four-line pool-collision log addition,
  `scripts/verify-phase5-source-suite.sh`, and the broad integration harness.
  The staged diff check exited `0`; the staged summary contains four files,
  `1,229` insertions, and `143` deletions with no unrelated path.
- Committed the reviewed Phase 5 closure locally as
  `0dbd80411efb766889cfb6ef4463522dfde1d1c8`, tree
  `7c5490c59bb48ec02caddba0126a0b475a07bf41`, message
  `Complete Phase 5 source fixture suite`, with author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The commit command
  exited `0`; log `.codex-logs/v3-phase5-commit.log` has SHA-256
  `9ab6e7a6ebd535dfc1654da0ea6bd4cc36a1c96154f369ca7f4128381da0df77`
  and its status SHA-256 is
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Ran the complete Phase 5 verifier from that exact clean commit. The complete
  Phase 4 prerequisite and all seven exact source-fixture broad tests passed,
  every named test and one-pass result was proved, every evidence artifact was
  hashed, and both clean-worktree checks passed. The exact closure evidence is
  recorded under `Last verified result`.
- Reconciled the complete committed Phase 6 fixture evidence without a network
  request. The finalized request/response, decoded metadata, program-show
  cross-check, second fixture, source fixture, and IDL all matched their
  pinned sizes and SHA-256 values. The check independently confirmed capture
  slot `435283743`, deployment slot `428936648`, ProgramData
  `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH`, upgrade authority
  `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd`, first differing byte `41`,
  and size delta `650,632`. It exited `0`; log
  `.codex-logs/v3-phase6-fixture-reconciliation.log` has SHA-256
  `9366ad02fca137eb700d3d0a91df256ed185d388bdd9b20fe19b044b9e64e655`
  and its status SHA-256 is
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Added an allowlisted `source|deployed` fixture profile to the verified Phase
  5 runner. Each profile fixes its path, size, SHA-256, evidence marker,
  runtime prefix, and disjoint port range; every other value exits nonzero.
  Added executable `scripts/verify-phase6-deployed-suite.sh`, which validates
  the complete capture metadata and source/second-fixture relationship, runs
  the source profile first, then runs the same seven functions through the
  second profile with a new ledger. The integration harness remains unchanged
  at SHA-256
  `347acf17697521c79cc6a35a340b61daffd6cfbdf91267f45b28eb964ee7539e`.
- Both runner syntax checks, the HEAD diff check, exact-seven count, and
  unchanged-harness hash check exited `0` and printed
  `PHASE6_RUNNER_STATIC_OK`. No persistent log was created.
- Added a bounded post-cleanup port-release check to both fixture profiles,
  including the failure-cleanup path while preserving the original result.
  Both runner syntax checks, the HEAD diff check, and unchanged-harness check
  exited `0` and printed `PHASE6_PORT_RELEASE_STATIC_OK`. No persistent log
  was created.
- The exact embedded Phase 6 metadata-check source compiled as Python, both
  runner syntax checks passed, and the HEAD diff check exited `0`; the command
  printed `PHASE6_EMBEDDED_CHECK_SYNTAX_OK`. `shellcheck` is not installed in
  the frozen local tool environment, so no ShellCheck result is claimed. No
  persistent log was created.
- The combined Phase 6 runner syntax, document proof, `300/0/300` acceptance
  count, exact-seven count, 23-heading order, unchanged-harness hash, and HEAD
  diff checks exited `0` and printed `PHASE6_PRECOMMIT_STATIC_OK`. Log
  `.codex-logs/v3-phase6-precommit-static.log` has SHA-256
  `fa0a565c15f32f3de5d9bf166e08f92164858116c41fe43c4b3468d92b83de04`;
  its status SHA-256 is
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The fixed-profile rejection check supplied
  `METEORA_FIXTURE_PROFILE=unknown`; the runner returned expected exit `2`
  before any build or runtime action and printed the exact unsupported-profile
  message. The enclosing assertion exited `0`. Log
  `.codex-logs/v3-phase6-profile-rejection.log` has SHA-256
  `8f303213f54a781f566d188789017f59977dcf2ae99b0f6f1187fb3b62cf1eab`;
  the captured child status SHA-256 is
  `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3`.
- The smallest second-fixture behavior check ran unchanged Broad Test 1 on a
  fresh validator and exited `0`. All five Option 1 rows passed with exact
  observed surpluses `0`, `0`, `0`, `1`, and `777,777`; the test reported
  `1 passed; 0 failed; 0 ignored` in `15.85s` and printed
  `PHASE6_TEST1_DEPLOYED_FIXTURE_OK`. Outer log/status SHA-256 values are
  `62626be8c91b0e034a2de12eb689e062202041bbad3991e807757f9d5711483b`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime directory `.codex-logs/v3-phase6-test1-review.lATPBn` contains
  validator/test/status SHA-256 values
  `4ff2426f3570a0e38b58b752b0527436b3b62fd2985e3ffdf501db72968158d0`,
  `3e76bfb815a591dd085c44b64f5d5ba0910727c5ed8dc126259745d48c752de0`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The focused raw-response extraction check decoded both captured accounts,
  reproduced exact raw program/program-data SHA-256 values
  `d89bd2858dbb1cb6a191743f008b38d58d43247b77c2a3705694aef3c0aada66`
  /
  `799087473df1cc71fb95ae0eee3086deaed94264f8732c9cf479fc5af65fc2b1`,
  removed the pinned 45-byte metadata prefix, and reproduced the exact
  2,174,352-byte second fixture at SHA-256
  `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb`.
  It exited `0` and printed `PHASE6_RESPONSE_EXTRACTION_OK`; log
  `.codex-logs/v3-phase6-response-extraction.log` has SHA-256
  `6d370b808c11458d57e9e110587ba47105f9aad21322c7df7f0ccd7cb4ce9c49`
  and its status SHA-256 is
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The exact command for the retained focused second-fixture Broad Test 1
  result was:

  ```text
  bash .codex-logs/run-v3-phase6-test1-review.sh > .codex-logs/v3-phase6-test1-review.log 2>&1; phase6_review_code=$?; printf '%s\n' "$phase6_review_code" > .codex-logs/v3-phase6-test1-review.status
  ```

  It exited `0`. The helper SHA-256 is
  `51a3b9ac69034d148788aed48f4742c9654285b3380b8fdbf34df08088a4deae`;
  the exact outer, runtime, and status hashes are recorded above.
- The exact final fixed-profile selection check was:

  ```text
  set +e
  env -u RUSTUP_TOOLCHAIN AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor METEORA_FIXTURE_PROFILE=unknown bash scripts/verify-phase5-source-suite.sh > .codex-logs/v3-phase6-profile-rejection-final.log 2>&1
  phase6_profile_code=$?
  set -e
  printf '%s\n' "$phase6_profile_code" > .codex-logs/v3-phase6-profile-rejection-final.status
  test "$phase6_profile_code" -eq 2
  test "$(rg -c '^unsupported METEORA_FIXTURE_PROFILE: unknown$' .codex-logs/v3-phase6-profile-rejection-final.log)" -eq 1
  ```

  The enclosing assertion exited `0`; the expected child result was `2`.
  The final log and status SHA-256 values are
  `8f303213f54a781f566d188789017f59977dcf2ae99b0f6f1187fb3b62cf1eab`
  /
  `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3`.
- The preliminary fixture reconciliation, raw-response extraction, runner
  syntax, document proof, exact `300/0/300` count, exact-seven count,
  unchanged-harness check, and HEAD diff check were repeated together with
  this exact command:

  ```text
  bash .codex-logs/run-v3-phase6-precommit-evidence.sh > .codex-logs/v3-phase6-precommit-evidence.log 2>&1
  phase6_precommit_rerun_code=$?
  printf '%s\n' "$phase6_precommit_rerun_code" > .codex-logs/v3-phase6-precommit-evidence.status
  ```

  The corrected command exited `0` and printed
  `PHASE6_PRECOMMIT_METADATA_OK`, `PHASE6_PRECOMMIT_EXTRACTION_OK`, and
  `PHASE6_PRECOMMIT_EVIDENCE_OK`. The helper, log, and status SHA-256 values
  are
  `b77501fe769a26745cea4e501a2a14d49fd4af7c8e5dcba7e1dad47ca23f23fa`,
  `004ff8eaa8166ea71d0622853196db678ec944e7a59b9549ae22aa8ffe14211b`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  This exact check supersedes the earlier standalone preliminary fixture and
  extraction commands. The tracked final Phase 6 runner repeats the same
  assertions from a clean commit.
- Current precommit runner SHA-256 values are
  `2832e15051036d3ebb06aacf23e64e3493e90862fbeed0118b671fb7731411d1`
  for `scripts/verify-phase5-source-suite.sh` and
  `ff3d0983464ed75ed520397f5fcdf94828522e41ad1deaafa55beb18e53be325`
  for `scripts/verify-phase6-deployed-suite.sh`.
- Staged exactly `STATUS.md`,
  `scripts/verify-phase5-source-suite.sh`, and
  `scripts/verify-phase6-deployed-suite.sh` with:

  ```text
  git add -- STATUS.md scripts/verify-phase5-source-suite.sh scripts/verify-phase6-deployed-suite.sh
  ```

  The cached diff check, exact-name check, three-file count, executable new
  runner mode, and staged summary all passed. The staged summary was `677`
  insertions and `85` deletions. Log
  `.codex-logs/v3-phase6-staging.log` has SHA-256
  `d49f33631a7e8d9b0cc4d844b83e92846148fb62fad01c144136d5460b48c266`;
  its status contains `0`, SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Created the initial Phase 6 candidate commit
  `675eaed2fa236454dc0b01513a93918d34c33667`, tree
  `74554d7b23d722084d7eae17c26aab1f20aff4a6`, message
  `Complete Phase 6 dual fixture suite`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The commit command
  exited `0`; log `.codex-logs/v3-phase6-commit.log` has SHA-256
  `44733319b83f74156451c7dcfed688500e062654b98b9b451f84fe364cb4d6f3`;
  its status SHA-256 is
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The first complete clean-commit Phase 6 command was:

  ```text
  env -u RUSTUP_TOOLCHAIN AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor bash scripts/verify-phase6-deployed-suite.sh > .codex-logs/v3-phase6-dual-suite.log 2>&1
  ```

  It exited `1` only after the complete prerequisite and all seven
  source-fixture tests passed. Preserved outer log
  `.codex-logs/v3-phase6-dual-suite.failure-source-port-release.log` has
  SHA-256
  `4f5c7dcfd855533078fd625cbcd771728b5fa6d08104f121c88374fe58794d47`;
  status path
  `.codex-logs/v3-phase6-dual-suite.failure-source-port-release.status` has
  SHA-256
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Source runtime directory `.codex-logs/v3-phase5-source.rOYGLf` has validator
  SHA-256
  `547cdc0927b295314890f316bb618b86c4329f40f1354b9082346359fda6426d`.
  The seven source test-log SHA-256 values, in order, are
  `f8cfd9965b6a1af99359175f2747c92dfbd7f6ffcf7c9cc072da0e8e753ec29a`,
  `d2f945ae74d2672ff689f4f231c0b959abf9ebe667f29e36df1cd5c5fda82ea7`,
  `f96724b893ce3fb357cc0ad506bbe0578c7705640c77d89d40c8272a016eea6a`,
  `fe1c784f6b589a2a995350bb1660c372e543d1a923ab2b58562b192162c3740d`,
  `0d470905782fec74d5d70094a9a2067919607249bb5a0a97cacee7e2ee8ed5b7`,
  `482eb0983c346542c987cbfda9b56bb57f0a3ef4b3baab514f7887f10842511e`,
  and
  `73522fbde7bf8b74f0f976f1919d462d720f95313e03043778e191ca957513ae`.
  Every test status contains `0` at SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`;
  durations were `16`, `13`, `11`, `7`, `4`, `7`, and `4` seconds.
- Increased only the profile runner's port-release polling limit from `40` to
  `240` quarter-second attempts, retaining early success and the exact final
  port check. The reviewed Phase 6 commit was amended to
  `6fa5781c77a91af5013b4d14dff10315888ccb1a`, tree
  `d18e0f013e9c486777a84a199c54251bdd5b0b06`, with exact author and
  committer `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
  The amend log `.codex-logs/v3-phase6-amend.log` has SHA-256
  `1055358fce881744c406f325b77839d47f2b3b7eede483ae094728cbeea14ab6`;
  its status contains `0`, SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Ran the complete dual-fixture verifier from that exact clean commit:

  ```text
  env -u RUSTUP_TOOLCHAIN AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor bash scripts/verify-phase6-deployed-suite.sh > .codex-logs/v3-phase6-dual-suite.log 2>&1
  ```

  It exited `0`. The outer log
  `.codex-logs/v3-phase6-dual-suite.log` has SHA-256
  `5d4bbf95236e427ffd3ff6e76ea5847c0a79ce8715bb7994204626d5cfbcd2d9`;
  the status contains `0`, SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  The run helper SHA-256 is
  `d8b4f117e45726505a3ab0c8bd62bc5590035ff54a7d3b7dc759f80c417d1d2c`.
  The final output contains
  `PHASE5_SOURCE_PORTS_RELEASED_OK`,
  `PHASE5_SOURCE_SEVEN_TEST_SUITE_OK`,
  `PHASE6_DEPLOYED_PORTS_RELEASED_OK`,
  `PHASE6_DEPLOYED_SEVEN_TEST_SUITE_OK`, and
  `PHASE6_DUAL_FIXTURE_SEVEN_TEST_SUITE_OK`.
- The successful source-profile runtime is
  `.codex-logs/v3-phase5-source.QltNK6`; its validator log SHA-256 is
  `a46dd7582724d5458102366d7ca1879583c87da228f072fe754811cf7ac2d4c1`.
  Ordered test-log SHA-256 values are
  `4545e8c09e3f7f84030a99f5de2da2ac8bf7eb5be4a8e6258239ad93aaf7010a`,
  `bd02fbf43c58629ecd37a887d5d50101bdb41b0a4a17b5dca61a9238a951c7e3`,
  `a6f31c51d875ebec72e8312585fe81dd3e69ce7cacfe8a83df7d7fdd585dba21`,
  `a7853db21ea7484912a6f51707f738af8c5c6072298ff52abbee93ae21483ccc`,
  `644c63234551a085a2f4e83630f9812fdca054c4ae46cc8480a21ef6f798c19f`,
  `735aec451aeb1dbae9cc153da6a6c5623cc4ca8c42cbb17fdcab2877caf4d9ea`,
  and
  `bfcd467cccb43f777735fcb18532eca13c89ca786a6ce2ce1fd74bc8afc7e404`.
  Durations were `16`, `14`, `9`, `7`, `5`, `8`, and `4` seconds.
- The successful second-profile runtime is
  `.codex-logs/v3-phase6-deployed.TWYsgH`; its validator log SHA-256 is
  `f5f353835a504b47b69e6ebafeb93a1dfedd7e72a1b08499d670137799f264aa`.
  Ordered test-log SHA-256 values are
  `a9fc41844331ecf9cd94b493a4d379e0171a729cad7f7d2595fc39024009f56c`,
  `d6f0ca2f40bf81639daba1eb671a3e982ed0766ff0cbd2cd1767128b01a83080`,
  `bce1e0002fd09f45ed363d3324ce39975042b6e224cda0402646823e5271f81d`,
  `e01026156a1ecf60037de58de7541b140f157401057c679a7771bc0bc6d621ad`,
  `0d470905782fec74d5d70094a9a2067919607249bb5a0a97cacee7e2ee8ed5b7`,
  `482eb0983c346542c987cbfda9b56bb57f0a3ef4b3baab514f7887f10842511e`,
  and
  `73522fbde7bf8b74f0f976f1919d462d720f95313e03043778e191ca957513ae`.
  Durations were `16`, `14`, `10`, `8`, `4`, `7`, and `5` seconds. Every
  source- and second-profile test status contains `0` at SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Broad Test 1 produced the same five exact synchronized-surplus results
  `0`, `0`, `0`, `1`, and `777,777` against both fixtures. Broad Test 7
  produced the same canonical pool
  `ACHKztAkNBhKzMsjvWZ2xHAA7MXvAGmwzFVzFQmQ3cDy`, position
  `FUK1atExXHcQZUHey48drLH6rFr1gkQXQq7TcGKBaj6`, and permanently locked
  liquidity `18444899399302180660838400` against both fixtures.
- The successful run reconfirmed source fixture SHA-256
  `b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63`,
  second fixture SHA-256
  `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb`,
  capture slot `435283743`, deployment slot `428936648`, ProgramData
  `AUh8bm2XsMfex3KjYGcM3G4uBqUNSDw6HEhWaWMYnyPH`, upgrade authority
  `JADaUV8kvDpDbJr55wxXJHVaBS3VCj8thZZHjfeuCVLd`, integration harness
  SHA-256
  `347acf17697521c79cc6a35a340b61daffd6cfbdf91267f45b28eb964ee7539e`,
  wrapper ELF SHA-256
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`,
  and wrapper IDL SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
- The post-closure complete port check exited `0` with an empty failure list.
  Helper `.codex-logs/run-v3-phase6-post-closure-ports.sh` has SHA-256
  `0fcb39680deab16f0e35371ea672b75d6cf8b3ae18cdb64e227a983fa1446442`;
  log `.codex-logs/v3-phase6-post-closure-ports.log` has SHA-256
  `250f7d5ab1899b5b8c67375930c5aa08064b7bbcf1fcfb8c1fd69f73daf0da6d`;
  status SHA-256 is
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The final closure-evidence command
  `bash .codex-logs/run-v3-phase6-closure-evidence.sh >
  .codex-logs/v3-phase6-closure-evidence.log 2>&1` exited `0` and printed
  `PHASE6_CLEAN_DUAL_FIXTURE_EVIDENCE_OK`. The helper, log, and status
  SHA-256 values are
  `6e36bd4c68f1ea75c0185f976828ea9b5a8c85abd389fd240f0292758ed317ba`,
  `1f84fb7e04066812f04263aecc468fdf4ae0c5b29e12821230347645097d24c4`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  It independently proved the exact clean commit/tree/identity, all 14 named
  test results, five Broad Test 1 rows per fixture, both Broad Test 7 markers,
  fixture and harness hashes, and a clean tracked worktree.
- The final independent Phase 6 runner, evidence, and port-correction reviews
  report zero unresolved Critical, High, Medium, or Low finding. Phase 6 is
  closed; no production or integration-harness change was required.
- The Phase 7 transition document command
  `bash .codex-logs/run-v3-phase1-docs.sh >
  .codex-logs/v3-phase7-transition-docs.log 2>&1` exited `0`. It reconfirmed
  the branch, exact `300/0/300` checklist counts, exactly seven broad tests,
  v3.0 titles and source hierarchy, WSOL constants, the required 23 status
  headings, and a clean diff check. The log SHA-256 is
  `b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`.
- Added a test-only transaction metric recorder at the shared send boundary.
  It records confirmed compute consumption, requested compute limit,
  serialized transaction size, static account count, signer count, writable
  count, instruction count, confirmed slot, signature, program ID, scenario,
  subject, and fixture profile. It rejects less than 10% compute headroom or
  less than 5% transaction-size headroom against the 1,232-byte packet limit.
  Normal test execution remains unchanged unless
  `ALIGNMENT_PHASE7_METRICS=1`.
- Mapped the seven required Phase 7 records to one secure Config bootstrap,
  two Broad Test 1 initialization cases, two Broad Test 3 later-add cases,
  one Broad Test 4 badge-required initialization, and one Broad Test 6
  post-swap add. The measured prefunded initialization uses the successful
  `P = R + 777,777` Option 1 row. Exactly seven broad test functions remain.
- The focused transaction-shape command
  `cargo +1.93.0 test --locked -p alignment-liquidity-tests --lib
  support::transaction::tests:: -- --nocapture` exited `0` with `2/2`
  passing tests. It covers short-vector length boundaries and exact headroom
  basis-point arithmetic. Log
  `.codex-logs/v3-phase7-transaction-metric-unit.log`, SHA-256
  `facbc50f32a3397cbdef0017bdefa107ff29e075b693e391d36f073b7180cae7`.
- Refactored verification entry points so
  `scripts/verify-meteora-wsol.sh` is the outer canonical final verifier and
  the retained Phase 2 evidence body is
  `scripts/verify-phase2-evidence.sh`. Phase 3 and the fixture-suite runners
  expose narrow skip variables only for ordered invocation by the canonical
  verifier. The final verifier adds pinned-tool, locked-metadata,
  workspace-build, strict-Clippy, placeholder, exact-metric, cross-profile
  shape-parity, and final clean-tree gates.
- The initial Phase 7 static split check confirmed shell syntax, formatting,
  and `git diff --check` with exit `0`. The initial draft SHA-256 values were
  `fed87aa7d72e16605154382a191142ae1d87122b2733efd2ea4077efe651abfc`
  for the canonical verifier,
  `4d3fd890a182069b1eb40ef25d8b9e2495294f4904e748b5e0b33b2491c56e0a`
  for the internal Phase 2 verifier,
  `80b5aec75fb9268e03c65555fd2ceeae95aac6c49f2b8024174c5ade9dd148d0`
  for the Phase 3 verifier,
  `5c282ffddf9749042479cbe25c801615a707c2d39ff1bc80324a426533f9c414`
  for the source-suite runner,
  `85a3e955dffc81c6766ea70877a8f5f11b1a80dd543a8ac86cad1f0fa9c3f29d`
  for the dual-fixture runner,
  `944871868eb2f014ae241a641a44fb5ce711d881136a2280b9f671ea107b032c`
  for the integration harness, and
  `8ec5941675970aaef3b7504260c9820084d6d5fdc48a6b1af6fcf23430d93fec`
  for the transaction helper.
- The focused source-fixture metric command
  `bash .codex-logs/run-v3-phase7-source-metrics.sh >
  .codex-logs/v3-phase7-source-metrics.log 2>&1` ran in the
  `alignment-liquidity-v3:phase7-metrics` tmux window and exited `0`.
  Broad Tests 1, 3, 4, and 6 each reported one exact passing result and
  collectively emitted exactly one record for every required Phase 7
  scenario. The helper printed `PHASE7_SOURCE_SEVEN_METRICS_OK`, and ports
  `33400-33500` were all available afterward.
- The focused metric runtime is
  `.codex-logs/v3-phase7-source-metrics.L0jhU2`. The helper, outer log, status,
  raw JSONL, and validator-log SHA-256 values are
  `a68162cddce62e3b466b70f5ef123fb3b2f7670c58ed66f9067b00cf4c69f415`,
  `b9ab58aaaaf8083c0e36913cb26ddeb22c2565c6287443d5fbba7df85e516b3a`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  `fec8c1d88efe66427db181ef64bf3d24ae272303126ad0cb998a038a1d962c97`,
  and
  `1740adbe5ba4ca9bc25eb11d0d73372a8750af099bb488cbd7c3050a1e96ae9a`.
  The four exact test-log SHA-256 values, in Test 1/3/4/6 order, are
  `076988b1f1ee9f0904a80c36e93f2b3df096c253df11befa0aed08ba4fa5c1f9`,
  `59d2ca2bdb2f5e5584aeece8dc732cf89c9789a7ff6f834669cdbed4589da889`,
  `7b8d10663aa1787b463339b877518b1d7c09e1b6bbf8ed0fcc2dc797deab579f`,
  and
  `339cb19558d486f87cdc9d3b4254bcaa5c2ca6a268502671314af7f107dfc4e7`.
  Every test status contains `0`.
- The post-runtime strict test-crate command
  `cargo +1.93.0 clippy --locked -p alignment-liquidity-tests --lib --
  -D warnings` exited `0`. Log
  `.codex-logs/v3-phase7-test-clippy.log`, SHA-256
  `bca1cc77b33b63e4df2db3168fb4b4b6ba56653b339f67c4367dbf298d9c3fe1`;
  status SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  The immediately following shell-syntax, formatting, exact-seven, and diff
  checks also exited `0`.
- After both independent Phase 7 reviews, the focused correction command
  completed formatting, the two transaction-support tests, strict test-crate
  Clippy, all five script syntax checks, the exact-seven assertion, and
  `git diff --check`; exit `0`. Log
  `.codex-logs/v3-phase7-review-corrections.log`, SHA-256
  `803a895fb68a1bf8cac9b1cc10e7751513ec7baa118d398c3ccac3bad0a62f58`;
  status SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The corrected focused source-fixture metric command
  `bash .codex-logs/run-v3-phase7-source-metrics.sh >
  .codex-logs/v3-phase7-source-metrics-post-review.log 2>&1` exited `0`.
  It restored all five ordinary one-lamport downstream prefunds to every Broad
  Test 1 boundary row, wrote exact pass fields, and again passed the selected
  Broad Tests 1, 3, 4, and 6 with exactly seven unique records. Corrected
  helper SHA-256
  `481e7a21fd57307f3c83575d95b9700e16b13b7c04313889998eb227f33b0023`;
  runtime `.codex-logs/v3-phase7-source-metrics.jUiHWi`; outer log
  `.codex-logs/v3-phase7-source-metrics-post-review.log`, SHA-256
  `1b157965582e9e6ee4129c4a0a231958c348ecaa84c6a7eb8cfc6f9bec99015a`;
  status `.codex-logs/v3-phase7-source-metrics-post-review.status`, SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`;
  raw JSONL SHA-256
  `754e8c228d5fd75f6d2755fe268636e7fc4261cfc9a00ac4604b7acb39c617e4`;
  validator-log SHA-256
  `b9f689db1f1e25e45a3d7f62e4f5e04d56a18b719a215836632462a63680510e`.
  Ports `33400-33500` were available afterward.
- The post-review verifier-evidence command
  `bash .codex-logs/run-v3-phase7-review-evidence-check.sh` exited `0`.
  It proved every current script rejects nonempty `PYTHONOPTIMIZE`, the
  placeholder pattern detects brace-form `todo!`, all compute/size remainder
  and basis-point identities are exact in the corrected JSONL, shell syntax,
  formatting, exact-seven, and diff checks pass, and all current script hashes
  match. It printed `PHASE7_REVIEW_EVIDENCE_CHECK_OK`. Helper, log, and status
  SHA-256 values are
  `b38176ccc438caa2d7909b0a076445107f161db5f2b19dd0ff53a630936e01cf`,
  `080c500d4f77e317b6c3225cf74e9edb58d776746cb511e29f3cf5102fd1a870`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Current reviewed Phase 7 source hashes are
  `80872467eea648e00284f433239714b59d675503fee1dfc3b9711ac72b90a287`
  for the canonical verifier,
  `730b4c4f51c81c7a8aef25d26789407d4777dfa9b0814722730f619d2a865c56`
  for the internal Phase 2 verifier,
  `2ed42dc36a0ea5eb5fd3e49f4cfa78c4e387a36494f2bc1140d62849c3b9e528`
  for the Phase 3 verifier,
  `77ee4812886ca1ec7053541c3267c21f546014fa309972255ddca04b3a0d2282`
  for the source-suite runner,
  `91a57c949a8af46bd74eff7adf141c33b7eda304af4aaf66e36bacc2d7905f12`
  for the dual-fixture runner,
  `b6e1c1945444e6a99bd676401c4b035a688e02698f08a681cfc74780e745d924`
  for the integration harness, and
  `a64929369f46c9310a13aa2024f89c069da30ad3b392f3d2f08172c00e2756a9`
  for the transaction helper.
- Confirmed the effective transaction ceiling from the locked dependency
  itself. `Cargo.lock` resolves `solana-packet 3.0.0` with registry checksum
  `6edf2f25743c95229ac0fdc32f8f5893ef738dbf332c669e9861d33ddb0f469d`.
  The selected registry source
  `/Users/statius/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/solana-packet-3.0.0/src/lib.rs`
  has SHA-256
  `b8073c147808f1ae172971fc1f71b22421272765a313bb2747ba54732fee1088`;
  line 27 asserts `PACKET_DATA_SIZE == 1232`, and line 32 defines it as
  `1280 - 40 - 8`. The read-only source lookup, numbered-line display, hash,
  and matching `Cargo.lock` display exited `0`.
- The Phase 7 pre-commit document proof
  `bash .codex-logs/run-v3-phase1-docs.sh >
  .codex-logs/v3-phase7-precommit-docs.log 2>&1` exited `0`. It reconfirmed
  exact `300/0/300` checklist counts, exactly seven broad tests, the v3.0
  titles and source hierarchy, WSOL constants, all 23 status headings, and a
  clean diff check. Log SHA-256
  `b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`;
  status SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  The immediately following formatting and five-script syntax checks also
  exited `0`.
- Staged exactly nine reviewed Phase 7 files explicitly: `STATUS.md`,
  `UPSTREAM.md`, the five verifier/runner scripts, the integration harness,
  and the transaction helper. The pre-stage diff, final staged diff, shell
  syntax, formatting, and exact-seven checks exited `0`; the staged set had no
  unstaged tracked change and no standard untracked file.
- Committed the reviewed Phase 7 implementation locally as
  `36e463bffc815bc61128ce8c1d95dd2a5dfaf719`, tree
  `aa4d4f635166768adf2e16c14cd7237002861cf3`, subject
  `Measure Meteora transaction headroom`. The commit contains exactly the nine
  reviewed files and uses exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The worktree was
  clean immediately afterward. No branch or commit was pushed.
- The exact development-checkout command
  `env -u RUSTUP_TOOLCHAIN -u PYTHONOPTIMIZE
  AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin
  ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor
  bash scripts/verify-meteora-wsol.sh >
  .codex-logs/v3-phase7-canonical-36e463b.log 2>&1` exited `0` on that clean
  commit and printed all `FINAL_GATE_01` through `FINAL_GATE_23` markers plus
  `METEORA_WSOL_CANONICAL_VERIFICATION_OK`.
- That canonical run passed exact tool/identity checks, formatting, locked
  metadata/check/build, strict workspace Clippy, `48/48` program tests,
  deterministic fixture regeneration and byte comparison, `11/11` focused
  support tests, native WSOL runtime proof, exactly seven broad declarations,
  exact `300/0/300` acceptance counts, placeholder scanning, SBF build, both
  secure-bootstrap runtime cases, all seven source-fixture tests, a fresh
  ledger, all seven second-fixture tests, all 14 metric rows, both headroom
  margins, final diff/clean-state checks, and port release.
- The development canonical outer log
  `.codex-logs/v3-phase7-canonical-36e463b.log` has SHA-256
  `249d364fa3a08b0426a75ce83d6969273ee20a6023e8e1154759c15cc114b66d`;
  status SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Final runtime `.codex-logs/v3-final-verification.Ow9oku` contains locked
  metadata SHA-256
  `c1b72000165a01313a7db435a3ea927f0caf381cd858b1a7a4aac07ff734e764`,
  raw metrics SHA-256
  `a5c8f22dd5be9265bcb32e53c999ce02b26f1f038b936704a0584bbeed6066ce`,
  and summary SHA-256
  `0ed2e8cb14a7f1f28e471ada356703f9f73a3da06eedfef5590b8c4a5572af46`.
  Source and second-fixture runtimes are
  `.codex-logs/v3-phase5-source.4Y651P` and
  `.codex-logs/v3-phase6-deployed.eNyUmO`; their exact validator, seven test
  log, and seven zero-status hashes are preserved in the outer log.
- The exact clean-clone command
  `env -u RUSTUP_TOOLCHAIN -u PYTHONOPTIMIZE bash
  .codex-logs/run-v3-phase7-clean-clone.sh >
  .codex-logs/v3-phase7-clean-clone-36e463b.log 2>&1` exited `0`.
  It created new clone
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase7-clean-clone.hB2uWy/repository`,
  checked out the same detached commit/tree and exact identity, confirmed no
  development-only untracked file, and reran all 23 canonical gates from an
  empty clone target directory.
- The clean-clone canonical log
  `.codex-logs/v3-phase7-clean-clone.hB2uWy/canonical.log` has SHA-256
  `382083b85962129c111e7b2acd1089006b76340d2ee8a28946b2d8a49f425430`;
  outer log SHA-256
  `5d100e70f3874d5e1707a13da43e7c36dfc81173522b1c069b90d15eed457de7`;
  outer status SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`;
  helper SHA-256
  `00aef5732b330aa6e6215beb1ec26763fc7506de0b0cd71d8ae4b3162b383e55`.
  Clone final runtime
  `.codex-logs/v3-phase7-clean-clone.hB2uWy/repository/.codex-logs/v3-final-verification.bzg5co`
  contains metadata, raw metrics, and summary SHA-256 values
  `3d059fe1ef13ce6eb5ebffba9d9e4fcbfa4334f812b3c723dde9faa7d9234c52`,
  `8acf8bed89c395470d9687596035c8e2674746f7b9d9cd663accd004ea872b9d`,
  and
  `75ac0dc763767aed96c6e0e2399464b1815980f7b19fba0159a8e829768cfac8`.
- Development and clone wrapper ELFs are byte-identical at SHA-256
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`.
  Their generated and tracked IDLs are all byte-identical at SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
- The final Phase 7 closure command
  `bash .codex-logs/run-v3-phase7-closure-audit.sh >
  .codex-logs/v3-phase7-closure-audit.log 2>&1` exited `0`. It independently
  required both clean repository states, both exact commit/tree values, 23
  gates in both canonical logs, all 28 development/clone metric records,
  exact stable-field equality for each profile/scenario pair, byte-identical
  artifacts, and released verifier ports across `32000-32100`,
  `32200-32300`, `32400-32500`, `32600-32700`, and `33000-33100`.
  It printed `PHASE7_CLOSURE_AUDIT_OK`.
- The closure helper, log, and status SHA-256 values are
  `b3d026504f0c1f097095a3d562fd2c5856743d3a7b29453a224a42d82cd9f45c`,
  `799bb15c7a07626f4a27c0c3373f57b3d8ede5dc998771b994bc8833b8b77323`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Phase 7 is closed on exact local commit
  `36e463bffc815bc61128ce8c1d95dd2a5dfaf719`; no publication occurred.
- The final Phase 7 status-document command
  `bash .codex-logs/run-v3-phase1-docs.sh >
  .codex-logs/v3-phase7-final-status-docs.log 2>&1` exited `0`. It confirmed
  exact `300/0/300` acceptance counts, exactly seven broad tests, v3.0 document
  titles and hierarchy, canonical WSOL constants, the required status-heading
  sequence, and a clean diff check. Log SHA-256
  `b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`;
  status SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed the Phase 7 closure record locally as
  `045fb63117ed9691ad12b20c66c51f4eb936bab8`, tree
  `3fa5c968c30c0666a0c639896bb771f2271736e5`, subject
  `Record Phase 7 verification closure`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The commit modifies
  only `STATUS.md`; the worktree was clean immediately afterward and no
  publication occurred.
- Two read-only Phase 8 audits mapped every minimal-CI requirement and the
  clean-runner installation path. They confirmed the workflow must be
  committed before the new canonical and clean-clone runs, and that a hosted
  green result and run ID cannot be produced until publication is separately
  authorized.
- Added exactly one workflow,
  `.github/workflows/meteora-wsol.yml`. It has one
  `canonical-verification` job on `ubuntu-24.04`, read-only contents
  permission, no matrix, no restored cache, and one canonical entry-point
  invocation. It checks out the exact head revision with
  `actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683`, preserves
  pipeline status while writing `.codex-logs/ci-canonical.log`, and on failure
  retains only log/status files plus named Cargo-metadata and
  transaction-metric files with
  `actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02`.
  Its push event covers the exact v3 branch commit as well as `main`; temporary
  test key JSON files are not selected. The intended required status is the
  single
  `Meteora WSOL / canonical-verification` job.
- The workflow installs primary Rust `1.93.0` with Clippy and rustfmt. It also
  installs dated Anchor IDL helper `nightly-2025-07-13`, maps the `nightly`
  name to that exact clean-runner installation, and requires Rust
  `1.90.0-nightly (bfc046a4b 2025-07-12)` and Cargo
  `1.90.0-nightly (eabb4cd92 2025-07-09)`. This preserves the canonical
  verifier's requirement that `RUSTUP_TOOLCHAIN` remain unset while making
  Anchor 1.0.2's IDL subprocess reproducible.
- The exact dated-nightly command
  `bash .codex-logs/run-v3-phase8-nightly-proof.sh >
  .codex-logs/v3-phase8-nightly-proof-rerun.log 2>&1` downloaded the official
  `2025-07-13/channel-rust-nightly.toml`, verified manifest SHA-256
  `6291d51c9f5a1697e5817cbe076de1cb415e2959f4db0deda6d6f848d963f41d`,
  confirmed its Rust and Cargo source revisions, and matched the installed
  local `+nightly` outputs required by the workflow and printed
  `PHASE8_NIGHTLY_PROOF_OK`. It exited `0`; helper, manifest, log, and status
  SHA-256 values are
  `3ded7b84b73cd0d642845c89e90df1588b93dbe0adbfc7f066fba58d41f5d692`,
  `6291d51c9f5a1697e5817cbe076de1cb415e2959f4db0deda6d6f848d963f41d`,
  `5b119f11d0802894f86ccaa7ad9e4cbb5cdb7c3b9eeb9852885190a59ee1cd7f`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The exact Anchor/Agave artifact command
  `bash .codex-logs/run-v3-phase8-artifact-proof.sh >
  .codex-logs/v3-phase8-artifact-proof.log 2>&1` ran in the dedicated
  `alignment-liquidity-v3:phase8-artifacts` tmux window and exited `0`.
  Runtime
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase8-artifacts.tvTJBm`
  downloaded the official Linux Anchor 1.0.2 binary and Agave 3.1.10 archive,
  matched their release-metadata digests, verified Agave channel
  `v3.1.10` and commit
  `7bc9c805218ca06769956e2cb61601329f5a0f6c`, and confirmed the required
  archive paths. Anchor and Agave SHA-256 values are
  `51c158a7b66db6d9802afe59cd73e6d78928791114b55567de5c0732e88770eb`
  and
  `a7205ff29bcf0f7199740225ecae2b85a28ea9668892d5ec21bd9749882984a1`.
  Helper, log, and status SHA-256 values are
  `ad5e17c1ca2701be39f2232221eedb98092b71318724269145227ce9119fbb5e`,
  `5b1807899168723315be60a6e34d733599b556e09888fec2881dea45f66c95e7`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The corrected SBF artifact command
  `PHASE8_SBF_RUNTIME_DIR=/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase8-sbf.oNdv5z
  bash .codex-logs/run-v3-phase8-sbf-artifact-proof.sh >
  .codex-logs/v3-phase8-sbf-artifact-proof-rerun.log 2>&1` exited `0`.
  It independently downloaded the official `v1.52` Linux x86-64 archive,
  matched size `519,270,959` and SHA-256
  `8b3861e93daf085ec12b65c4fac374d9bec4587a3de16871da6b08ab0c1d907e`,
  confirmed its root-relative Rust/LLVM layout, and confirmed Agave v3.1.10
  source selects platform tools `v1.52` and SBF Rust `1.89.0`. Corrected
  helper, log, and status SHA-256 values are
  `9b7b9ca8f50953574d6aa03f0fbfe97e9f4f7b6629e73237d7f8dd2ae1e11b20`,
  `241287620e17b813db2a7d65435ce49221aec3a29cfaab3e9832dc7f34d11b46`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The strict workflow command
  `{ set -euo pipefail; ruby
  .codex-logs/run-v3-phase8-workflow-audit.rb; go run
  github.com/rhysd/actionlint/cmd/actionlint@v1.7.7
  .github/workflows/meteora-wsol.yml; git diff --check; } >
  .codex-logs/v3-phase8-workflow-audit-review-fixes.log 2>&1` exited `0` and
  printed
  `PHASE8_WORKFLOW_AUDIT_OK`. It verifies exactly one workflow/job/OS, exact
  tool and action pins, runner packages, verified archive installation,
  dated-nightly mapping, one canonical invocation, pipeline status
  preservation, absence of cache actions, and restricted failure artifacts.
  Helper, log, and status SHA-256 values are
  `9533b70fed9dddd4ee5b990b448aac5568c0888b134b5da71a095bcca7e45eb8`,
  `0ec77de31787184bc541c6e55b435dcde46387ea1e3c91e8b7d3d6befdf682a5`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Two independent read-only reviews re-read the final three-file diff and
  clean-runner installation. Both found no remaining Critical, High, Medium,
  or Low issue. They confirmed the single workflow/job/OS structure, exact
  pins and archive layouts, event coverage, dated-nightly mapping, environment
  propagation, single canonical invocation, pipeline result preservation, no
  restored cache, and the evidence-only failure artifact allowlist.
- The corrected final pre-commit command
  `bash .codex-logs/run-v3-phase8-precommit-final.sh >
  .codex-logs/v3-phase8-precommit-final-rerun.log 2>&1`, run in the dedicated
  `alignment-liquidity-v3:phase8-precommit-rerun` tmux window, exited `0` and
  printed `PHASE8_PRECOMMIT_FINAL_OK`. It reran the structural workflow audit,
  actionlint `v1.7.7`, the v3 document/count/heading audit, the diff check, the
  one-workflow and one-canonical-invocation assertions, the seven-broad-test
  assertion, exact `300/0/300` acceptance counts, and the exact three-file
  worktree-scope assertion. Corrected helper, log, and status SHA-256 values
  are
  `22c2cf0c45f97e56d4f7c838a7c6c48f7633a54ff44e45f14c44876f2644f5d5`,
  `8e4b327968579fb277882d295fc11dd4d290469dec81665d187046788f026df4`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed the reviewed Phase 8 workflow locally as
  `96336c611cbf6639dd744663fe0e3f3ad34d86ba`, tree
  `9f1bfd4648d7a9ac23c5e665df6459e204aa2b36`, subject
  `Add Meteora WSOL verification workflow`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The commit adds only
  `.github/workflows/meteora-wsol.yml` and modifies only `UPSTREAM.md` and
  `STATUS.md`; its workflow SHA-256 is
  `1852b3386d5d0be375091d3bf732bace50f4f7a83c5dba74ff807c6b74e21c4a`.
  The tracked worktree was clean immediately after the commit. No publication
  occurred.
- The exact development-checkout command
  `bash .codex-logs/run-v3-phase8-canonical.sh >
  .codex-logs/v3-phase8-canonical-96336c6.log 2>&1`, run in the dedicated
  `alignment-liquidity-v3:phase8-canonical` tmux window, exited `0` on that
  exact commit and printed `METEORA_WSOL_CANONICAL_VERIFICATION_OK`. All 23
  gates passed; the same seven broad tests passed against both pinned Meteora
  fixtures; all 14 required transaction-metric rows passed their headroom
  assertions; and every validator port was released. Runtime
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-final-verification.8xCtwh`
  contains `cargo-metadata.json`, `transaction-metrics.jsonl`, and
  `transaction-metrics-summary.json` with SHA-256 values
  `c1b72000165a01313a7db435a3ea927f0caf381cd858b1a7a4aac07ff734e764`,
  `4ea7558bed3e11bb2e319b434c81cc5abc1ebf03eb94f10417420bf6e87f37ba`,
  and
  `f38389242f63570989d12f85429c4610f547b51b0fefd0499cecddd949f758e6`.
  Helper, outer log, and status SHA-256 values are
  `7bb4c94911ab9f53af98bbf564a31aa48e4f6ecca8bb3a4f047eafdd9d22bd61`,
  `87bdbaeefdd23ce203660ba19a888ba8b6d6105460097d2766028e94565f6a71`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The exact clean-clone command
  `bash .codex-logs/run-v3-phase8-clean-clone.sh >
  .codex-logs/v3-phase8-clean-clone-96336c6.log 2>&1`, run in the dedicated
  `alignment-liquidity-v3:phase8-clean-clone` tmux window, created fresh parent
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase8-clean-clone.LJT1se`
  and repository
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase8-clean-clone.LJT1se/repository`.
  It checked out detached commit `96336c611cbf6639dd744663fe0e3f3ad34d86ba`
  and tree `9f1bfd4648d7a9ac23c5e665df6459e204aa2b36`, confirmed the
  exact author/committer identity, clean state, one workflow, and workflow
  SHA-256, then ran the canonical verifier. It exited `0`, printed
  `PHASE8_CLEAN_CLONE_OK`, and passed all 23 gates plus both seven-test suites.
  Its canonical log SHA-256 is
  `dafa85ceba5a8a2f78d1832c458302bdbc36bf816fe4a31d7ec7358296b2864d`.
  Helper, outer log, and status SHA-256 values are
  `2a04f3e861fdc9328522c22a2d0beeb8f6994a22a701126f379ebc45bdc7673e`,
  `95552fb6835162787a4bf6fbc41c34f2ee1df9868f421d38702e5b31949a2449`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The clean-clone runtime
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase8-clean-clone.LJT1se/repository/.codex-logs/v3-final-verification.oR0byI`
  contains Cargo metadata, metric JSONL, and metric summary with SHA-256 values
  `883e9890ff73d185b1b78f1b8f9f226eb2363262e5345b64c339ba5b9b1054e8`,
  `b7c6544f6f13619a312dd10d1a61aa2ce55eee23ce87338f13e29958d513eeb5`,
  and
  `b1f43807a3e5d355345c78df5c88154761080b450018e464310c66fb879cf136`.
  Development and clone outputs are byte-identical: wrapper ELF SHA-256
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`;
  generated and committed wrapper IDL SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
- The exact closure command
  `bash .codex-logs/run-v3-phase8-closure-audit.sh >
  .codex-logs/v3-phase8-closure-audit-96336c6.log 2>&1`, run in the dedicated
  `alignment-liquidity-v3:phase8-closure-audit` tmux window, exited `0` and
  printed `PHASE8_CLOSURE_AUDIT_OK`. It independently confirmed exact
  commit/tree/identity, clean source and clone states, two complete 23-gate
  runs, the exact workflow hash in both checkouts, byte-identical ELF/IDL
  outputs, all verifier ports released, and equality of every stable field in
  the 14 development and 14 clone metric records. Helper, log, and status
  SHA-256 values are
  `5aa12c03d34696a15dcb9f90a2a6c611e6da22170111a8659e0ad03dd7377751`,
  `06c8e857df415697e3d7e24aa5070a94c02eac1a33f4a668b644fd4861bb3938`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The exact local evidence-record command
  `bash .codex-logs/run-v3-phase8-local-status-docs.sh >
  .codex-logs/v3-phase8-local-status-docs.log 2>&1` exited `0` and printed
  `PHASE8_LOCAL_STATUS_DOCS_OK`. It confirmed exact HEAD/tree, the one-file
  `STATUS.md` scope, exact `300/0/300` acceptance counts, exactly seven broad
  tests, the required document titles and status-heading sequence, the Phase 8
  workflow/clean-clone/closure markers, no publication record, and a clean
  diff check. Helper, log, and status SHA-256 values are
  `9e99acb2d32923846e989796b079f61f55f2d5ba1e7116f738f0e37593bd3761`,
  `6d66fb8ef187cd9a9873bee0515ff6c897d8c7424e86ae75edbc2dfa08d84f2a`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The user explicitly authorized publishing branch
  `agent/meteora-wsol-production-closure-v3` at
  `268ba041947abe93a54de986ad8157243947307b` and monitoring its GitHub
  Actions run. No pull request, merge, tag, or default-branch change was
  performed.
- The first exact authorized push command
  `git push -u origin
  268ba041947abe93a54de986ad8157243947307b:refs/heads/agent/meteora-wsol-production-closure-v3`
  exited `1` with an HTTP `400` connection error and created no remote ref.
  Log/status SHA-256 values are
  `08a166658516ee294b93dcd760540c9b6f2854d561effd8ccdee321678f9af47`
  /
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Repeating the exact ref update with HTTP/1.1 also exited `1` and created no
  ref; log/status SHA-256 values are
  `10e17b3f5553268c2edb4f6236a7ef7a5719ec1e42b1475776a3ddbbb12ec5bd`
  /
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Classification: repository publication transport. The update contained
  about `5.07 MiB` of loose objects and no object larger than `2,899,667`
  bytes, so repository size was not the cause. The same exact ref update with
  HTTP/1.1 and a `524,288,000`-byte request buffer exited `0`. The successful
  log/status SHA-256 values are
  `ce3d2ff765f81671181a38d649453ffb149eec1e2774b65f798ebc57e674450e`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Both Git and the GitHub API then resolved the remote branch to exact commit
  `268ba041947abe93a54de986ad8157243947307b`.
- GitHub Actions created push run `30207776364`, job `89808736612`, for exact
  head branch `agent/meteora-wsol-production-closure-v3` and exact head SHA
  `268ba041947abe93a54de986ad8157243947307b`. Run URL:
  `https://github.com/gr777dt/alignment-liquidity/actions/runs/30207776364`.
  Checkout, runner prerequisites, Rust selection, and pinned Anchor/Agave/SBF
  installation all passed. Canonical gates 1 through 5 passed. Gate 6 exited
  `101` while linking the `alignment-liquidity-tests` library test on Linux,
  so the run concluded `failure` at `2026-07-26T15:18:52Z`.
- The exact hosted failure is duplicate native symbol `entrypoint` from direct
  test dependencies `spl-associated-token-account 8.0.0`,
  `spl-token 9.0.0`, and `spl-token-2022 10.0.0`. Each crate exposes its
  program entrypoint unless its existing `no-entrypoint` feature is enabled.
  The macOS development and clean-clone linkers had accepted the same native
  test link, while Linux `rust-lld` rejected the duplicate symbols. This is a
  test-crate feature-selection issue; no production behavior, version, or
  dependency source is implicated.
- The complete hosted job log, structured run metadata, and watcher log have
  SHA-256 values
  `43808afa13b5b8b40f23d58773b5b9dfb05ae0260997f0f7ad2ebc9d5be4c3f3`,
  `6ad5acd1927eb0ca532dd616bc53418230a527a5b759165349ec0d83b4835d07`,
  and
  `c0426c5d230d9c2a0449f62521e1e743a9e5aac9e78089c68e63e149b1f6d044`.
  Failure artifact `meteora-wsol-failure-30207776364`, artifact ID
  `8633602376`, retained `262,792` bytes. Its uploaded ZIP digest is
  `0b846bb9d9d25b20d7344fbf71867e51faf1e9ecac9f23c53cce064d2e230606`.
  Downloaded `ci-canonical.log` has SHA-256
  `ccd9de1046cc7d4346fbc521207f701b49cf7908d238a19543f3e6c298003cd0`;
  its Cargo metadata has SHA-256
  `910b889fe85d32f97be633a52e96dd8cc21788ef5636a5b4880c1aeea0ec7f7e`.
- Added only the existing `no-entrypoint` feature to the three exact direct
  test dependencies in `tests/Cargo.toml`. Default features remain enabled,
  including `spl-token-2022` `zk-ops`; version requirements and `Cargo.lock`
  remain byte-unchanged.
- The focused correction command
  `bash .codex-logs/run-v3-phase8-linux-link-correction.sh >
  .codex-logs/v3-phase8-linux-link-correction.log 2>&1` exited `0` and printed
  `PHASE8_LINUX_LINK_CORRECTION_LOCAL_OK`. It proved all three
  `no-entrypoint` features and the retained Token-2022 default/`zk-ops`
  features, then passed formatting, locked metadata, locked workspace check,
  locked workspace all-target build, strict workspace all-target Clippy,
  `11/11` focused support tests, the exact-seven declaration check, the diff
  check, and the byte-unchanged lockfile check. Helper, log, status, metadata,
  and feature-tree SHA-256 values are
  `287d40d207de9e16f9e43e2ee351a58d2db485cd9e93f26a056fd2b32d48e44c`,
  `f67bc780a6955694b0a0dd97dbb5c28059bc9f0ecab1626ff66ec82d1f551ba9`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  `9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
  and
  `23403cdc0deae682a3a209c5769beac00b6594a870aef16cd94bba979265d90e`.
- The post-review document and scope proof exited `0` and printed
  `PHASE8_LINUX_LINK_CORRECTION_DOCS_OK`. It confirmed exact `300/0/300`
  acceptance counts, exactly seven broad tests, v3.0 titles and source
  hierarchy, WSOL constants, the required 23 status headings, formatting,
  diff validity, exact two-file tracked scope, and byte-unchanged
  `Cargo.lock`. Log/status SHA-256 values are
  `b03f79070e4313b2ede7d271f9fa3b99bd7fdfed99d15e1dfc2fff424bb2b7db`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed the reviewed two-file correction as
  `96224ff9cc715e7607adfd51797542b8d2e342c6`, tree
  `6805b3375cc238bcd12a554fc1b7a2142362b594`, subject
  `Fix Linux test linkage`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. Commit log/status
  SHA-256 values are
  `b9ffcc79d95672342f9fcb7ab81b8f2d025c15cc8e12570b35622d4521fca298`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The first complete canonical verifier on that clean correction commit exited
  `1` after gates 1 through 8 passed, including the exact gate-6 all-target
  build that had failed on hosted Linux. Classification: verification
  evidence pin. Narrow root cause: the intentional `tests/Cargo.toml` change
  produced SHA-256
  `aa117c4818e5fcfcb36ab41fbb7040c01220c3ecfd53b6a7dbca729f5345b178`,
  while `scripts/verify-phase2-evidence.sh` and `UPSTREAM.md` still retained
  the preceding manifest hash
  `42356e7afbf061dbcec5761766eda2c77ee37f8824229d19cd08b409013f3dbb`.
  The verifier correctly stopped immediately after confirming unchanged
  `Cargo.lock` SHA-256
  `490f0e4fc4dd9ab0b48d7a60d689b12fde32b822ad1b535eb668c6d4cfcde197`.
  The correction updates only that exact verifier pin and its matching
  upstream evidence statement. No version or lockfile change is required.
- The smallest manifest-evidence correction proof exited `0` and printed
  `PHASE8_MANIFEST_EVIDENCE_PIN_OK`. It passed verifier syntax, reproduced the
  exact new manifest hash, found exactly one matching literal in both the
  verifier and `UPSTREAM.md`, reconfirmed `300/0/300`, exactly seven broad
  tests, all document/heading checks, exact three-file dirty scope, diff
  validity, and byte-unchanged `Cargo.lock`. Log/status SHA-256 values are
  `9ba02985926e2ad4ffcdc60db8aeddc4ccfb030fd1ac3cba8249789ff85c3e8a`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Amended the correction commit to include only the directly affected
  manifest, verifier evidence pin, upstream evidence statement, and status
  record. The resulting exact commit is
  `2d3cf254a6292a77c0eb0ba98b7bf46914abaf20`, tree
  `7cc9fdac467b01e43ffdafda0e8b453469e6a3a9`, subject
  `Fix Linux test linkage`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The amended commit
  log/status SHA-256 values are
  `6b40e747e2bfe7a7ebef2ab3467b77e75b10ab10b04245ef3996ec21d5f2d51f`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Relative to parent
  `268ba041947abe93a54de986ad8157243947307b`, exactly `STATUS.md`,
  `UPSTREAM.md`, `scripts/verify-phase2-evidence.sh`, and
  `tests/Cargo.toml` changed.
- The first immediate read of
  `.codex-logs/v3-phase8-linux-link-correction-canonical-final.status`
  occurred before the detached verifier created that file and returned
  nonzero. Classification: local session observation. Narrow root cause: the
  status read and detached process start occurred in the same short interval.
  The corrected follow-up confirmed the status file, outer log, validator
  processes, and `running` state; the verifier itself continued normally and
  required no correction.
- The complete canonical command
  `env -u RUSTUP_TOOLCHAIN -u PYTHONOPTIMIZE
  AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin
  ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor
  bash scripts/verify-meteora-wsol.sh` ran in the dedicated
  `alignment-liquidity-v3:phase8-ci-fix-canonical` tmux window and exited `0`
  on exact clean commit
  `2d3cf254a6292a77c0eb0ba98b7bf46914abaf20`, tree
  `7cc9fdac467b01e43ffdafda0e8b453469e6a3a9`, with the required author and
  committer identity. All 23 gates, `48/48` program tests, and `11/11`
  focused support tests passed. The same exact seven broad tests passed
  against source runtime
  `.codex-logs/v3-phase5-source.g2hjfR` and deployed runtime
  `.codex-logs/v3-phase6-deployed.hVVTGq`; all profile ports were released.
  The verifier printed `FINAL_GATE_23_ALL_REQUIRED_GATES_OK` and
  `METEORA_WSOL_CANONICAL_VERIFICATION_OK`.
- The successful verifier runtime directory is
  `.codex-logs/v3-final-verification.VYYyZt`. Its 14 transaction records cover
  seven scenarios against both fixture profiles. The limiting compute
  headroom is `77.22%` and the limiting transaction-size headroom is `13.14%`,
  both above the required thresholds. Outer log/status SHA-256 values are
  `92a5f94ee7ab0e835ce1663785b4538c88c0054c53f4d50e57840d507b421ae5`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Cargo metadata, raw metrics, and metrics-summary SHA-256 values are
  `9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
  `534ad584593e3e4744fa426f0d2ed9bce8a91d33d54e0711e1d8b14c5bd2366f`,
  and
  `86133142a1b47e0c16344220faf3539aadeb8f042c38622f43021eb3f1a337e6`.
  Generated ELF and both generated IDL copies have SHA-256 values
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`
  and
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
- The first status-only evidence-record check exited `2`. Classification:
  evidence helper pattern. Narrow root cause: its exact-seven `rg` expression
  contained two literal backslashes inside a single-quoted shell pattern, so
  the count was empty and the integer comparison stopped the helper. The
  failed log/status SHA-256 values are
  `25b26d6a367a7cc6717b7ed46c4bd3eb1879721bfc75efc1d6916812c955015d`
  /
  `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3`.
  The correction uses one regex escape for each literal bracket.
- The corrected status-only evidence-record command
  `bash .codex-logs/run-v3-phase8-canonical-evidence-record.sh >
  .codex-logs/v3-phase8-canonical-evidence-record.log 2>&1` ran in
  `alignment-liquidity-v3:phase8-evidence-record`, exited `0`, and printed
  `PHASE8_CANONICAL_EVIDENCE_RECORD_OK`. It confirmed exact
  commit/tree/identity, one-file `STATUS.md` scope, no staged file, a clean
  diff check, all 23 required status headings, exactly seven broad tests,
  exact `300/0/300` acceptance counts, terminal canonical markers, 14 metric
  rows, and every recorded artifact hash. Helper, log, and status SHA-256
  values are
  `58ae348e3f82aca6c33be911deaa4b023011bf973e50495e8ae5502a39f9d89d`,
  `49dfa259138a9fd6ed8024f556136dc1ca9598477ff76e3b3e8466740321df5b`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed that one-file evidence record as exact commit
  `723c948f396e6c9d3e6ae0239f28beae9b4b23b6`, tree
  `deee7e133450cdda459867415f453c34affd3d34`, parent
  `2d3cf254a6292a77c0eb0ba98b7bf46914abaf20`, subject
  `Record corrected Phase 8 verification`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. It changes only
  `STATUS.md`. The reconstructed exact commit record has SHA-256
  `bf4eb4500f0d47cebda494f78d52a0c358be2c969630796c7ec3fc31deb66d76`.
- The exact buffered HTTP/1.1 push
  `git -c http.version=HTTP/1.1 -c http.postBuffer=524288000 push origin
  723c948f396e6c9d3e6ae0239f28beae9b4b23b6:refs/heads/agent/meteora-wsol-production-closure-v3`
  exited `0`. Git and an independent remote-ref read both resolve the remote
  branch to exact commit
  `723c948f396e6c9d3e6ae0239f28beae9b4b23b6`. Push log/status and remote-ref
  SHA-256 values are
  `b172f8f338966d2d2fc80601b9e8332368e51724a98d9554b28aec13135ee5c9`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  and
  `37aae416c03d3609efa9fc02fd53cc0886d30a69de913b816dab7e17f74de076`.
- GitHub Actions created replacement run `30208666847`, job
  `89811072503`, for exact head SHA
  `723c948f396e6c9d3e6ae0239f28beae9b4b23b6`. Run URL:
  `https://github.com/gr777dt/alignment-liquidity/actions/runs/30208666847`.
  The start metadata has SHA-256
  `edf3d31c647903d8ac472cc26c88b4f7d720ced96206bb4f3b571936170ca177`.
- Replacement hosted run `30208666847` concluded `failure` at
  `2026-07-26T15:46:13Z`. Checkout, runner prerequisites, exact Rust
  selection, and pinned Anchor/Agave/SBF installation passed. Canonical gates
  1 through 14 passed, including the exact Linux all-target build, strict
  Clippy, `48/48` program tests, `11/11` focused support tests, Phase 2
  evidence, exact-seven check, acceptance count, and placeholder scan.
  During gate 15, the SBF release build finished successfully; the following
  offline Anchor IDL build stopped because exact locked package
  `cargo_toml 0.19.2` was not yet present in the new runner's Cargo cache.
  The error states that an HTTP request would be required while
  `CARGO_NET_OFFLINE=true` was active. Classification: clean-runner dependency
  preparation. The earlier Linux linkage finding is resolved by this run.
- The exact `Cargo.lock` already pins `cargo_toml 0.19.2` with checksum
  `a98356df42a2eb1bd8f1793ae4ee4de48e384dd974ce5eac8eee802edb7492be`.
  It is an optional `anchor-syn 1.0.2` dependency selected only by the
  `idl-build` feature, so the preceding ordinary locked build did not download
  its crate archive. The narrow correction under verification is a locked
  Cargo fetch before the intentional offline Anchor build; no version,
  lockfile, product program, fixture, IDL, or accounting behavior changes.
- Hosted watcher log/status, complete job log, final metadata, and artifact
  metadata SHA-256 values are
  `68e6e71c0fd0938c9236e4add5d8df4d156799a5deafc1db9b2f9b763465229c`,
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`,
  `35da4ddd7ce4e27cf189f171fd05ac87d2285c90ddb53e3df94e5be75773cad1`,
  `25bd920da370d563f2feed83abb8d8c10389e83497c16deb4d503af4840fc76f`,
  and
  `92a86b7701656cbe7b9feb9e97e228742c06a19d9040b5fb941d059121eda168`.
  Retained artifact `meteora-wsol-failure-30208666847`, ID `8633875223`,
  contains `1,514,003` bytes and has uploaded ZIP digest
  `b5d34d2f777372e74805b46a2449afb50b626c054ca776cb481379d02a0884ed`.
  Its downloaded canonical log and Cargo metadata have SHA-256 values
  `224d02857fbf003c309b072909ff3c81c86f62ebdf089cffdf399b24fe2d7d5d`
  and
  `a538c02359a30a2426d6ec6d595ffb19922004a6a4525a421698275bd18b43d0`.
- The isolated fresh-Cargo-cache proof
  `bash .codex-logs/run-v3-phase8-locked-fetch-proof.sh >
  .codex-logs/v3-phase8-locked-fetch-proof.log 2>&1` ran in
  `alignment-liquidity-v3:phase8-locked-fetch`, exited `0`, and printed
  `PHASE8_LOCKED_FETCH_PROOF_OK`. With a new empty `CARGO_HOME`,
  `cargo +1.93.0 fetch --locked` downloaded exact archive
  `cargo_toml-0.19.2.crate` and reproduced its locked SHA-256
  `a98356df42a2eb1bd8f1793ae4ee4de48e384dd974ce5eac8eee802edb7492be`.
  The following `CARGO_NET_OFFLINE=true cargo +1.93.0 check --locked
  -p alignment-liquidity --features idl-build` completed successfully.
  Helper, log, and status SHA-256 values are
  `a60c734e0f69210d177ae0004033ac23bdd432a2dae4365ea26a7706fd998819`,
  `3a068ccf297127d75c3d6e5cd28a2a14e16546dfec4cfa60d640d7516006bb69`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Added one line, `cargo +1.93.0 fetch --locked`, to the canonical verifier
  after formatting and before the later offline Anchor build. The corrected
  verifier SHA-256 is
  `2c24365eada274d8421d98f305a267e96e6b2b4dfd4c9ae047aaa2ee13fe4272`.
  `Cargo.lock` remains byte-identical at SHA-256
  `490f0e4fc4dd9ab0b48d7a60d689b12fde32b822ad1b535eb668c6d4cfcde197`;
  the workflow remains byte-identical at SHA-256
  `1852b3386d5d0be375091d3bf732bace50f4f7a83c5dba74ff807c6b74e21c4a`.
- The focused correction command
  `bash .codex-logs/run-v3-phase8-locked-fetch-correction.sh >
  .codex-logs/v3-phase8-locked-fetch-correction.log 2>&1` ran in
  `alignment-liquidity-v3:phase8-fetch-correction`, exited `0`, and printed
  `PHASE8_LOCKED_FETCH_CORRECTION_OK`. It proved verifier syntax, one exact
  locked-fetch line before the Phase 3 call, the successful fresh-cache
  offline proof, unchanged lockfile/workflow hashes, all 23 status headings,
  exactly seven broad tests, exact `300/0/300` acceptance counts, exact
  two-file tracked scope, no staged file, and a clean diff check. Helper, log,
  and status SHA-256 values are
  `af28fa051ca70b803b62c5f5938a46b8d5398bca0174e0fca6546775021ba555`,
  `d77b22225c760e18ef5cd75696603a84287644ca6d7fc26da1a9eeb4fec29ffb`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- An independent read-only audit found the one-line placement sufficient and
  minimal. Its syntax/order/diff command exited `0` and printed
  `IDL_FETCH_PLACEMENT_AUDIT_OK fetch_line=68 metadata_line=72
  phase3_line=149`. The review confirmed the fetch runs from the workspace
  root after clean-state/format checks and before metadata plus every nested
  offline Anchor build; no later script resets `CARGO_HOME` or removes the
  Cargo registry. It also confirmed that an untargeted locked fetch makes all
  locked target dependencies available, while `Cargo.lock` and the workflow
  remain unchanged. The read-only review changed no file and created no
  persistent log or status file.
- A second independent fresh-cache proof first exited `1` only after its
  locked fetch, offline metadata resolution, real offline Anchor IDL build,
  and all five private IDL tests had succeeded. Classification: proof-artifact
  shape assertion. Narrow root cause: the helper checked the generated IDL's
  former top-level `name` location, while Anchor 1.0.2 emits the program name
  at `metadata.name`. The failed proof log/status SHA-256 values are
  `21dea3b797852fe1143278383f38194c1cda084863c2090d1cebac0d7aa7759e`
  /
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  The correction changed only that ignored helper assertion.
- The corrected independent command
  `bash .codex-logs/run-v3-phase8-cargo-fetch-independent.sh >
  .codex-logs/v3-phase8-cargo-fetch-independent.log 2>&1` exited `0` and
  printed `PHASE8_CARGO_FETCH_INDEPENDENT_OK`. It used empty Cargo cache
  `.codex-logs/v3-phase8-cargo-fetch-independent.aTvaor/cargo-home`, fetched
  exact locked `cargo_toml 0.19.2`, resolved
  `anchor-syn 1.0.2 -> cargo_toml 0.19.2` through offline nightly metadata,
  and ran the real
  `CARGO_NET_OFFLINE=true anchor idl build --program-name
  alignment_liquidity`. The offline IDL build compiled the package, passed
  `5/5` private IDL tests, and generated IDL SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`,
  exactly matching the committed IDL. Helper, corrected log, status, and
  offline metadata SHA-256 values are
  `7d7f18c4714d401989170ea29521298fe80f7dcd8a289bdbec8a377f5d2b06cd`,
  `939097070834a71b5217fa45867d69168360af19ffc01ebea286b08e5584f990`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  and
  `c1cf0135b473d8fb248224ffeafd592cb6595c2f503c86e34535d6b60d011b70`.
- Committed the exact two-file locked-fetch correction as
  `a47c9516e3042e3847a49a67c7dbdbc83e0e03d9`, tree
  `d8bf2b391d105a182d8e8e7f0f8a290a8d7a37a9`, parent
  `723c948f396e6c9d3e6ae0239f28beae9b4b23b6`, subject
  `Prepare locked Anchor IDL dependencies`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. It changes only
  `STATUS.md` and `scripts/verify-meteora-wsol.sh`. The exact reconstructed
  commit record has SHA-256
  `a7cf81089762621e932145ac74c12011231a0bf71669935e96bc2f2df96b0d6c`.
- The complete canonical command
  `env -u RUSTUP_TOOLCHAIN -u PYTHONOPTIMIZE
  AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin
  ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor
  bash scripts/verify-meteora-wsol.sh` ran in
  `alignment-liquidity-v3:phase8-locked-fetch-canonical` and exited `0` on
  exact clean commit
  `a47c9516e3042e3847a49a67c7dbdbc83e0e03d9`, tree
  `d8bf2b391d105a182d8e8e7f0f8a290a8d7a37a9`, with the required author and
  committer identity. All 23 gates passed, including the locked fetch and the
  offline Anchor IDL build at gate 15. `48/48` program tests and `11/11`
  focused support tests passed.
- The same exact seven broad tests passed against source runtime
  `.codex-logs/v3-phase5-source.O57Avi` and deployed runtime
  `.codex-logs/v3-phase6-deployed.CHTO92`; all profile ports were released.
  The 14 transaction records in runtime
  `.codex-logs/v3-final-verification.OX1l4W` passed every metric assertion.
  The limiting compute headroom is `77.22%` and the limiting transaction-size
  headroom is `13.14%`. The verifier printed
  `FINAL_GATE_23_ALL_REQUIRED_GATES_OK` and
  `METEORA_WSOL_CANONICAL_VERIFICATION_OK`.
- Outer canonical log/status SHA-256 values are
  `c9b5548c1474c239f9e611779895e1849b363c2e75a66620a4519e7ec516d7b7`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Cargo metadata, raw metrics, and metrics-summary SHA-256 values are
  `9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
  `425edc575769c721e22ae6f7b03d4c332e79a41c0b800f990e14a2edd8e703fa`,
  and
  `607b0f23ab55cd66c047ce8ddf41645464930362ead5031bec1fb5400cfb60a6`.
  Generated ELF and both IDL copies retain SHA-256 values
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`
  and
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
- The status-only evidence-record command
  `bash .codex-logs/run-v3-phase8-locked-fetch-evidence-record.sh >
  .codex-logs/v3-phase8-locked-fetch-evidence-record.log 2>&1` ran in
  `alignment-liquidity-v3:phase8-fetch-evidence`, exited `0`, and printed
  `PHASE8_LOCKED_FETCH_EVIDENCE_RECORD_OK`. It confirmed exact
  commit/tree/identity, one-file `STATUS.md` scope, no staged file, diff and
  syntax checks, one exact locked-fetch line, all 23 status headings, exactly
  seven broad tests, exact `300/0/300` acceptance counts, terminal canonical
  markers, 14 metric rows, unchanged lockfile/workflow hashes, and every
  recorded artifact hash. Helper, log, and status SHA-256 values are
  `25bac1a15490ba03f9c8ea187da3e2c29351cc97feb828dc211d566a45d2f609`,
  `e0677206d9a0d559e1b19e569465cdf7c8ad0e576a1db9cf23fc313bd7663452`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed that evidence record as
  `141787ce8609569c77efbe6dcef252c56b107584`, tree
  `09ca853df9bd021ec07b1c9d05293690cf95ed8b`, parent
  `a47c9516e3042e3847a49a67c7dbdbc83e0e03d9`, subject
  `Record locked-fetch verification`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- With explicit publication authority, pushed exact commit
  `141787ce8609569c77efbe6dcef252c56b107584` to
  `origin/agent/meteora-wsol-production-closure-v3`. Push log/status SHA-256
  values are
  `4e679470e5e39dd35509814f6b1a00771754a9890d5421ff7c4c108add6dc1c1`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  No pull request, merge, tag, or default-branch change occurred.
- Hosted run `30209566482`, job `89813407466`, on exact commit
  `141787ce8609569c77efbe6dcef252c56b107584` ran from
  `2026-07-26T16:04:04Z` through `2026-07-26T16:13:19Z` and concluded
  `failure`. It passed checkout and every pinned-tool installation. The
  canonical verifier then passed the locked fetch, the corrected Linux
  all-target link, `48/48` program tests, `11/11` focused support tests,
  complete Phase 2, the offline Anchor IDL build, SBF build, IDL comparison,
  and the first Phase 3 runtime proof through
  `PHASE3_BOOTSTRAP_WSOL_OK`.
- The same hosted run stopped in the Phase 3 immutable-program proof after
  finalization and before the Rust verifier. The read-only
  `solana program show` command had no explicit `--keypair`; Agave therefore
  tried the clean runner's absent default path
  `/home/runner/.config/solana/id.json` and returned
  `No default signer found`. Classification: Phase 3 verification-script
  environment dependency. Narrow root cause: `ANCHOR_WALLET` applies only to
  the following Rust command and does not configure the preceding Solana CLI
  command.
- Hosted watcher log/status, complete log, final metadata, and artifact
  metadata SHA-256 values are
  `e5bfd286ff8e5346d38d1f1cbcb6d6d893574dd9350a414e43033b0ca7330234`
  /
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`,
  `d32f9e292d14654ef5c14986570e8aa205f0faaeeca20a8e5580836b8c7f76b9`,
  `22d7037af06b1783264096a224e1887bfdb8aba85a8c87c25364a95c164abe17`,
  and
  `52cd5972d4a55b63a71350815932322b390d0041f967847a7882af115da47740`.
  Retained artifact `meteora-wsol-failure-30209566482`, ID `8634147764`,
  contains `3,944,627` bytes and has uploaded ZIP digest
  `5d75984fc32704c49926b5763438d22effaf2b4bbdcd50f450ea07bb5001bdd2`.
  Its downloaded canonical log and Cargo metadata have SHA-256 values
  `4f04cdfdd7bd5c368efbcf0b311460211fc6340ece280ffde99b1e0f55189ea8`
  and
  `a538c02359a30a2426d6ec6d595ffb19922004a6a4525a421698275bd18b43d0`.
  The complete downloaded artifact inventory is preserved at
  `.codex-logs/v3-phase8-hosted-run-30209566482-artifact-sha256.log`,
  SHA-256
  `0c5f93da1e75da13f88e30b07ecea8c1c8ea511ebca19d1e7ffd1482f0df09f0`.
- Corrected only the affected CLI command by adding
  `--keypair "$phase3_immutable_wallet"` to `solana program show`. That wallet
  is created by the same proof before validator startup and is already used
  for finalization and the following Rust proof. The corrected script
  SHA-256 is
  `69f8cac34234832707a15db39674f6ffcc70ab39099949880393baf66d18db48`.
- The smallest complete affected rerun used
  `env -u RUSTUP_TOOLCHAIN -u PYTHONOPTIMIZE
  FINAL_VERIFIER_SKIP_PHASE2=1
  AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin
  ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor
  bash scripts/verify-phase3-bootstrap-wsol.sh` in
  `alignment-liquidity-v3:phase8-phase3-keypair` and exited `0`. It printed
  `PHASE3_BOOTSTRAP_WSOL_OK`,
  `PHASE3_IMMUTABLE_BOOTSTRAP_REJECTION_OK`, and
  `PHASE3_BOOTSTRAP_WSOL_VERIFICATION_OK`. Log/status SHA-256 values are
  `66b26b86c9408e332b0a8440bbe0053843fb53301ef80c2962f3fc4584b1bb63`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Two independent read-only traces confirmed the stopped command and the
  one-line correction. The isolated-config proof used a config whose keypair
  path was absent: `solana program show` reproduced the hosted result without
  `--keypair`, returned `authority=none` with the explicit wallet, and the
  following Rust proof passed. All ports were released. Its helper/log/status
  SHA-256 values are
  `30611e7cc3db7acc8226ac67aa2d3a92cefbd5f9a64661d76abde9eb826b4325`,
  `6e33b8b9adadcd7b430ce7d5e90cc4812a0c57a90e95ce0ea62e728e4a939a91`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The first pre-commit evidence-audit command
  `bash .codex-logs/run-v3-phase8-keypair-precommit.sh >
  .codex-logs/v3-phase8-keypair-precommit.log 2>&1` exited `2` after its
  branch, commit, remote, identity, scope, syntax, diff, explicit-wallet,
  heading, broad-test, and total-acceptance checks had passed. Classification:
  ignored local audit-helper assertion. Narrow root cause: the expected
  zero-match checked-box query produced an empty string, and the helper passed
  it directly to a numeric comparison. Correction: normalize the empty result
  to zero, matching the canonical verifier's existing behavior. Preserved
  failed-helper, failure-log, and failure-status SHA-256 values are
  `1ba52ad59bd619267f7a55dccad7fdb0e6a3b92e634dabe1bb03cc30ebc57c8f`,
  `3ade0226de5bd0f1ad4bdecac0859a579db2739679a4ba7b85ddd64dfecfbe5a`,
  and
  `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3`.
- The corrected identical audit command exited `0` and printed
  `PHASE8_KEYPAIR_PORTS_RELEASED` and `PHASE8_KEYPAIR_PRECOMMIT_OK`. It
  verified exact local/remote commit and tree, required identity, exact
  two-file scope, no staged file, script syntax, diff cleanliness, one exact
  explicit-wallet addition, `23` required status headings, exactly seven broad
  tests, exact `300/0/300` acceptance counts, the correction script, focused
  and isolated proof evidence, hosted full log, final and artifact metadata,
  downloaded canonical log, and artifact-inventory hashes, all three Phase 3
  markers, both success statuses, absence of the default-signer result from
  the corrected proof, and release of both Phase 3 port ranges.
  Helper/log/status SHA-256 values are
  `b2276e87b9808d8968a6a168ed1e2c598a0b97c51359f43de78eeac383a321d2`,
  `196bca61dc1e46fd936b21efb9ec24048e8b1fe6c667623728ed29d7bc1c18c1`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The independent two-file review found no Critical, High, or Medium issue and
  confirmed the explicit-wallet correction is minimal and sufficient. Its two
  Low evidence-description findings are resolved: the exact failed helper is
  preserved at SHA-256
  `1ba52ad59bd619267f7a55dccad7fdb0e6a3b92e634dabe1bb03cc30ebc57c8f`,
  and the passing-helper description now names only the evidence it checks.
  The follow-up found no unresolved finding. Preserved review-log SHA-256:
  `e83df14a6c9abcf4c4543b4bb072d657d75e28793b677343853b0fc73fb2a969`.
- Committed the exact two-file correction as
  `7ad99c28a8a6347a186a9172d97c95be7f97213f`, tree
  `0cffa935da14123edd2f14d6913cdc3e5877b00f`, parent
  `141787ce8609569c77efbe6dcef252c56b107584`, subject
  `Use explicit Phase 3 verifier wallet`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. It changes only
  `STATUS.md` and `scripts/verify-phase3-bootstrap-wsol.sh`.
- The complete canonical command
  `env -u RUSTUP_TOOLCHAIN -u PYTHONOPTIMIZE
  AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin
  ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor
  bash scripts/verify-meteora-wsol.sh` ran in
  `alignment-liquidity-v3:phase8-keypair-canonical` on that exact clean commit
  and exited `0`. All 23 gates passed, including the locked fetch, Linux
  all-target build, `48/48` program tests, `11/11` focused support tests,
  complete Phase 2, both Phase 3 runtime proofs, and the corrected immutable
  `solana program show` command.
- The same exact seven broad test functions passed against source runtime
  `.codex-logs/v3-phase5-source.wtzsE5` and deployed runtime
  `.codex-logs/v3-phase6-deployed.u7sCRy`. Every one of the 14 per-test status
  files contains `0`; both fixture port ranges were released. Source and
  deployed validator-log SHA-256 values are
  `f18019eebf8c175ff6380fc305592bdb406a0101585bbd344126549251ef1c51`
  and
  `685ebc8f4be65cf1ca6c8c5a8c3bd2b879f71490219950d30aeb52e917887ba1`.
- The Phase 2, Phase 3 runtime, and Phase 3 immutable validator-log SHA-256
  values are
  `a217ee3f98e71e7617b22a604e411b36a43886720f2a98531c50173a1e3f8f07`,
  `3a964466596f705d23f407e2ea4e01e231aa0e975f123ba2af334d087ebc86c5`,
  and
  `93ab5af5a39c85402b4d824034ca28c1d58121c701fc0493bfa82a59a2f431c2`.
- The 14 transaction records in runtime
  `.codex-logs/v3-final-verification.iVY9Z1` passed every metric assertion.
  The limiting compute headroom is `7,722` basis points (`77.22%`) and the
  limiting transaction-size headroom is `1,314` basis points (`13.14%`).
  Outer canonical log/status, Cargo metadata, raw metrics, and metrics-summary
  SHA-256 values are
  `ec3656ba6af7579e3da1e157874fd34fc09f97b1bb61aef23b3ac6a7e788885e`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  `9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
  `197f74ebf8145fdf153aecfb7660e8c48a32e2b54dc333fddd964899f2f255dd`,
  and
  `ae8ac6dc5233f22e2b991e0449ebb3eb634ad30cfe02ac412a039777cef68405`.
  Generated ELF and both IDL copies retain SHA-256 values
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`
  and
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
  The verifier printed `FINAL_GATE_23_ALL_REQUIRED_GATES_OK` and
  `METEORA_WSOL_CANONICAL_VERIFICATION_OK`.
- A read-only post-run query correctly printed the commit, tree, identity, and
  artifact hashes, but its attempted summary-object lookup failed because the
  metrics summary is a seven-element JSON array, and its first `find`
  redirection form was invalid under zsh. The composite shell command
  continued to a final successful marker query and therefore returned `0`;
  no persistent log or status file was created. Classification: local
  evidence-inspection command construction. Correction: calculate the minima
  with `map(... ) | min` over the array and read each test status in an
  explicit loop. The corrected queries returned seven scenarios, limiting
  headroom values `7,722` and `1,314`, and exactly seven zero statuses for
  each fixture.
- The status-only evidence command
  `bash .codex-logs/run-v3-phase8-keypair-canonical-evidence.sh >
  .codex-logs/v3-phase8-keypair-canonical-evidence.log 2>&1` exited `0` and
  printed `PHASE8_KEYPAIR_CANONICAL_PORTS_RELEASED` and
  `PHASE8_KEYPAIR_CANONICAL_EVIDENCE_OK`. It confirmed exact
  commit/tree/parent/identity, current remote parent, two-file correction
  scope, one-file status-record scope, no staged file, syntax and diff checks,
  `23` required headings, exactly seven broad tests, exact `300/0/300`
  acceptance counts, every recorded canonical and validator hash, both final
  markers, 14 metric rows, seven summary scenarios, both limiting headroom
  values, all 14 zero test statuses, and release of every verifier port range.
  Helper/log/status SHA-256 values are
  `e9e5c592ed529c2e45f4a5f3dc83af12ba7ebad8384ed594ae70fc6ced930375`,
  `f2aac06e5ec4705d533d335070d68ae756752a9d7af1362d220e1b19f4804c9b`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed the successful complete-verifier evidence record as
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`, tree
  `3d0ef876a9b416494c29cbf67584f3b71dfb5a93`, parent
  `7ad99c28a8a6347a186a9172d97c95be7f97213f`, subject
  `Record explicit wallet verification`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The commit changes
  only `STATUS.md`.
- Published exact commit
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68` to
  `origin/agent/meteora-wsol-production-closure-v3` under the user's explicit
  branch-publication authority. The push exited `0`; its log SHA-256 is
  `eb1faa981a453999542a894e0a8e62b29346fb72e1044b995d611364347efdb9`.
  Local HEAD, Git, and the GitHub branch ref all resolve to the exact same
  commit. No pull request, merge, tag, or default-branch change occurred.
- GitHub Actions run `30210775920`, job `89816498892`, passed the sole
  `canonical-verification` workflow on exact head branch
  `agent/meteora-wsol-production-closure-v3` and exact head commit
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`. The run was created at
  `2026-07-26T16:35:26Z`; the job ran from `2026-07-26T16:35:28Z` through
  `2026-07-26T16:48:28Z`. Checkout, runner prerequisites, Rust selection,
  pinned Anchor/Agave/SBF installation, and the complete canonical verifier
  all concluded `success`. The failure-log retention step was correctly
  skipped, and the run has zero artifacts. Run URL:
  `https://github.com/gr777dt/alignment-liquidity/actions/runs/30210775920`.
- The hosted verifier printed exact commit
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`, exact tree
  `3d0ef876a9b416494c29cbf67584f3b71dfb5a93`,
  `PHASE3_IMMUTABLE_BOOTSTRAP_REJECTION_OK`,
  `FINAL_GATE_23_ALL_REQUIRED_GATES_OK`, and
  `METEORA_WSOL_CANONICAL_VERIFICATION_OK`. It passed `48/48` program tests,
  `11/11` focused support tests, the same exact seven broad tests against both
  fixtures, all 14 metric records, and every headroom assertion. Both fixture
  port ranges were released.
- Hosted runtime `.codex-logs/v3-final-verification.oQG77i` recorded Cargo
  metadata, raw metrics, and metric-summary SHA-256 values
  `a538c02359a30a2426d6ec6d595ffb19922004a6a4525a421698275bd18b43d0`,
  `84364a4d68c2285c2695285683007b3da2a54f7a33b6da84c460c3653e2af3df`,
  and
  `1d4a1bcda618a77a049fe1a451144f585fbd769eb0f9af9c18a46153689874d3`.
  The hosted Linux wrapper ELF SHA-256 is
  `13bfdfc9e84f5ffb19dcc5fa164170b296e5ac2fe20c11af87db8556c712945b`;
  generated and committed IDLs both retain SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
- The persistent hosted watcher, full log, final metadata, and artifact
  metadata have SHA-256 values
  `cd0076f7bbd4837f5c0c007640660c4788f70d60d10c32be92c9f2f915d846c8`,
  `03c8ce5c718ba893080d3ec543084b695187ba8b343e0d6902e68af0e8daf48a`,
  `17a8a128a0c21fd261060899a7c4caa789abffc89e9a7c92472770cf2971040f`,
  and
  `244563f989470892c537c9a4622920af0d228ee4528f7d00c64a06d6cd95856c`.
  The watcher status contains `0`, SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  This exact hosted success satisfies the Phase 8 exit condition.
- The Phase 8 hosted-closure status audit reran the complete v3 document,
  heading, acceptance-count, broad-test-count, and diff proof; confirmed exact
  local and remote commit/tree, one-file `STATUS.md` scope, empty index, hosted
  run ID, full-log hash, and active Phase 9 wording; and printed
  `PHASE8_HOSTED_CLOSURE_STATUS_OK`. It exited `0`. Its log/status SHA-256
  values are
  `1e44b180b0e7b299d5f57b6e5963ebf742100cb78eef73d2775f9eaed7887129`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Began Phase 9 from fresh clean repository
  `.codex-logs/v3-phase9-clean.kNAsTu/repository`, detached at exact Phase 8
  commit `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68` and tree
  `3d0ef876a9b416494c29cbf67584f3b71dfb5a93`. The checkout is clean and
  retains the required author and committer identity. The checkout proof
  printed `PHASE9_CLEAN_CHECKOUT_OK` and exited `0`; log/status SHA-256 values
  are
  `98ef10690324f2dacde4b14d358ca90c45e0a9de443bc9402ff9a09c0fa10410`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

- The first Phase 9 structural review pass inspected the complete 64-file
  final diff from the frozen starting commit, the exact clean Phase 8
  commit/tree and identity, all 23 status headings, exact `300/0/300`
  acceptance counts, exactly seven broad tests, exactly one workflow, every
  shell verifier's syntax, both fixture hashes, the final IDL hash, the
  published branch ref, unchanged public `main`, and hosted run
  `30210775920`. It also inspected the clean pinned Meteora source checkout at
  commit `bdd8a1e355f484b3cff131578a662c560b97b72f`, tree
  `7102a49d2324e84ac7c339b7f55e7d156b2dea72`, and reverified the exact
  initializer, add-liquidity, permanent-lock, token-helper, and Pool-state
  source hashes. It printed `PHASE9_ROOT_STRUCTURAL_REVIEW_OK` and exited `0`.
  Log/status SHA-256 values are
  `c09f868f5f95416be007c472ae9bc932f432afbeecb66b62450165b2b1ff0704`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Added the required four-row TransferHook profile proof for neither optional
  field, authority only, program only, and both fields. It asserts the exact
  extension flag, badge requirement, non-disabled marker, and stored profile.
  Added badge-layout negatives for short data, oversized data, and nonzero
  reserved padding. The corrected focused run passed each named test, all
  `49/49` production-library tests, and all `11/11` support tests while
  compiling the complete integration library. Log/status SHA-256 values are
  `3d0ce7d7522969f1f80963e44ef33d2476a2c31f74fb034d7a73047459cdad57`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The corrected pinned Phase 4 source-fixture run decoded and validated every
  initialization event across all five `P/R` rows in Broad Test 1 and both
  normal and surplus-preserving later-liquidity events in Broad Test 3. Both
  exact broad tests passed, the five boundary markers were present exactly
  once, the pinned validator stopped, and the ports were released. The run
  exited `0` and printed `PHASE4_LIVENESS_IMPLEMENTED_GATES_OK`. Outer
  log/status SHA-256 values are
  `91c210c13d4fddf3067e583e99c7ca8fdbb7b83a3fb00aeb0670d1044ca23a5d`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime directory `.codex-logs/v3-phase4-runtime.z3nB8G` has validator and
  Broad Test 1 log SHA-256 values
  `b20c805223936b7393bee22a3df0706ca42e990ab961f92c60dc25b75d9ed1f8`
  /
  `a5ee392a0846b381dc5bdadb15dd49a1796873811f802b07efcc6f39e842cf95`.
  This run began before the later focused liquidity-boundary test was added,
  so it is exact source-fixture event evidence but not the final complete
  correction verifier.
- Added and passed the exact table-driven liquidity-boundary proof: initial
  values `0` and `DEAD_LIQUIDITY` return their stable distinct errors,
  `DEAD_LIQUIDITY + 1` succeeds, later delta `0` returns
  `InvalidLiquidityAmount`, and later delta `1` succeeds. The exact test,
  complete `50/50` production-library suite, and `11/11` support suite passed.
  Log/status SHA-256 values are
  `de7ed2b5d6d80c3ef64db888d6151b4f2ddaaca0e8d83db8ac944a460322ab1c`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- An independent read-only review of the Phase 9 correction found no Critical,
  High, Medium, or Low issue. It confirmed the confirmed-record parser rejects
  missing/non-text logs; event decoding requires the exact discriminator,
  exactly one match, a complete payload, and no trailing bytes; Broad Test 1
  validates every field for all five initialization rows; Broad Test 3
  validates every field for both normal and surplus later-add paths; exactly
  seven broad tests remain; all four TransferHook rows are present; and badge
  negatives cover short, oversized, and nonzero-padding data. The reviewer
  also passed formatting, the test-library build, and strict test-library
  Clippy without changing a file.
- The complete Phase 9 pre-commit proof passed formatting, shell syntax for
  all six verification scripts, the exact updated integration-harness pin,
  exact seven broad tests, exact 23 status headings, exact `300/0/300`
  acceptance counts, locked all-target workspace check, strict all-target
  workspace Clippy, all `50/50` production-library tests, all `11/11` support
  tests, and final diff validation. Log/status SHA-256 values are
  `76d9242d3e6014edb48b5282ae9654160bc5d89548a40d922c909a6876fe3593`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The final read-only pin map found no additional affected literal. The only
  directly changed tracked pin is the integration-harness SHA-256, repeated
  twice in `scripts/verify-phase6-deployed-suite.sh`; both now equal
  `edbbaf2e749d2505b29e1e474d633320fafba525870a5fc989720d7110925127`.
  No changed production/support file has a literal size or hash assertion
  elsewhere. Fixture, manifest, lockfile, workflow, dependency, and toolchain
  pins remain unchanged. The updated dual-fixture runner SHA-256 is
  `b04793887bbf63205c04eeaa483727ef7eafeddd99a6503ddb9cd3b8fce62b4e`.
- The final pre-commit structural closure check passed diff validation, 23
  status headings, exact `300/0/300` acceptance counts, exactly seven broad
  tests, exact current integration-harness hash, two matching verifier-pin
  occurrences, and the exact eight-file worktree inventory. Log/status
  SHA-256 values are
  `f6f11b7144a0075ac2ce71e115c5167fbb69897a6f1aaed5c45c0cac6982fe17`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed the reviewed Phase 9 correction as
  `5ae530c54a0122e79f34d5a5135246255f95d923`, tree
  `5a7a66f80131677853cbe6cbc70aeb6a1e5182e0`, parent
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`, subject
  `Resolve Phase 9 verification findings`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The commit contains
  exactly eight reviewed files and changes no fixture, workflow, IDL,
  lockfile, dependency version, or release artifact.
- Ran the complete canonical verifier from the exact clean Phase 9 correction
  commit. It exited `0`, passed all 23 gates, all `50/50` production tests,
  all `11/11` focused support tests, the same exact seven broad tests against
  both Meteora fixtures, all initialization and later-liquidity event
  assertions, all 14 transaction records, both headroom limits, final
  clean-state checks, and port release. Outer log
  `.codex-logs/v3-phase9-canonical.log` has SHA-256
  `3b4bae51a1cb45a1ab5512ac6316a82bbe8c75846c9456219404fc567cf4d867`;
  runtime
  `.codex-logs/v3-final-verification.4KuW8t` contains Cargo metadata, raw
  metrics, and metric summary with SHA-256 values
  `9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
  `ace347b04ad4be3fbea57061e75c44ad57f109739d8032901013a85fc6b46f59`,
  and
  `a81e249cec067649dda818129feccb7dd0db2317842ef27ea08f78db5c362a0b`.
  The minimum compute and size headroom values remain `7,722` and `1,314`
  basis points.
- Ran the canonical verifier from new temporary clone parent
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase9-clean-clone.yY8vsH`
  and repository
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase9-clean-clone.yY8vsH/repository`,
  detached at the same exact commit, tree, author, and committer. It exited
  `0`, passed all 23 gates and both exact seven-test fixture suites, retained
  exactly seven zero-status files per fixture, passed all event assertions,
  emitted all 14 metric records, matched every development metric stable
  field, released both fixture port ranges, and left both repositories clean.
  The clone canonical log SHA-256 is
  `d9aecad143e742539fd05388bf1bc16c3ecdd70d1c950153394377a53bb341db`;
  outer log/status SHA-256 values are
  `e89f291cbde10e9457e448c18d472beabad81179eabaa84c9dd03f5d939e4ae9`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`;
  helper SHA-256 is
  `9c5b4c4b37705fcdffe78419e8442aa36409ed70633505501c0a0ace8916caba`.
- The development and clone wrapper ELFs are byte-identical at `699,664`
  bytes and SHA-256
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`.
  Both generated and committed wrapper IDLs are byte-identical at `29,969`
  bytes and SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
  The clone runtime
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase9-clean-clone.yY8vsH/repository/.codex-logs/v3-final-verification.r1qLSU`
  contains Cargo metadata, raw metrics, and metric summary with SHA-256 values
  `20e2eceda1ffb7006019bb02b590c1a8653111cd17e77ba956162e583215e681`,
  `658c85e210a5455b16605935bbb6f110c60e2a96e8930f38041c87775b9fad6b`,
  and
  `a5d72a982cc263c3fcabec88fbf043888397f22722b99097f6d95b07ca155860`.
- The independent clean-clone evidence summary exited `0` and printed
  `PHASE9_CLEAN_CLONE_EVIDENCE_OK`. It independently checked commit, tree,
  identity, clean states, one workflow at SHA-256
  `1852b3386d5d0be375091d3bf732bace50f4f7a83c5dba74ff807c6b74e21c4a`,
  23 gates per run, seven source and seven deployed tests per run, one
  initialization event assertion site covering eight fields, two later-event
  assertion sites covering twelve total fields, 14 stable-equal metric
  records, both minimum headroom values, artifact byte equality, five `P/R`
  rows per fixture, all 14 clone test statuses, and validator-log hashes.
  Helper/log/status SHA-256 values are
  `0a58e18fdece6a90654986de9bb6cb71422f6068ab765ad2f21fc11c0b96e184`,
  `9cf49a945f5b852e69c21e7f76fe3e1d8a32260996035b52af44cd82fd245d40`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The Phase 9 status-only pre-commit proof exited `0` and printed
  `PHASE9_STATUS_PRECOMMIT_OK`. It reconfirmed exact branch, correction
  commit/tree/identity, remote parent, one-file tracked scope, empty index,
  clean diff, exact `300/0/300` acceptance counts, exactly seven broad tests,
  exact 23-heading sequence, current harness and two verifier pins, one
  workflow, both 23-gate logs, both clean-clone success records, zero open
  Phase 9 finding, and the recorded artifact hashes. Helper/log/status
  SHA-256 values are
  `427dcb3dfd4268ac4987aea275e4c23365c372dc1147671e726e92c352eab2b9`,
  `3610d1e1a4ca84c11471f4a40975f2accb0d0a95e4bd572d31956cba7fb6d6f3`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- An independent read-only clean-clone audit found no evidence discrepancy and
  changed no file. It independently confirmed exact commit/tree/identity,
  both clean checkouts before this status-only update, one 116,588-byte clone
  canonical log at SHA-256
  `d9aecad143e742539fd05388bf1bc16c3ecdd70d1c950153394377a53bb341db`,
  all 23 gates exactly once, both seven-test suites and port-release markers,
  ten initialization and four later event validations across both fixtures,
  14 development and 14 clone metric rows, normalized stable-metric SHA-256
  `f4f2fefb996648e60feba589abfaac305db705965cd9cb39b7e75467430c4b2c`,
  byte-identical artifacts, one workflow, and all required verifier port
  ranges clear.
- Committed the Phase 9 evidence record as exact status-only commit
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94`, tree
  `098b5b5071e379e769577c55d5d65c493fe89ee9`, parent
  `5ae530c54a0122e79f34d5a5135246255f95d923`, subject
  `Record Phase 9 verification evidence`, with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- The user explicitly authorized publishing exact commit
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94` to
  `origin/agent/meteora-wsol-production-closure-v3` and monitoring its hosted
  workflow. The exact buffered HTTP/1.1 push exited `0`; push log/status
  SHA-256 values are
  `7da936289392e83f0c023640ab7704db0705b7dd7caee776de45d67dcf2dd909`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Local Git, the remote Git ref, and the GitHub API all resolve the branch to
  the exact authorized commit. The three-value record has SHA-256
  `f60d16fd86e7f2e4140590ec43a311627163ccfd0353164e335ef4127f971312`.
  No pull request, merge, tag, or default-branch change occurred.
- GitHub Actions created and completed hosted run `30213925614` for workflow
  `Meteora WSOL`, branch
  `agent/meteora-wsol-production-closure-v3`, and exact head SHA
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94`. Run URL:
  `https://github.com/gr777dt/alignment-liquidity/actions/runs/30213925614`.
  Job `89824690052` ran from `2026-07-26T18:04:18Z` through
  `2026-07-26T18:17:53Z`; every setup and canonical-verification step
  concluded `success`, the failure-log step was skipped as intended, and the
  run concluded `success`. The start, final, full-log, watcher, watcher-status,
  and zero-artifact metadata SHA-256 values are
  `28cce764896fcbc9e54d2818331ba6175d5e865583e1578ce88fb7f47977ae56`,
  `a15f83b003ca482e4549e98c4690aac4e6848740f9949d3679743abca719a20d`,
  `3fd30ad69d5814cc0a98dff92e3fb840be4c863e23797785462514318c16c2c9`,
  `b1f57bfb4b00795fe69b56512b8d5f854709d6c5cf8ee089f56f28da79489170`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  and
  `244563f989470892c537c9a4622920af0d228ee4528f7d00c64a06d6cd95856c`.
- The independent hosted-evidence command exited `0` and printed
  `PHASE9_HOSTED_EVIDENCE_OK`. It confirmed the exact run, job, branch, SHA,
  tree and identity; exactly 23 final gates; `50/50` production tests;
  `11/11` focused support tests; seven successful source-fixture tests; seven
  successful deployed-fixture tests; 14 metric records; minimum compute and
  size headroom of `7,722` and `1,314` basis points; exact hosted ELF and IDL
  hashes; both final success markers; and zero retained artifacts. Its
  helper/log/status SHA-256 values are
  `f1285bd68b098457ec763ca153bf05ecc7e0db72def66e7555575ba8118ed40e`,
  `0425b46629cd6f00144c156a659dc0226f4ddff23c8362653c62de472506cd7f`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  The hosted Linux ELF SHA-256 is
  `13bfdfc9c6c8107c3485058243d7e743cc31076a2e422866c532a384c0aa5a7e`;
  generated and committed IDL SHA-256 is
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
  Hosted Cargo metadata, raw metrics, and metric-summary SHA-256 values are
  `a538c02359a30a2426d6ec6d595ffb19922004a6a4525a421698275bd18b43d0`,
  `966d6fddbcd875520fc7f1015bbffd14e4989867f749ef545e459567e462a62c`,
  and
  `31d0d939555d7fbeb752b9f16280b100a8362ce30589e2af7085f15a0acd7a71`.
  This result closes Phase 9 and opens Phase 10.
- The Phase 9 hosted-closure document command
  `bash .codex-logs/run-v3-phase1-docs.sh >
  .codex-logs/v3-phase9-hosted-closure-docs.log 2>&1` exited `0`. It
  reconfirmed exact `300/0/300` acceptance counts, exactly seven broad tests,
  v3.0 titles and source hierarchy, canonical WSOL constants, all 23 required
  status headings, and a clean diff check. Helper/log/status SHA-256 values
  are
  `f8c15cdd483747774ea4176db975ad6cf1988e935f868e7b336c9a25104ae0cf`,
  `b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The final Phase 9 closure-status command
  `bash .codex-logs/run-v3-phase9-hosted-closure-status.sh >
  .codex-logs/v3-phase9-hosted-closure-status.log 2>&1` exited `0` and
  printed `PHASE9_HOSTED_CLOSURE_STATUS_OK`. It reconfirmed exact local and
  remote commit/tree/identity, one-file unstaged `STATUS.md` scope, diff
  validity, `300/0/300`, exactly seven broad tests, exactly one workflow, the
  hosted result, zero artifacts, and both hosted and document evidence
  statuses. Helper/log/status SHA-256 values are
  `80de3289ec86407b2e6fe007ac5cc5be12de0d287e9c445ebba207db4b978370`,
  `7467ef956f368ddf8cf6c9825ea18f9b121f2bef7321b6430272d8dc72574bc8`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The independent Phase 9 hosted-closure review found no Critical, High,
  Medium, or Low issue. Informational: hosted log lines `32`, `3499`, and
  `3511` report that pinned
  `actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683` targets
  Node.js 20 while GitHub ran it with Node.js 24 because Node.js 20 is
  deprecated. Checkout and cleanup both completed successfully, so this does
  not reopen Phase 9 or require a current workflow correction. The Phase 10
  hosted rerun must reobserve compatibility; a later runner or action change
  may require repinning the checkout action.
- After recording that informational item, the Phase 9 hosted-closure document
  and closure-status commands were rerun unchanged. Both exited `0`; the
  document command again reported exact `300/0/300`, seven broad tests, all 23
  headings, and a clean diff check, while the closure-status command again
  printed `PHASE9_HOSTED_CLOSURE_STATUS_OK`. Their helper, log, and status
  hashes remain the exact values recorded above.
- The operator selected the Phase 10 release/canary values: minimum
  protocol-authority reserve `500,000,000` lamports, authority funding target
  `3,000,000,000` lamports, and initialization rent-debit ceiling
  `30,000,000` lamports. The funding target exceeds the required
  `530,000,000`-lamport reserve-plus-ceiling floor by
  `2,470,000,000` lamports. The ceiling is a maximum permitted debit, not an
  expected debit.
- Verified the Phase 10 base state before implementation: branch
  `agent/meteora-wsol-production-closure-v3`, exact local commit
  `0bab430ddb2713e7786545501ba29111ac3f8318`, exact tree
  `6b9af59ec2f0624e5386e439fbc09e18609298de`, required author and committer,
  clean worktree, remote branch at exact parent
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94`, and existing dedicated
  `alignment-liquidity-v3` tmux session.
- Generated a fresh local-only Phase 10 canary signer with pinned
  `solana-keygen 3.1.10`. Only its public key,
  `AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi`, may enter tracked release
  evidence. The signer file is mode `0600` under ignored `.codex-logs/`; it is
  not the eventual production authority and is not a final verification
  dependency. The public-only evidence log/status SHA-256 values are
  `1b4d4db50b94f7c3521cae26ab7cd6145925ec7a5d0169cabe64a1d49e030e9c`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Added the bounded Phase 10 deployed-fixture canary path inside existing
  Broad Test 3, preserving exactly seven broad functions. The canary now
  measures and validates both initialization source debits, the exact
  initialization rent debit, immediate Launch/Pool/Position/NFT/vault state,
  one later add-and-lock, later source debits, both confirmed slots and
  signatures, and the final locked state. Ordinary broad-suite runners reject
  inherited Phase 10 mode variables.
- `cargo +1.93.0 check --locked -p alignment-liquidity-tests --lib && cargo
  +1.93.0 clippy --locked -p alignment-liquidity-tests --lib -- -D warnings`
  exited `0` in tmux window `alignment-liquidity-v3:phase10-checks`.
  Persistent log/status:
  `.codex-logs/v3-phase10-static-checks.log` /
  `.codex-logs/v3-phase10-static-checks.status`; SHA-256
  `3b03ab261d1f2692164ad006febe4d7e9b13870d589aad02754cd397044c0cf9`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Rust format, all four affected shell syntax checks, and `git diff --check`
  also exited `0`.
- The first primary-canary tmux launch command exited `1` before creating a
  tmux window. Classification: local tool invocation environment. Narrow
  cause: `command -v anchor` did not resolve Anchor in the non-interactive
  shell, although the pinned repository tool remained present. Correction:
  use the existing explicit pinned path
  `/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor`.
  The smallest proof, that path with `--version` plus an executable-file
  check, exited `0` and printed `anchor-cli 1.0.2` /
  `PHASE10_PINNED_ANCHOR_PATH_OK`.
- The corrected primary canary command ran in tmux window
  `alignment-liquidity-v3:phase10-canary` against local commit
  `172767fd38f83c8ec7e9f009f3d2d79714215bc4`, tree
  `5a3cc0845ee3ab1c50213b98ca3759bb420e7494`, the final local ELF, canonical
  WSOL, and deployed fixture
  `tests/fixtures/cp_amm_live_deploy-428936648_capture-435283743.so`.
  It used only local RPC ports `33600`–`33700`, initialized no public-cluster
  Config, exited `0`, released every port, and printed
  `PHASE10_RELEASE_CANARY_OK`.
- The canary operational authority was the generated local-only public key
  `AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi`; production authority remains
  a deployment-time Alignment Controller authority PDA public key. The
  disposable base mint was
  `5WcE8o73vmsSZXeeWTLm3ty3fAJKCnBWRF6VuKUme5nu`; Launch, pool, position,
  position NFT mint/account, base source, base vault, and WSOL vault were
  respectively
  `H9Y1C6cEy7xUJsxJvxedDRBVpoQjCqVE29gUnSFrcBJ7`,
  `91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs`,
  `HZF9egPqGUmLF52an66y6BajqE1Zqb1Fn3MGnvahEP6o`,
  `HtQUFwadbsiVvKHtv5QdXhocM6UN4WzyGetPoq3LEHzh`,
  `BpUkMz72PHKGZA9enXVWGr4JYjyeuLEVtEWJmCgdWyUH`,
  `4FZ4HRqzomSBSooMTu8v63D7EGzJ5LtY8xytd8EAo6nd`,
  `9yznZPQRVzYmcAbRQ3DDwRpqqgcR21HhP6HAK4EmAhjZ`, and
  `75tUCEediusSBwkjbao8ruiPNKDu3PNngSaficrnAhYA`.
- Initialization signature
  `NUGADrTNKiWQ1p6kwbsDuDzBQK6YaqqAN81SjE4rLENztKU5tSnTp4DodHu6Cu6hQedNu6ZqnZVZfN2qSn2XmWb`
  confirmed at slot `20`. Exact measured base/WSOL source debits were
  `1,000,000` / `1,000,000`; exact measured rent debit was `22,606,080`
  lamports, below the `30,000,000` ceiling; and the authority retained
  `2,977,393,920` lamports, above the `500,000,000` reserve. Immediate
  Launch/Pool/Position/NFT/vault state matched every canary assertion.
- Later add-and-lock signature
  `65AJijtVUMKmsDDAg7s6n1pvvYqHoQvquXS4CrXJf8K3hdvPrBrcieeZxxbCFi51fFKyaGdsPS4GsAsuCKRhcLZY`
  confirmed at slot `21`. Exact measured base/WSOL source debits were
  `10,000` / `10,000`; authority lamports were unchanged by the later
  operation; vault coherence and zero surplus were preserved; and final
  permanent locked liquidity was `18,629,366,840,039,276,176,998,400` with
  zero unlocked and vested liquidity.
- Primary canary wrapper log/status:
  `.codex-logs/v3-phase10-canary-primary.log` /
  `.codex-logs/v3-phase10-canary-primary.status`, SHA-256
  `bab9b1e5de9cd365f0a43c98df90240cd54c38e76785b9d2ff10045bb16c3d17`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime directory `.codex-logs/v3-phase10-canary.Q45A9Q` contains validator,
  test, and status SHA-256 values
  `47c6edfec07123f786c3ee537a0f0bb9688da8a4a6f9b1c93ac4cc25226b3603`,
  `a0ab379e7421f7bc63d38b52f62a041dd81867e9f78b2fa1f0173481aa0b8332`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Added the initial `RELEASE.md` machine-readable and operator-readable
  package with program/artifact identities, production and local-canary
  authority roles, funding values, the initially enumerated derivations,
  bootstrap and instruction interfaces, events, postconditions, diagnostics,
  resource envelope, canary sequence, and primary result. Added
  `scripts/verify-phase10-release.sh` to check those initial values. The later
  independent review identified and corrected omitted derivation details,
  frozen pool configuration, parameter scope, and stronger evidence binding;
  therefore this entry describes the preliminary package only.
- `bash scripts/verify-phase10-release.sh` exited `0`, printed
  `PHASE10_RELEASE_MANIFEST_OK` and `PHASE10_RELEASE_PACKAGE_OK`, and confirmed
  local ELF SHA-256
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`,
  IDL SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`,
  and deployed-fixture SHA-256
  `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb`.
  Preliminary commit `d9cc37f087d1fd73923a86e99e9e247574a0e642`
  `RELEASE.md` / release-validator SHA-256 values are
  `4a275335fa069d71f73261dfe07740aeaae3cc7cc72bb679778ef79652c6c3ff`
  /
  `3abb2b9ff06da405e2d128baea3841da02aab3caebc55c48b50591eb8a23c99d`.
- The release-package document audit and static package validator both exited
  `0`. Logs
  `.codex-logs/v3-phase10-release-doc-audit.log` and
  `.codex-logs/v3-phase10-release-package.log`, plus package status, have
  SHA-256 values
  `b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`,
  `c77d2266804c81a3fc0c6167b46d63a8fbdc8cc32064ffaa021756638967772b`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed the initial Phase 10 release package locally as
  `d9cc37f087d1fd73923a86e99e9e247574a0e642`, tree
  `57eca3f0365eff0db3a83f472e198643d2440652`, with the required author and
  committer identity. No Phase 10 publication action occurred.
- The primary-key local canary reran on that preliminary release commit and
  exited `0`. Outer log
  `.codex-logs/v3-phase10-canary-release-commit.log` has SHA-256
  `c375832c32aae2008890f342feb11cfd600aeb38dfd601f2f2116432ff79855c`.
  Runtime `.codex-logs/v3-phase10-canary.BIZrbB` validator, canary, and status
  SHA-256 values are
  `179e7330e46398ced64bafb97f508e8637d092f78857ee47526c66fde2faad85`,
  `d419c73efe8ec56d4c8e2253edad7404cb2c4ce4ec4d2a4ac7f95fa25d63338a`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  It measured the same `22,606,080`-lamport rent debit,
  `2,977,393,920`-lamport remaining balance, `1,000,000` / `1,000,000`
  initialization debits, and `10,000` / `10,000` later debits; its confirmed
  slots were `10` and `11`.
- The complete development-worktree canonical verifier on that commit exited
  `0`. Log `.codex-logs/v3-phase10-canonical-d9cc37f.log` has SHA-256
  `ab7f3b60ed9aaa28b776da7a9a764edcf850edb90573f9b54792e329e26aebbe`;
  its status-file SHA-256 is
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  It passed all `23` gates, `50` production tests, `11` support tests, the
  exact seven source-fixture tests, the same seven deployed-fixture tests, and
  all `14` metric rows. Minimum compute and transaction-size headroom were
  `7,722` and `1,314` basis points. Metadata, metrics JSONL, and metrics-summary
  SHA-256 values were
  `9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
  `927f6e0425e210ae4fa1c5f9b864964ff4de733808cda08d2af507968a4a61a9`,
  and
  `c10875da0137cefafd9c03b2bfaab3cd9b21f6d57314d50e115cce040d6b26cd`.
  Its integrated generated-key canary used public key
  `Eiawd74kA2BJRboh3bE4YDb3Nqn9Tc8JscS71YYoqfvL` in runtime
  `.codex-logs/v3-phase10-canary.900S2n`; validator/canary/status SHA-256
  values were
  `f1ee3c07acb7c21f7e986914fbac73c541b5afcf24861776108066addfde8606`,
  `d3476dede27d05441e67e4e62e385b6788aa349d27a827346ac0a1fbff6ef8d8`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  It measured the same exact rent, remaining balance, and source debits, with
  initialization/later slots `10` / `11`.
- A fresh clone of the same preliminary commit and tree ran the canonical
  verifier from
  `.codex-logs/v3-phase10-clean.dat6fl/repository` and exited `0`. Canonical
  log/status SHA-256 values are
  `345fd4ab664bad9cec674de835fbaa026fa57ce163f44c239dcc3e463e407a79`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime metadata, metrics JSONL, and summary SHA-256 values are
  `6d4e585a870b8324d9f8cc362913d2c844ff0c2f0afb8121716bfa0cab990ce9`,
  `a62b2893ceee0b1b8953ad0fc307b2041ca7e62ed51eea5f221d8ac1ac9c0253`,
  and
  `9aa1b642ddbba02fb7580b2b81c0fdedf460981c65debda6eb27e552a0e6c2db`.
  Its exact verifier runtime was
  `.codex-logs/v3-phase10-clean.dat6fl/repository/.codex-logs/v3-final-verification.kQXVwp`.
  It passed the same `23` gates, both exact seven-test fixture suites, all
  `14` metric rows, both headroom requirements, its generated-key local
  canary, and port release. This evidence is preliminary because the following
  independent review required tracked release-package corrections.
- Independent Phase 10 release and canary review of the preliminary commit
  found one High release-manifest completeness item, four Medium
  release-evidence/verifier completeness items, and five Low canary/verifier
  completeness items. The exact corrections are: include Config in the
  protocol-authority seed description; include wrapper ProgramData, WSOL
  badge, pool authority, and event authority derivations; record the complete
  frozen pool configuration and distinguish local-canary market values from
  release authority values; require Python assertions to remain enabled;
  compare generated and committed IDL bytes; bind the exact primary canary
  result and its retained or shallow history; emit and validate a public-only
  result file for each fresh canary; require an eligible provided local key
  file to be untracked, ignored, non-symlink, and mode `0600`; propagate a
  port-release error; and repeat final Launch/Pool/Position/NFT identity
  assertions after the later operation.
- The first focused release-validator run after those edits exited `1`.
  Exact command: `bash scripts/verify-phase10-release.sh`, following both
  `bash -n` checks in the same shell cell. That first interactive run did not
  create a persistent log; its exact terminal result was Python
  `KeyError: 'config'`.
  Classification: release-evidence consistency. Narrow cause: the strengthened
  validator required exact primary-canary Config and protocol-authority
  fields, but the manifest had not yet included those two public addresses.
  Correction: add both exact addresses to the primary result. The smallest
  rerun then exited `0`.
- The corrected focused command ran both Phase 10 shell syntax checks, the
  static release validator, the assertion-enabled negative check, and the
  inherited-result negative check. It exited `0`, printed
  `PHASE10_RELEASE_MANIFEST_OK`,
  `PHASE10_RELEASE_PACKAGE_OK`, and `PHASE10_FOCUSED_STATIC_CHECKS_OK`, and
  confirmed that `PYTHONOPTIMIZE=1` and a caller-supplied canary-result path
  are rejected. Log/status SHA-256 values are
  `3fe865f41cf46f3287e29d0782242076fd9fa64d416aba49934ed86b80975d51`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`;
  both rejected-command logs are intentionally empty and each has SHA-256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
  Rust formatting also passed. The updated integration-harness SHA-256 is
  `54a6d8db575b3912b9f144aa5cdbb2796aedc1ffc4619c737a6e04690c41396f`,
  and both Phase 6 integrity literals now use that exact value.
- The corrected release manifest now distinguishes every UTF-8 seed from every
  public-key seed, includes the four fixed derivation bumps, records exact
  operator-approved versus local-canary-only argument names, and records the
  complete frozen fee, activation, dynamic-fee, pool-layout, and token-program
  configuration. The release validator binds those values to instruction
  arguments, funding arithmetic, the production fee source, both generated
  and committed IDL bytes, primary canary literals, and an optional
  public-only fresh-canary result.
- `cargo +1.93.0 check --locked -p alignment-liquidity-tests --lib` and
  `cargo +1.93.0 clippy --locked -p alignment-liquidity-tests --lib -- -D
  warnings` both exited `0` in tmux window
  `alignment-liquidity-v3:phase10-corrections` and printed
  `PHASE10_REVIEW_CORRECTION_RUST_OK`. Log/status SHA-256 values are
  `7c15425f8e0b5bd5c8bb1341fb765d87165a63b8c5e384ddfd752c8433e063b2`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Committed the corrected Phase 10 release package locally as
  `14700bf7c03a0fbedd639361099fb4f1bdacb7ff`, tree
  `1b134c094579db8b5654e34f35a38e8659dd3bf8`, parent
  `d9cc37f087d1fd73923a86e99e9e247574a0e642`, with exact author and
  committer `gr777dt <302641503+gr777dt@users.noreply.github.com>`. The commit
  changed only `RELEASE.md`, `STATUS.md`,
  `scripts/verify-phase10-release-canary.sh`,
  `scripts/verify-phase10-release.sh`,
  `scripts/verify-phase6-deployed-suite.sh`, and
  `tests/src/meteora_integration.rs`. The post-commit worktree was clean.
- Ran the review-corrected local canary from that exact clean commit using the
  ignored, untracked, non-symlink, mode-`0600` local key file
  `.codex-logs/v3-phase10-canary-authority.ILlkVb/authority.json`. Only its
  public key
  `AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi` appears in tracked release
  evidence. The production operational authority remains a deployment-time
  Alignment Controller authority PDA public-key input.
- The corrected canary exited `0`, printed
  `PHASE10_RELEASE_CANARY_OK`, and released all validator ports. It verified
  exact commit `14700bf7c03a0fbedd639361099fb4f1bdacb7ff`, tree
  `1b134c094579db8b5654e34f35a38e8659dd3bf8`, wrapper program
  `EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv`, Meteora program
  `cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG`, deployed-fixture capture
  slot `435283743`, and fixture SHA-256
  `16eeb0c2f116a0b43849f8de2422c915fea2e35d47fbe3bf705cb95570f1ebfb`.
  The measured initialization rent debit was exactly `22,606,080` lamports,
  below the `30,000,000`-lamport ceiling. The `3,000,000,000`-lamport
  prefunding target exceeds the ceiling plus the `500,000,000`-lamport
  reserve, and the authority retained exactly `2,977,393,920` lamports.
  Initialization measured exact base/WSOL source debits of
  `1,000,000` / `1,000,000`; the later operation measured exact base/WSOL
  source debits of `10,000` / `10,000`; final locked liquidity was
  `18,629,366,840,039,276,176,998,400`.
- Corrected-canary initialization signature
  `2tD2wA4NCxrtshvorcX9MWyXsKveRuNc8WdVYvvVGWySfeEsHoWBnnJYXAxAj5Pz7uQ2CKdUKN3udQJGrgfUBNXC`
  confirmed at slot `20`; later-operation signature
  `5ZzriqYYgsGqDcvE3foa76dipNPhNvtaKVDxGKUUwirVc7tT4fBC1jAdA2uAMLXmGncJjby7QsX6mUZqXrwNUBAG`
  confirmed at slot `21`. Exact public addresses were Config
  `522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a`, protocol authority
  `6zdt5QKZiy2S5ZZWYREhYhLstWYMCp2KgMgR8VSbpssN`, base mint
  `5WcE8o73vmsSZXeeWTLm3ty3fAJKCnBWRF6VuKUme5nu`, Launch
  `H9Y1C6cEy7xUJsxJvxedDRBVpoQjCqVE29gUnSFrcBJ7`, pool
  `91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs`, position
  `HZF9egPqGUmLF52an66y6BajqE1Zqb1Fn3MGnvahEP6o`, position NFT mint/account
  `HtQUFwadbsiVvKHtv5QdXhocM6UN4WzyGetPoq3LEHzh` /
  `BpUkMz72PHKGZA9enXVWGr4JYjyeuLEVtEWJmCgdWyUH`, base/WSOL sources
  `4FZ4HRqzomSBSooMTu8v63D7EGzJ5LtY8xytd8EAo6nd` /
  `5kWrJitzjaHujeNZ6szWmqSkWBScwWdWoKEyRxDVbRgK`, and base/WSOL vaults
  `9yznZPQRVzYmcAbRQ3DDwRpqqgcR21HhP6HAK4EmAhjZ` /
  `75tUCEediusSBwkjbao8ruiPNKDu3PNngSaficrnAhYA`.
- Corrected-canary outer log/status are
  `.codex-logs/v3-phase10-corrected-canary.log` /
  `.codex-logs/v3-phase10-corrected-canary.status`, with SHA-256
  `0bd7fcda4d034e238121add91c6e8af7a133ae1cb6fef24d86d20f77bfbfbbef`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime `.codex-logs/v3-phase10-canary.VGZ8i4` validator/canary/status/result
  SHA-256 values are
  `80e4a32c45748351a423bca55050809ec866e907ad37081730594f4d8efa3e08`,
  `4af73c08f95e2444aed11345b7d836185847325a52813c23325ca695fb4a8dde`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  and
  `f94f3a287f7cd8bc51a3fa8b2fde79d395d3fbd65685f5ba31c8c0c9c4e4eee8`.
  The public-only result JSON states `network: local Agave only`,
  `public_cluster_config_initialized: false`, and
  `private_key_material_present: false`.
- Committed the corrected-canary evidence record locally as
  `85ab081c03707b6d3d8d79d6fb97fdbef9a4472c`, tree
  `3ebe1a49f7b47fb43aaf616604d3d96b3c23e53d`, parent
  `14700bf7c03a0fbedd639361099fb4f1bdacb7ff`, with the required author and
  committer identity. Only `STATUS.md` changed in that commit, and the
  post-commit worktree was clean.
- The complete development verifier ran from clean checkpoint `85ab081c…` in
  tmux and exited `0`. Outer log/status
  `.codex-logs/v3-phase10-canonical-85ab081.log` /
  `.codex-logs/v3-phase10-canonical-85ab081.status` have SHA-256
  `3cda24d1f5765bbcb203b0759d94a166e579c3520e75ac8819776b20da23c422`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime `.codex-logs/v3-final-verification.YZ0hFQ` passed all `23` gates,
  all `50` production and `11` support tests, the exact seven source-fixture
  tests in `.codex-logs/v3-phase5-source.5pWOZ8`, the same seven
  deployed-fixture tests in `.codex-logs/v3-phase6-deployed.NOwTZT`, all
  `14` transaction-metric rows, both headroom requirements, its generated-key
  canary, clean-state checks, and port release.
- The development verifier's cargo-metadata, transaction-metrics JSONL, and
  transaction-metrics-summary SHA-256 values are
  `9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
  `2ef9278a4db0165b8a2bd52c6b4fd45e526511644b9fd0f1362c2f08795aaecf`,
  and
  `d6b25aea365c010828972daa390cbf1c0753b0df3f7935e989d3b64dfdb0a15f`.
  Minimum compute and size headroom were `7,722` and `1,314` basis points
  across exact profiles `source` and `deployed` and seven named scenarios.
  Generated wrapper ELF and generated/committed IDL SHA-256 values remained
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`
  and
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
- The integrated development canary used generated local-only public key
  `G9TT5pichLmYos8sdzK9hDJobbn2oYirVBH2NU5BJR7D` in
  `.codex-logs/v3-phase10-canary.Co9d6P`. Its validator/canary/status/result
  SHA-256 values are
  `646a91e3838aa39a9f8602b51420bda77f251d2ea890af0f445ce1a340f47e55`,
  `15419e439b5722cf45a5e1305c7cd79c7c1d7d1cd6f5204752fa5c49cb062500`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  and
  `54d0fcc8d8e409fbaf2a1ee2599d3bdc617e86666544b24fa1a2feca2d31a0ce`.
  Initialization/later signatures were
  `5zbFynETcgyaF3VfUxXWFj4y1E2HH6b4vYo4xPH19fCw76vqUjzkzfV9wqQx9g3ik2EDtMXgAyZddwgyW5T3DMGH`
  /
  `5T2TH9QGnK9e9Q3RdkiE6K7Bd6wLZT6Tzxfcor7ojdxCFXVdSgHLs9GPVgaYgEcM23WjxPEtZ21F44UqXKkT1jUA`
  at slots `10` / `11`; it measured the same exact rent, balance, debits, and
  final locked liquidity as the primary canary.
- To correct the primary-canary command transcription, the exact command now
  recorded under `Last verified command` reran the primary key on clean
  checkpoint `85ab081c…` using the actual
  `PHASE10_CANARY_KEYPAIR` and
  `PHASE10_EXPECTED_CANARY_AUTHORITY` inputs. It exited `0`, printed
  `PHASE10_RELEASE_CANARY_OK`, released its ports, and retained outer
  log/status `.codex-logs/v3-phase10-primary-85ab081.log` /
  `.codex-logs/v3-phase10-primary-85ab081.status` with SHA-256
  `98bbba9487596af6248d6e2817717ae8fe5f3686f851cedab6e30520e6e028b6`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- That explicit primary run used public key
  `AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi` in runtime
  `.codex-logs/v3-phase10-canary.0uzqa9`. Its validator/canary/status/result
  SHA-256 values are
  `91ff8029acd0396974d8f9fa02a723b065db5a32d605a6207d55e46eae807cb7`,
  `6f7f9413258c456eeda9c69ef7c97dd84cd84a9972409a77fec9e6bdf5d49576`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  and
  `ccb080710d8b9783c95a8480a20cd189c19356542d00ee19d56659901d76e4bc`.
  Initialization signature
  `2pWdL3SKjnCTr63hDuMd6fd1nrxxEGxUhs2xBAmUu3t6iY9zNCrt23kw25q1DhtMusVcTveThGBKFQwvPTWiziUJ`
  confirmed at slot `10`; later signature
  `5TWdkE685RYCWvArYyhJNZjv6jye5bYVoM2VT4ihf9ZqLPF3AZhMBRxifogL7T89yGc6KBucWYzp7WCUyCYtL84N`
  confirmed at slot `11`. The run measured `22,606,080` rent-debit lamports,
  `2,977,393,920` remaining authority lamports, initialization debits
  `1,000,000` / `1,000,000`, later debits `10,000` / `10,000`, and final
  locked liquidity `18,629,366,840,039,276,176,998,400`. Its exact public
  addresses match the primary result already recorded above.
- Audited the conditional `ACCEPTANCE.md` endpoint as `292/300` completed and
  `8/300` unchecked. Exact future-open ordinals are
  `177`, `178`, `194`, `196`, `199`, `230`, `253`, and `296`; they require
  exact-candidate hosted CI, its run ID, zero-incomplete/frozen claims, complete
  Phase 10/final reports, or CI after every review-driven change. A conditional
  reconciliation command exited `0` and printed
  `PHASE10_ACCEPTANCE_RECONCILIATION_OK`. Log/status
  `.codex-logs/v3-phase10-acceptance-reconciliation.log` /
  `.codex-logs/v3-phase10-acceptance-reconciliation.status` have SHA-256
  `81c9891f37d47ffa4c6ff74e435ec34a628134ddfcc686e75e2a2eb279614d5f`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  A normalized byte comparison against `HEAD:ACCEPTANCE.md` also exited `0`
  and printed `PHASE10_ACCEPTANCE_ONLY_CHECKMARKS_AND_COUNTS_OK`, confirming
  that the conditional form changed only the two summary counts and intended
  check marks. Independent review then confirmed that final clean-clone,
  review, and candidate-selection evidence must exist before those marks are
  retained. The tracked checklist was restored byte-for-byte to the current
  `0/300` checkpoint. Deferred-state log/status
  `.codex-logs/v3-phase10-acceptance-deferred.log` /
  `.codex-logs/v3-phase10-acceptance-deferred.status` have SHA-256
  `02ebe052ee296e2a3a871f8834da597fe132aae08ffc212c0490000aad4baead`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`
  and print `PHASE10_ACCEPTANCE_DEFERRED_OK`.
- Committed the corrected Phase 10 checkpoint record locally as
  `ad61c22bf7b832a1186a2c172cd5d83c00d14663`, tree
  `efc8f1923d1edc4fbdfd449467768cf3e7364c14`, parent
  `85ab081c03707b6d3d8d79d6fb97fdbef9a4472c`, subject
  `Record Phase 10 checkpoint verification`, with the required author and
  committer identity. Only `STATUS.md` changed in that commit, and the
  post-commit worktree was clean.
- The complete development command on clean checkpoint `ad61c22…` exited `0`
  and printed `METEORA_WSOL_CANONICAL_VERIFICATION_OK`. Outer log/status
  `.codex-logs/v3-phase10-canonical-ad61c22.log` /
  `.codex-logs/v3-phase10-canonical-ad61c22.status` have SHA-256
  `5f5603105e9e8922a88e1a6cd89e363bd35ad93a9bb282d437458b6630a10e97`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime `.codex-logs/v3-final-verification.KAZvxC` passed all `23` gates,
  `50/50` production tests, `11/11` focused support tests, the exact seven
  source-fixture tests in `.codex-logs/v3-phase5-source.8GpOUf`, the same
  seven deployed-fixture tests in
  `.codex-logs/v3-phase6-deployed.bRccHB`, all `14` metric rows, both headroom
  requirements, local canary, clean-state checks, and port release.
- The development checkpoint's Cargo metadata, transaction-metrics JSONL, and
  transaction-metrics summary SHA-256 values are
  `9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
  `9af4a2f1ad2e982a4c22041bdb59c6b7c3c702cb27211cd7c6127dd4ee7c8672`,
  and
  `61b296c21369a766cde980c7246a817de3e6b3f5d94f9a0fadd7fc4b3cdbc4e0`.
  Minimum compute and size headroom were `7,722` and `1,314` basis points.
  Its integrated canary used generated local-only public key
  `G82ViNRaAyMyukYvjRzgmQqeka1xdmyEcAy37Ptx9pHE` in
  `.codex-logs/v3-phase10-canary.T0Dww7`; validator, canary, status, and result
  SHA-256 values are
  `ca1d47aa243d568419516fcebffe23279f1883d111c0c6f739cc6c8e911d2ce9`,
  `9e36319ba51d0a3eaaef88a6b64e08fb126b2a681f0a906996303ca806aa6384`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  and
  `1332657104ba541eff32055f5532beaf0e0fde9840d9025134b7e2ef065a3ed4`.
  Initialization signature
  `4areKsgstXohmJCYRb9Ynq9LoZo6MVKsS5GK3kKqc8tk4js2SveBbPgYMi9wMmybsxB4FTAyZ4WjMMht8tDuWseR`
  confirmed at slot `10`; later signature
  `3uqR1qibwD79kiK2npPMNnukkRD77rdn4UgsKqAf4xziFXQFo7NWbEZhv6PwJCdvWo1C6smeSmSdCKj8yEeSr5uP`
  confirmed at slot `11`.
- A new clone at
  `.codex-logs/v3-phase10-clean-ad61c22.UqHydL/repository` checked out exact
  checkpoint/tree `ad61c22…` / `efc8f192…`, confirmed the required identity
  and clean state, and passed the complete canonical verifier. Outer
  log/status `.codex-logs/v3-phase10-clean-ad61c22.log` /
  `.codex-logs/v3-phase10-clean-ad61c22.status` have SHA-256
  `2fb3f8b163fce5a8b1ee60450615fc3e2f30be29ee7073c0d19cdd4c42697e75`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime `.codex-logs/v3-final-verification.tbX3m7` passed the same `23`
  gates, `50/50` production tests, `11/11` support tests, seven source and
  seven deployed tests, `14` metric rows, canary, clean-state checks, and port
  release. Clone Cargo metadata, metrics JSONL, and metric-summary SHA-256
  values are
  `b6850562b71eb3f2bed70d989f9cb8e6e63116bcfb07867dfc9d0df3a97d7c9c`,
  `6187288fe96fdb5c9aa3c30ca9075f00909c483446c4e463b447722a16d32c79`,
  and
  `8579e9e0e35c2a7d61c815cad19bf905d9d7477fb9b6ef92ef018e8fd1708939`.
- The clone canary used generated local-only public key
  `HfvpaZQe2qZBZH9RijyXz72W28uEqxYvDVqJXdpPUcBx` in
  `.codex-logs/v3-phase10-canary.KZPTDf`. Its validator, canary, status, and
  result SHA-256 values are
  `c68f482f3c720c5f6c6c32ade69607a033f94946eeab2767d17ce3066cf6b477`,
  `cffadc576fe7f3b3c4dc69381d296d96aa4fd60ddfefba1e14b70a3f5e84b203`,
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
  and
  `46cbda945f7d9d0739709e76e8279494d6ebb576506cfe84b9f1d2d94bbacc2b`.
  Initialization signature
  `3YxkyJm6pMxehWfssSyongbRgeGVcTU7hWzRcxa7RDp3YTdhheCfWtfPG6rUHCp7xmXqeR4QTmAgGyP81A2QYvsS`
  confirmed at slot `10`; later signature
  `4LxtX8VwkyiB8qyqg9XcD3Ge89dfU1p2Wh8boBmdpmewf51ykrCUTGK87U3WRZVGcAGjiLkxN3ffbyM6xhygkguY`
  confirmed at slot `11`. It measured the same `22,606,080`-lamport rent
  debit, `2,977,393,920`-lamport remaining balance, source debits, and final
  locked liquidity as the primary local canary.
- The artifact audit exited `0` and printed its success marker. Log/status
  `.codex-logs/v3-phase10-ad61-artifact-audit.log` /
  `.codex-logs/v3-phase10-ad61-artifact-audit.status` have SHA-256
  `ec97f78b6af326c13721d5e17b2a4e39cba69728f3de24462f609c9e13c6d198`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Development and clone wrapper ELFs are byte-identical at `699,664` bytes,
  SHA-256
  `e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`.
  Both generated IDLs and the committed IDL are byte-identical at `29,969`
  bytes, SHA-256
  `ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
  Stable metric fields match after excluding signatures and slots; both runs
  contain `23/23` gates, the same seven plus seven behavioral tests, exactly
  seven broad test functions, and one workflow file.
- The final checkpoint audit exited `0`. Log/status
  `.codex-logs/v3-phase10-ad61-final-audit.log` /
  `.codex-logs/v3-phase10-ad61-final-audit.status` have SHA-256
  `0c60322d6fa75e67c98313a3c3dc6b3c89f4ce0c06f2c392b5830b6c8ffb94a6`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  It confirmed the bounded seven-commit Phase 10 history through `ad61c22…`,
  ten acceptance-mapped changed files, required identities, one workflow/job,
  seven broad tests, `23` STATUS headings, then-current `0/300` deferred
  checklist, remote branch/main values, and no remote ref or tag containing
  the local checkpoint.
- Three independent final reviews found no release, canary, implementation,
  artifact, history, or publication-state mismatch. Each reported one Medium
  documentation finding: active `STATUS.md` still named `85ab081c…` and did
  not include the completed `ad61c22…` development, clone, artifact, and
  final-audit evidence. This current record corrects that finding. The
  status/acceptance review independently approved the `292/8` endpoint and
  the exact eight unchecked ordinals.
- The final acceptance reconciliation changed only checklist marks and the two
  summary counts relative to checkpoint `ad61c22…`. The corrected audit
  command
  `ruby .codex-logs/run-v3-phase10-final-acceptance.rb >
  .codex-logs/v3-phase10-final-acceptance.log 2>&1` exited `0` and printed
  `PHASE10_FINAL_ACCEPTANCE_OK`. Helper, log, and status SHA-256 values are
  `7c59799cef5db07241b8391f3bc2ba12f7880632ee469466935509fb2f18a9d8`,
  `8f399a1b48199e987301e439105cd2a917dfdbac7968c826edc8ec563944ec7d`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  It confirmed `300` total, `292` completed, `8` unchecked, open ordinals
  `177,178,194,196,199,230,253,296`, `23` status headings, seven broad tests,
  one workflow, and normalized checkmark/count-only changes.
- The first final-acceptance helper attempt exited `1`; failure log/status
  `.codex-logs/v3-phase10-final-acceptance.failure.log` /
  `.codex-logs/v3-phase10-final-acceptance.failure.status` have SHA-256
  `5c8f4ac1aefd1500969bc517eee12b48be9414d52ba9abe0acf01c8247fb6091`
  /
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Classification: local checklist audit helper. Narrow root cause: the local
  Ruby iterator did not provide `Enumerator#filter_map`. Correction: use
  `each_with_index` and an explicit array. The smallest rerun reached the next
  assertion.
- That first corrected helper attempt also exited `1`; failure log/status
  `.codex-logs/v3-phase10-final-acceptance.failure2.log` /
  `.codex-logs/v3-phase10-final-acceptance.failure2.status` have SHA-256
  `4053eb6cea9e5b77140432958f58cb290887066bed273a2b590f4dde03d7dd6c`
  /
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Classification: local checklist audit helper. Narrow root cause: the broad
  test counter expected obsolete `broad_test_*` names instead of the retained
  `test_1_*` through `test_7_*` names. Correction: count the exact seven
  retained function declarations. The final smallest rerun exited `0` with
  the result and hashes recorded above.

## In progress

- Commit this `292/8` acceptance and final current-state record with the
  required identity. Then run the complete development verifier and a new
  complete fresh-clone verifier on that exact local release-candidate commit,
  compare its artifacts, and perform a final read-only scope/history review.

## Remaining

- Finish the exact local-candidate development and fresh-clone reruns,
  artifact comparison, and final read-only audit. Exact-candidate publication,
  hosted verification and run-ID capture, final 22-field completion report,
  `300/300` acceptance closure, and freeze remain pending separate explicit
  authorization.

## Current blocker

No current Phase 10 implementation blocker exists. The local canary uses
public key `AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi` only for the disposable
local proof. It must not initialize a public-cluster Config and must not be
documented as the eventual production authority. The Alignment Controller
authority PDA supplies the production operational-authority public key at
deployment time. A local Phase 10 release-candidate commit is authorized.
Pushing that commit, opening a pull request, merging, tagging, or changing the
default branch is not authorized.

## Last verified command

```text
ruby .codex-logs/run-v3-phase10-final-acceptance.rb \
  > .codex-logs/v3-phase10-final-acceptance.log 2>&1
phase10_acceptance_code=$?
printf '%s\n' "$phase10_acceptance_code" \
  > .codex-logs/v3-phase10-final-acceptance.status
```

## Last verified result

The final acceptance command exited `0` and printed
`PHASE10_FINAL_ACCEPTANCE_OK`. It confirmed `300` total criteria, `292`
completed, `8` unchecked, exact open ordinals
`177,178,194,196,199,230,253,296`, `23` STATUS headings, seven broad tests,
one workflow file, and normalized checkmark/count-only changes relative to
checkpoint `ad61c22…`. Helper, log, and status SHA-256 values are
`7c59799cef5db07241b8391f3bc2ba12f7880632ee469466935509fb2f18a9d8`,
`8f399a1b48199e987301e439105cd2a917dfdbac7968c826edc8ec563944ec7d`,
and
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

Immediately preceding it, exact checkpoint `ad61c22…` passed complete
development and fresh-clone verification, the artifact comparison, final
history/scope audit, and three independent reviews. Both canonical verifier
runs passed all `23` gates, `50/50` production tests, `11/11` focused support
tests, the exact seven source-fixture and seven deployed-fixture tests, all
`14` metric rows, both headroom requirements, local canaries, clean-state
checks, and port release. Exact paths, hashes, signatures, slots, and artifact
identities are recorded under `Completed`.

Preceding Phase 9 commands also exited `0`. Hosted run `30213925614`, job `89824690052`,
completed successfully on exact branch
`agent/meteora-wsol-production-closure-v3`, exact commit
`e52a9ed8308a76ae2acc46d81e4ebba967c73e94`, and exact tree
`098b5b5071e379e769577c55d5d65c493fe89ee9`, with the required author and
committer identity. The job ran from `2026-07-26T18:04:18Z` through
`2026-07-26T18:17:53Z`. All setup and verification steps succeeded; the
failure-artifact step was skipped and the run has zero artifacts.

The hosted verifier passed exactly 23 gates, `50/50` production tests,
`11/11` focused support tests, the exact seven source-fixture tests, the same
seven deployed-fixture tests, all event assertions, all 14 transaction metric
rows, both headroom thresholds, clean-state checks, and port release. It
printed `FINAL_GATE_23_ALL_REQUIRED_GATES_OK` and
`METEORA_WSOL_CANONICAL_VERIFICATION_OK`. Minimum compute and size headroom
remain `7,722` and `1,314` basis points.

The evidence helper printed `PHASE9_HOSTED_EVIDENCE_OK`. Helper, evidence log,
evidence status, watcher log, watcher status, full log, final metadata, and
artifact metadata SHA-256 values are
`f1285bd68b098457ec763ca153bf05ecc7e0db72def66e7555575ba8118ed40e`,
`0425b46629cd6f00144c156a659dc0226f4ddff23c8362653c62de472506cd7f`,
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
`b1f57bfb4b00795fe69b56512b8d5f854709d6c5cf8ee089f56f28da79489170`,
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`,
`3fd30ad69d5814cc0a98dff92e3fb840be4c863e23797785462514318c16c2c9`,
`a15f83b003ca482e4549e98c4690aac4e6848740f9949d3679743abca719a20d`,
and
`244563f989470892c537c9a4622920af0d228ee4528f7d00c64a06d6cd95856c`.
The hosted Linux ELF SHA-256 is
`13bfdfc9c6c8107c3485058243d7e743cc31076a2e422866c532a384c0aa5a7e`.
Generated and committed IDL SHA-256 is
`ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
The final closure-status helper also passed exact local/remote state,
one-file scope, document counts, one workflow, zero artifacts, and every
recorded hosted evidence assertion. Its helper/log/status SHA-256 values are
`80de3289ec86407b2e6fe007ac5cc5be12de0d287e9c445ebba207db4b978370`,
`7467ef956f368ddf8cf6c9825ea18f9b121f2bef7321b6430272d8dc72574bc8`,
and
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
This result closes Phase 9.

Preceding complete development result: exact commit `5ae530c...` passed all
23 gates and both fixture suites. Log
`.codex-logs/v3-phase9-canonical.log` has SHA-256
`3b4bae51a1cb45a1ab5512ac6316a82bbe8c75846c9456219404fc567cf4d867`;
runtime `.codex-logs/v3-final-verification.4KuW8t` contains 14 passing metric
records with minimum compute and size headroom of `7,722` and `1,314` basis
points.

Preceding focused result: exact liquidity boundaries, all `50/50` production
tests, and all `11/11` support tests passed. Source-event result: exact
source-fixture Broad Tests 1 and 3 passed
with all initialization and later-liquidity event assertions. Log
`.codex-logs/v3-phase9-events-source-corrected.log` has SHA-256
`91c210c13d4fddf3067e583e99c7ca8fdbb7b83a3fb00aeb0670d1044ca23a5d`.

Preceding focused result: exit `0`; each corrected exact test selected and
passed one test, all `49/49` production-library tests passed, and all `11/11`
support tests passed. Log
`.codex-logs/v3-phase9-focused-corrected.log` has SHA-256
`3d0ce7d7522969f1f80963e44ef33d2476a2c31f74fb034d7a73047459cdad57`;
the status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

The preceding command-selection incident remains retained in
`.codex-logs/v3-phase9-focused.log`, SHA-256
`60ee24ea2119fb7448dadfd295b1fca01e77f65bc3f125104e344a733193387a`;
its status file contains `130`, SHA-256
`f5bde7eb9f6c71611dc5726e8aca3eb4eba3e386da49e0a4ed5c295a90a73a0d`.

Preceding hosted result: run `30210775920`, job `89816498892`, completed
successfully on exact branch `agent/meteora-wsol-production-closure-v3` and
exact commit `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`. Every required setup
and canonical-verification step passed, and the run has zero artifacts.

The persistent watcher, full log, final metadata, and artifact metadata
SHA-256 values are
`cd0076f7bbd4837f5c0c007640660c4788f70d60d10c32be92c9f2f915d846c8`,
`03c8ce5c718ba893080d3ec543084b695187ba8b343e0d6902e68af0e8daf48a`,
`17a8a128a0c21fd261060899a7c4caa789abffc89e9a7c92472770cf2971040f`,
and
`244563f989470892c537c9a4622920af0d228ee4528f7d00c64a06d6cd95856c`.
The exact hosted verifier results and runtime hashes are recorded under
`Completed`.

Preceding retained local canonical result:

Exit `0` on exact clean commit
`7ad99c28a8a6347a186a9172d97c95be7f97213f`, tree
`0cffa935da14123edd2f14d6913cdc3e5877b00f`, with exact author and
committer `gr777dt <302641503+gr777dt@users.noreply.github.com>`. All 23 gates
passed, including both exact seven-test fixture suites, all 14 transaction
records, headroom assertions, and the final diff check. Runtime directory:
`.codex-logs/v3-final-verification.iVY9Z1`.

Outer log/status SHA-256 values:
`ec3656ba6af7579e3da1e157874fd34fc09f97b1bb61aef23b3ac6a7e788885e`
/
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
Cargo metadata, raw metrics, and metrics-summary SHA-256 values:
`9c8d491959744cf2003ba08b1475f2313a21d50270b4878111557c4151211b4b`,
`197f74ebf8145fdf153aecfb7660e8c48a32e2b54dc333fddd964899f2f255dd`,
and
`ae8ac6dc5233f22e2b991e0449ebb3eb634ad30cfe02ac412a039777cef68405`.
The limiting compute headroom is `77.22%`; the limiting transaction-size
headroom is `13.14%`. The command printed
`FINAL_GATE_23_ALL_REQUIRED_GATES_OK` and
`METEORA_WSOL_CANONICAL_VERIFICATION_OK`.

Earlier hosted run `30209566482` failed only at the read-only Phase 3 command
recorded under `Completed`. Its exact checkout, tool installations, locked
fetch, Linux linkage, program/support tests, Phase 2, SBF/IDL builds, and first
Phase 3 runtime proof passed.

Preceding retained Phase 6 result:

Exit `0` on exact clean commit
`6fa5781c77a91af5013b4d14dff10315888ccb1a`, tree
`d18e0f013e9c486777a84a199c54251bdd5b0b06`, with exact author and
committer `gr777dt <302641503+gr777dt@users.noreply.github.com>`.

The complete Phase 4 prerequisite passed, then the same seven exact broad-test
functions passed serially against fresh source and second-fixture ledgers.
Both profile port ranges were released and the runner printed
`PHASE6_DUAL_FIXTURE_SEVEN_TEST_SUITE_OK`. The outer log
`.codex-logs/v3-phase6-dual-suite.log` has SHA-256
`5d4bbf95236e427ffd3ff6e76ea5847c0a79ce8715bb7994204626d5cfbcd2d9`;
the status contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
The final closure-evidence log
`.codex-logs/v3-phase6-closure-evidence.log` has SHA-256
`1f84fb7e04066812f04263aecc468fdf4ae0c5b29e12821230347645097d24c4`
and printed `PHASE6_CLEAN_DUAL_FIXTURE_EVIDENCE_OK`.

The source runtime was `.codex-logs/v3-phase5-source.QltNK6`; the second
runtime was `.codex-logs/v3-phase6-deployed.TWYsgH`. Every one of their
fourteen per-test status files contains `0`. Broad Test 1 produced exact
surpluses `0`, `0`, `0`, `1`, and `777,777` in each profile. Broad Test 7
produced exact locked liquidity `18444899399302180660838400` in each profile.
All exact per-test, validator, fixture, wrapper, IDL, helper, and port-check
hashes are recorded under `Completed`.

Preceding retained Phase 5 result:

Exit `0` on exact clean commit
`0dbd80411efb766889cfb6ef4463522dfde1d1c8`, tree
`7c5490c59bb48ec02caddba0126a0b475a07bf41`. The complete Phase 4
prerequisite passed, then all seven exact Phase 5 broad tests passed serially
against the fresh source-built fixture. The runner proved every exact named
test started once, every result reported `1 passed; 0 failed; 0 ignored`, and
the worktree was clean both before and after execution.

The outer log `.codex-logs/v3-phase5-source-suite.log` has SHA-256
`df57d3333e74b1f68cf467fd31bdd3cf05a18aa912cc09086c802170099157e6`;
the status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
The runtime directory is `.codex-logs/v3-phase5-source.rvlram`; its validator
log has SHA-256
`001b9f6099e8a04d9facb6342735807f0ef9a2b284d75bcaa2b84aeaa7f03ba0`.
The seven test-log SHA-256 values, in test order, are
`e41ea6700357157516fb73311dd24e59fa2ef651ccfdc20d4bed527407c2a453`,
`dc90c1d632747c3349b6e8060b92cc79882fc68b68ef1d3d6785b66ec4987f30`,
`be13ae448ae086b4dc4255f7d8425cbf7e4919d3f6d578a9946fb5ae557dbb6a`,
`7e690ad948a3496bce40b4250acd3508da79a310281213a6d1a50f61c5efd10f`,
`c3dc473449a112a132e78e2223ec4e33c16ea98f69a61a61d85726a7c0aa78c6`,
`306e324d39846e8abff1077370ecc55bc678ddbfc49060d438ed7d6fee694d39`,
and
`73522fbde7bf8b74f0f976f1919d462d720f95313e03043778e191ca957513ae`.
Every per-test status contains `0` and has SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
The observed test durations were `16.11`, `13.17`, `9.08`, `6.17`, `4.06`,
`6.57`, and `4.05` seconds.

The run used source fixture commit
`bdd8a1e355f484b3cff131578a662c560b97b72f`, tree
`7102a49d2324e84ac7c339b7f55e7d156b2dea72`, ELF SHA-256
`b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63`,
and IDL SHA-256
`77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7`.
The badge-required mint/account fixture SHA-256 values were
`83b67810450fb6a947b8b220ac5f21dec1fcb89034cc7041abb6d67e9b6215cd`
and
`bdffb3b6b8e28946475161f15cec3aeb99ac9e926360f0b58560d404683b637a`.
The runner and harness SHA-256 values were
`c007a19ea74abe6c900696b41c3d02587cece16fdbcaa9507ec931f5d1bcb263`
and
`347acf17697521c79cc6a35a340b61daffd6cfbdf91267f45b28eb964ee7539e`.
The 699,664-byte wrapper ELF has SHA-256
`e29fc1cbeb5ad0fe8ff881c333200dff9393a3cc887cd30ad800ffe2fa8767fc`;
the generated and tracked 29,969-byte IDLs are byte-identical at SHA-256
`ff7d43b2933f7e9d51868c94f9c08fc0191e3f20e7644f044849b404de1c792b`.
The prerequisite Phase 4 runtime directory was
`.codex-logs/v3-phase4-runtime.DWvvld`; its validator and Broad Test 1 log
SHA-256 values were
`6177603cf469c51f67da372c24059be79f2fda3b823a3daba23b442d2571b72c`
and
`d4c8389fcda337383dc9a8dc8e6a1105bdd57f5a8ce7cbe223bc934e6789a1a5`.

The complete integration-test library compilation also exited `0`, and the
integration harness still declares exactly seven broad tests. Its log is
`.codex-logs/v3-phase4-option1-integration-compile.log`, SHA-256
`563a2c794ae1eb6db150a4f68d3c3c57fe1e81251c888f8efd4d448fe60a333b`.
The status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

The focused fee command also exited `0`: `8/8` tests passed with `40`
filtered out. Its log is
`.codex-logs/v3-phase4-option1-fee-tests.log`, SHA-256
`48b6b8a9e0c99161f0adde534ed7ce65926a3f2387a2b084579511da0d6eafb2`.
The status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

The amended document proof also exited `0`. It retains the exact headings,
v3.0 titles and source hierarchy, WSOL constants, `300/0/300` checklist
counts, exactly seven broad test declarations, and clean whitespace/diff
checks. Its log is
`.codex-logs/v3-phase4-option1-docs.log`, SHA-256
`b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`.
The status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

The preceding local boundary check exited `0` and printed
`PHASE4_WSOL_VAULT_PREFUND_CHECK_OK reserve=2039280 prefund=2039281
expected_synchronized_surplus=1 error=MeteoraPostconditionFailed` and
`PHASE4_WSOL_VAULT_PREFUND_LOCAL_CHECK_OK`. It used:

- exact wrapper ELF SHA-256
  `3e4bfb4d049e5ed5533e8097c22937b2531c869f5d5b9c6dfd1f7bcb61c3e35d`;
- exact source-built Meteora ELF SHA-256
  `b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63`;
- temporary test-source SHA-256
  `80c0cfd60b658f9216b032cd77841f994ea6c710b7cdaaa4569abc15391b5d83`;
  and
- temporary source-diff SHA-256
  `088d50d646aae6461fc9b8743f589c2b3b7ddd66a655a40053df9747ec8f88cb`.

The result log is
`.codex-logs/v3-phase4-wsol-vault-prefund-check.log`, SHA-256
`9ac9016d500014bc0e26f4dfdd1c95ae5c8b3b9f19fdfbc51cc9c583451449eb`.
The status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
The local run script SHA-256 is
`4d1f7f8f8663ed309af5b27a272b36b3a54257325002887cf07fa06451df9c55`.
The validator log is
`.codex-logs/v3-phase4-wsol-vault-prefund.EtE2KW/validator.log`, SHA-256
`2953271d5103aefb6ce66c3c25d6c354e55dd84db92d18554f60355068dafc14`.
Ports `18899`, `18900`, and `29001` were free afterward. The tracked broad-test
source was restored byte-for-byte to SHA-256
`27d5d54608809f30e730c1b0a85909a2d2bf8d90f34bfc47c03710aefc144e98`,
and formatting plus `git diff --check` exited `0`.

The exact document/status check command
`bash .codex-logs/run-v3-phase1-docs.sh >
.codex-logs/v3-phase4-prefund-status-check.log 2>&1` also exited `0`. It
confirmed branch identity, `300/0/300`, exactly seven broad tests, v3.0 titles,
the source hierarchy, WSOL constants, the mandated status headings, and a
clean diff check. Its log SHA-256 is
`b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`;
the status-file SHA-256 is
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

The complete post-review Phase 4 verifier remains the last full verification
run. It exited `0` and printed `PHASE2_METEORA_WSOL_EVIDENCE_OK`,
`PHASE3_BOOTSTRAP_WSOL_VERIFICATION_OK`, and
`PHASE4_LIVENESS_IMPLEMENTED_GATES_OK`. It passed:

- formatting, locked metadata/check/build, strict workspace Clippy, and diff
  checks;
- `46/46` program library tests and `9/9` focused support tests;
- deterministic source/base/WSOL fixture regeneration;
- both Phase 3 bootstrap runtime cases;
- a byte-identical `698,216`-byte wrapper ELF and `29,969`-byte IDL;
- exactly seven broad test declarations; and
- Broad Test 1 and Broad Test 3 against a fresh source fixture.

The final log SHA-256 is
`6c0fc6d29f4dcca3f1826293a39c49c9a41c56be374b2a82cdebaabd85261140`.
The status file contains `0`, SHA-256
`9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
The final validator log is
`.codex-logs/v3-phase4-runtime.CnFVej/validator.log`, SHA-256
`157306133e8c46f85b728f4c0e6bf95522ca6d1a32c7666082475856fc5dbce4`.
The verified broad-test source SHA-256 is
`27d5d54608809f30e730c1b0a85909a2d2bf8d90f34bfc47c03710aefc144e98`.

Accompanying Phase 4 focused results:

- `cargo +1.93.0 test --locked -p alignment-liquidity --lib` exited `0`
  with `41` passing tests. Log
  `.codex-logs/v3-phase4-native-helper-lib-tests.log`, SHA-256
  `c0c8cf768114c85edbd4556728c0b0949b857dff8880116201d73909c7d1e9b1`.
- The first `cargo +1.93.0 fmt --all -- --check` exited `1` because one
  newly added line required standard formatting. Failure log
  `.codex-logs/v3-phase4-native-helper-fmt.failure.log`, SHA-256
  `52235130cd4646c1707ead6b392be37efa264a68cd82935d01be90cc0beb67d2`.
  After the local layout correction, the same command exited `0`; its empty
  success log has SHA-256
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- Native source/vault validation, five snapshot tests, strict library Clippy,
  and diff checks exited `0`. Logs:
  `.codex-logs/v3-phase4-native-validation-rerun.log`, SHA-256
  `14d162993b03b601a7ca1509600d96545753f33cd0a1d285098413f996d4df78`,
  and `.codex-logs/v3-phase4-snapshot.log`, SHA-256
  `ea3aeb21896ec66d52db8f31c08bbb62c5838c3da066b77741b7ea9ab8b1d522`.
- The Phase 4 Anchor build exited `0`. Log
  `.codex-logs/v3-phase4-anchor-build.log`, SHA-256
  `746bd8958254ece9121fe6f8bf90546c703f2376d7f154320fa2138857ce080a`.
- A flow formatting check exited `1` for one standard line wrap. Failure log
  `.codex-logs/v3-phase4-flow-fmt.failure.log`, SHA-256
  `212e938919de8bf487c85b8108aab0c76ecbf443c1a8fb6b3bf7eecb0f3c7753`.
  `cargo +1.93.0 fmt --all` corrected it, and the same check then exited `0`.
- The base-only source API rename produced one further standard import wrap.
  Its formatting check exited `1`; failure log
  `.codex-logs/v3-phase4-base-source-api-fmt.failure.log`, SHA-256
  `ffd7ce3e5cbd10d229093a79354add39abf97d6c3706be52edc25e3bcd72a1d2`.
  Formatting and the identical check then exited `0`.
- The first combined validation/snapshot compile exited `101` because the
  SPL Token state enum type came from a different crate path. Failure log
  `.codex-logs/v3-phase4-snapshot.failure-validation-account-state.log`,
  SHA-256
  `9780c8be5f57126e89cb5faba0a426d93221a2dc97779f5e0706b7ca049e2c49`.
  Using the matching legacy-account state type fixed the narrow cause; the
  focused snapshot rerun and final verifier passed.
- The token-support implementation had three narrow compile/Clippy
  corrections: an intermediate shared signature mismatch, use of a deprecated
  unchecked transfer helper, and an argument-count lint. The respective exit
  `101` log SHA-256 values are
  `5c0c4ff15dfc8f9d523e06ef4ae04a1e5b7085ebde617484afe466691e6c11c8`,
  `5054514162c88e03e288169a8aa18c4dc7e6d35bcfd080cdc9ad3096e1230b8e`,
  and
  `d9d249698c1875b32f4ae12543ba8c3c5aaaa7bf0d6f360cb147a131659c18c6`.
  `RawTokenTransfer` plus checked transfer dispatch resolved all three. The
  final exit-`0` log SHA-256 is
  `2226d4e84eb0d9c00f4acc60580be84d26689700777c381a59c0f45967820c7b`.
- The first Broad Tests 1/3 runtime command used a relative wallet path and
  exited `101`. Failure log SHA-256:
  `ddfccd70be07387f869aea00ccf0929dd71f48859012be6d2fe3e457b47320f7`.
  The absolute-path correction reached the tests.
- Six standalone one-lamport transfers then exited `101` because Agave
  rejected their under-rent final transaction state. Failure log
  `.codex-logs/v3-phase4-broad13-runtime-tests.failure-under-rent-transfer.log`,
  SHA-256
  `9a896e442c97d60844f60902a5e2a6ff38633aa919de163558f25c6e413b6513`.
  This was a test-ordering assumption, not a wrapper result. Placing those
  same transfers before initialization in one transaction resolved it; the
  focused pass log SHA-256 is
  `43b5c37efe294b7f2881821f3602a615704a24c512214f8a179f7690f53a4156`.
- The first Phase 4 verifier reached all Phase 3 gates, then exited `2`
  because two shell regular expressions were over-escaped. Failure log
  SHA-256:
  `dd863eb6425d666a600570a68b8f613aba0d5b5d8154673d8a8a9df8758ec82b`.
  Correcting the expressions fixed the narrow cause. Review then required
  exact filtered-test name guards and explicit rejection of inherited
  `RUSTUP_TOOLCHAIN`; the complete post-review rerun exited `0`.
- The first formatting check for the temporary local compatibility assertion
  exited `1` because rustfmt placed one assignment on a single line.
  Preserved log:
  `.codex-logs/v3-phase4-prefund-check-format.failure.log`, SHA-256
  `e61720d1b976f4e6b3be9d8ae93bc10f1071f7f1407f3f3095ab36e7db7fb328`;
  status-file SHA-256
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Classification: temporary test-source formatting. `cargo +1.93.0 fmt
  --all` corrected the line. The same check then exited `0`; its empty log
  SHA-256 is
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`,
  and its status-file SHA-256 is
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  The local check then exited `0`, and the test source was restored exactly.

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
- Verification parent checkpoint and tree:
  `ad61c22bf7b832a1186a2c172cd5d83c00d14663` /
  `efc8f1923d1edc4fbdfd449467768cf3e7364c14`.
- Parent: `85ab081c03707b6d3d8d79d6fb97fdbef9a4472c`.
- The exact checkpoint was clean for the complete development and fresh-clone
  verifiers, artifact comparison, final audit, and independent reviews.
- Relative to that checkpoint, this record modifies only `ACCEPTANCE.md` and
  `STATUS.md` to retain the reviewed `292/8` local endpoint and current
  evidence state.
- The commit containing those two record changes is the intended local release
  candidate. Its exact commit/tree are captured by the subsequent complete
  development and fresh-clone logs and reported in the local handoff without
  a further tracked self-referential edit.
- Current published and hosted-verified Phase 9 evidence commit:
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94`
- Current Phase 9 evidence tree:
  `098b5b5071e379e769577c55d5d65c493fe89ee9`
- Current Phase 9 evidence parent and reviewed correction commit:
  `5ae530c54a0122e79f34d5a5135246255f95d923`
- Reviewed Phase 9 correction tree:
  `5a7a66f80131677853cbe6cbc70aeb6a1e5182e0`
- Reviewed Phase 9 correction parent:
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`
- Current published and hosted-verified Phase 8 commit/tree:
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68` /
  `3d0ef876a9b416494c29cbf67584f3b71dfb5a93`
- Current explicit-wallet correction commit:
  `7ad99c28a8a6347a186a9172d97c95be7f97213f`
- Current explicit-wallet correction tree:
  `0cffa935da14123edd2f14d6913cdc3e5877b00f`
- Locally verified Phase 8 Linux-link correction commit:
  `2d3cf254a6292a77c0eb0ba98b7bf46914abaf20`
- Locally verified Linux-link correction tree:
  `7cc9fdac467b01e43ffdafda0e8b453469e6a3a9`
- Locally verified locked-fetch correction commit:
  `a47c9516e3042e3847a49a67c7dbdbc83e0e03d9`
- Locally verified locked-fetch correction tree:
  `d8bf2b391d105a182d8e8e7f0f8a290a8d7a37a9`
- Current upstream:
  `origin/agent/meteora-wsol-production-closure-v3`, resolving to exact commit
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94`.
- The Git remote ref and GitHub API resolve to exact Phase 9 commit
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94`. Hosted run `30213925614`,
  job `89824690052`, passed on that exact commit. Local HEAD is the unpushed
  Phase 10 evidence checkpoint identified above.
- Phase 8 published locked-fetch evidence-record commit:
  `141787ce8609569c77efbe6dcef252c56b107584`
- Phase 8 published evidence-record commit:
  `723c948f396e6c9d3e6ae0239f28beae9b4b23b6`
- Phase 8 locally passing workflow commit:
  `96336c611cbf6639dd744663fe0e3f3ad34d86ba`
- Phase 8 local evidence-record and first hosted-run commit:
  `268ba041947abe93a54de986ad8157243947307b`
- Phase 7 closure-record commit:
  `045fb63117ed9691ad12b20c66c51f4eb936bab8`
- Phase 7 verification commit:
  `36e463bffc815bc61128ce8c1d95dd2a5dfaf719`
- Phase 6 closure commit:
  `6fa5781c77a91af5013b4d14dff10315888ccb1a`
- Superseded initial Phase 6 closure candidate:
  `675eaed2fa236454dc0b01513a93918d34c33667`
- Phase 5 closure commit:
  `0dbd80411efb766889cfb6ef4463522dfde1d1c8`
- Phase 4 closure commit:
  `2f539ddd95583a172029036846800293d1561bc6`
- Pre-amendment Phase 4 implementation checkpoint:
  `9f775d9f31a8bc6346590e14f006227acfebeaa9`
- Remote: `https://github.com/gr777dt/alignment-liquidity.git`
- Public `main`: `4121271b4ba86f4e915a90da885f06494288a905`
- The v3 branch is published at
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94`. No pull request, merge, tag, or
  default-branch change has occurred.
- The Phase 8 workflow commit and its complete development and clean-clone
  evidence use exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- The Phase 7 closure-record commit uses exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- The Phase 7 commit and its complete development and clean-clone evidence use
  exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- The Phase 6 closure was committed with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- The Phase 5 closure was committed with exact author and committer
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`, and the worktree was
  clean before and after its complete verifier.
- Relative to hosted-verified Phase 8 commit
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`, local correction commit
  `5ae530c54a0122e79f34d5a5135246255f95d923` changes exactly eight tracked
  files:
  `STATUS.md`,
  `programs/alignment-liquidity/src/core/mint.rs`,
  `programs/alignment-liquidity/src/features/meteora/{fee,mod,validation}.rs`,
  `tests/src/meteora_integration.rs`,
  `tests/src/support/transaction.rs`, and
  `scripts/verify-phase6-deployed-suite.sh`. Status-only descendant
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94` records the complete Phase 9
  development and clean-clone evidence. Relative to that Phase 9 commit, the
  bounded Phase 10 history through `ad61c22…` changes exactly ten tracked
  files: `RELEASE.md`, `STATUS.md`, `scripts/verify-meteora-wsol.sh`,
  `scripts/verify-phase10-release-canary.sh`,
  `scripts/verify-phase10-release.sh`,
  `scripts/verify-phase4-liveness.sh`,
  `scripts/verify-phase5-source-suite.sh`,
  `scripts/verify-phase6-deployed-suite.sh`,
  `tests/src/meteora_integration.rs`, and
  `tests/src/support/transaction.rs`. The current record adds only
  `ACCEPTANCE.md` and `STATUS.md` changes relative to `ad61c22…`; it changes no
  fixture, workflow, IDL, lockfile, dependency version, or production Rust
  source.
- `shared_chat_transcript.txt` remains local-only and excluded through
  `.git/info/exclude`.
- Ignored logs remain under `.codex-logs/`.

## Files changed

- `AGENTS.md` — v3.0 working agreement, source hierarchy, fixed phase and
  verification rules.
- `SPEC.md` — complete frozen v3.0 product and execution specification.
- `ACCEPTANCE.md` — counted 300-criterion v3.0 checklist at the reviewed local
  endpoint of `292` completed and `8` unchecked. The exact open ordinals are
  `177,178,194,196,199,230,253,296`.
- `UPSTREAM.md` — exact completed Phase 2 Meteora, WSOL, source-fixture, and
  runtime evidence; Phase 7 transaction ceiling; and Phase 8 Linux
  Anchor/Agave/platform-tools hashes plus dated Anchor IDL toolchain.
- `STATUS.md` — exact branch, phase, implementation, verification, review,
  metric, and remaining-work records.
- `Cargo.lock`, `tests/Cargo.toml` — exact direct decoder dependencies and
  Linux-native test linkage through the existing `no-entrypoint` features on
  the three direct SPL program dependencies; versions and lockfile resolution
  remain unchanged.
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
- `scripts/verify-meteora-wsol.sh` — the Phase 2 form of the evolving
  canonical verifier; its evidence body is retained by Phase 7 in the
  internal `scripts/verify-phase2-evidence.sh`.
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
- `scripts/verify-phase3-bootstrap-wsol.sh` — canonical Phase 3 verification,
  including an explicit proof-local wallet for every Solana CLI command that
  requests one.
- `programs/alignment-liquidity/src/core/{errors,wsol}.rs`,
  `programs/alignment-liquidity/src/features/meteora/{accounts,fee,flow,snapshot,validation}.rs`
  — Phase 4 creation eligibility, native WSOL validation, tracked vault
  accounting, and exact surplus preservation.
- `tests/src/support/token.rs` and `tests/src/meteora_integration.rs` — checked
  donor transfers, WSOL synchronization/lamport support, the same-transaction
  six-account prefunding proof, exact initialization layouts/debits, and
  token/native-surplus later-add proof while retaining exactly seven broad
  tests.
- `scripts/verify-phase4-liveness.sh` — complete implemented Phase 4 gates
  against a fresh source fixture.
- `SPEC.md`, `ACCEPTANCE.md`, and `STATUS.md`;
  `programs/alignment-liquidity/src/features/meteora/{fee,flow}.rs`;
  `tests/src/meteora_integration.rs`; and
  `scripts/verify-phase4-liveness.sh` — the directly affected Option 1
  definition, implementation, five-case Broad Test 1 proof, focused checks,
  verifier evidence, and durable status record.
- `programs/alignment-liquidity/src/features/meteora/validation.rs`,
  `tests/src/meteora_integration.rs`, and
  `scripts/verify-phase5-source-suite.sh` — Phase 5 collision context, the
  final canonical-WSOL seven-test suite, and its fresh source-fixture runner.
- `scripts/verify-phase5-source-suite.sh` and
  `scripts/verify-phase6-deployed-suite.sh` — Phase 6 fixed source/second
  fixture profiles, identical seven-test execution, fresh ledgers, exact
  commit/tree/identity checks, fixture evidence, and explicit port-release
  results.
- `tests/src/support/transaction.rs` and
  `tests/src/meteora_integration.rs` — Phase 7 confirmed transaction metrics,
  exact transaction shape and headroom calculations, seven required scenario
  call sites, and restored all-account prefunding within exactly seven broad
  tests.
- `scripts/verify-phase2-evidence.sh`,
  `scripts/verify-meteora-wsol.sh`,
  `scripts/verify-phase3-bootstrap-wsol.sh`,
  `scripts/verify-phase5-source-suite.sh`, and
  `scripts/verify-phase6-deployed-suite.sh` — non-recursive Phase 2 reuse,
  all 23 canonical gates, exact metric validation, both fixture profiles,
  deterministic environment checks, robust source scan, and portable artifact
  size checks.
- `.github/workflows/meteora-wsol.yml` — the single Phase 8 workflow: one
  Ubuntu job, exact tool/action pins, checksum-verified Linux artifacts, one
  canonical verifier invocation, no restored cache, and restricted failure
  evidence retention.
- `programs/alignment-liquidity/src/core/mint.rs`,
  `programs/alignment-liquidity/src/features/meteora/{fee,validation}.rs` —
  Phase 9 focused proofs for all four TransferHook configurations, exact
  short/oversized/nonzero-padding badge rejection, and initial/later liquidity
  boundaries.
- `programs/alignment-liquidity/src/features/meteora/mod.rs`,
  `tests/src/support/transaction.rs`, and
  `tests/src/meteora_integration.rs` — Phase 9 public event-type contract,
  confirmed-record log retrieval, discriminator/count/payload validation, and
  exact initialization/later-liquidity event assertions inside Broad Tests 1
  and 3 while retaining exactly seven broad tests.
- `scripts/verify-phase6-deployed-suite.sh` — updated only for the exact
  changed broad-harness hash so the same seven functions and event assertions
  remain pinned for both fixtures.
- `STATUS.md` — Phase 8 hosted closure, Phase 9 review findings and hosted
  success, complete Phase 10 release/canary evidence, checkpoint development
  and clean-clone results, artifact hashes, reviews, checklist reconciliation,
  remaining publication requirements, and command incidents.
- `RELEASE.md`, `scripts/verify-phase10-release.sh`, and
  `scripts/verify-phase10-release-canary.sh` — Phase 10 release manifest,
  static release validation, local-only canary, exact public result, and
  cleanup checks.
- `tests/src/meteora_integration.rs` and
  `scripts/verify-phase6-deployed-suite.sh` — Phase 10 assertions inside
  existing Broad Test 3 and its updated exact dual-fixture harness hash,
  preserving exactly seven broad tests.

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

The Option 1 Broad Test 1 run measured runtime reserve
`R = 2,039,280` and passed every required initialization case:

| Case | `P` | Expected initial WSOL surplus | Observed |
| --- | ---: | ---: | ---: |
| zero | `0` | `0` | `0` |
| below `R` | `1` | `0` | `0` |
| equal to `R` | `2,039,280` | `0` | `0` |
| `R + 1` | `2,039,281` | `1` | `1` |
| larger above `R` | `2,817,057` | `777,777` | `777,777` |

Every case retained zero initial base-vault surplus, an exact
`1,000,000`-unit WSOL source debit, source-debit-only Launch cumulative
accounting, zero WSOL-vault unsynchronized lamport surplus, one position, and
full permanent locking. Preserved output:
`.codex-logs/v3-phase4-runtime.sfsGaY/broad-test-1.log`, SHA-256
`49330ba587eb26c0bd834d8f7ab91219cb0d18cf6888fc4c1b7fbcbca41f1308`.

Phase 3 production code now validates the exact canonical WSOL mint account,
owner, 82-byte initialized legacy layout, zero supply, absent authorities,
nine decimals, fixed token program, canonical source ATA, vault, badge
sentinel, and stored legacy profile at every applicable registration and
Meteora flow boundary. Phase 4 adds the remaining native-token-account backing
and harmless unsynchronized-lamport-surplus behavior.

## Base-mint fixture profiles

The seven-test source-fixture suite passes the required legacy SPL Token,
permissionless Token-2022, transfer-fee Token-2022, and badge-required
Token-2022 paths. The committed badge-required fixture mint and canonical
Meteora badge regenerate byte-for-byte. Phase 3 Launch registration captures
and stores the validated base profile. The same exact seven functions and
profile coverage also pass against the separately pinned second Meteora
fixture on Phase 6 closure commit `6fa5781c77a91af5013b4d14dff10315888ccb1a`.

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

The recorder and seven scenario mappings are implemented in the test harness.
The focused transaction-shape tests pass. The complete canonical verifier and
fresh clean-clone rerun produced the following identical stable values for
both pinned fixture profiles. Headroom values are exact basis points out of
10,000; confirmation slots and signatures are run-specific:

| scenario | CU used / requested | CU remaining / headroom | size / ceiling | bytes remaining / headroom | accounts | signers | writable | instructions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| secure Config bootstrap | 23,859 / 1,400,000 | 1,376,141 / 9,829 | 391 / 1,232 | 841 / 6,826 | 7 | 1 | 2 | 2 |
| permissionless Token-2022 initialization | 312,790 / 1,400,000 | 1,087,210 / 7,765 | 1,053 / 1,232 | 179 / 1,452 | 24 | 1 | 11 | 7 |
| prefunded initialization | 318,889 / 1,400,000 | 1,081,111 / 7,722 | 1,070 / 1,232 | 162 / 1,314 | 24 | 1 | 11 | 8 |
| normal add-and-lock | 172,921 / 1,400,000 | 1,227,079 / 8,764 | 845 / 1,232 | 387 / 3,141 | 21 | 1 | 9 | 2 |
| surplus add-and-lock | 172,921 / 1,400,000 | 1,227,079 / 8,764 | 845 / 1,232 | 387 / 3,141 | 21 | 1 | 9 | 2 |
| badge-required initialization | 273,805 / 1,400,000 | 1,126,195 / 8,044 | 968 / 1,232 | 264 / 2,142 | 24 | 1 | 11 | 2 |
| post-swap add-and-lock | 210,428 / 1,400,000 | 1,189,572 / 8,496 | 845 / 1,232 | 387 / 3,141 | 21 | 1 | 9 | 2 |

The narrowest margins are the prefunded initialization at
`7,722` compute-headroom basis points and `1,314` size-headroom basis points,
both above the required `1,000` and `500`. The exact signatures and subject
addresses for all 28 development/clone records are preserved in the
development and clone raw JSONL files and reproduced in
`.codex-logs/v3-phase7-closure-audit.log`, SHA-256
`799bb15c7a07626f4a27c0c3373f57b3d8ede5dc998771b994bc8833b8b77323`.
The complete correction run at
`2d3cf254a6292a77c0eb0ba98b7bf46914abaf20` reproduced the same stable values
in 14 additional source/deployed records. Its raw and summary files are
`.codex-logs/v3-final-verification.VYYyZt/transaction-metrics.jsonl` and
`.codex-logs/v3-final-verification.VYYyZt/transaction-metrics-summary.json`,
with SHA-256 values
`534ad584593e3e4744fa426f0d2ed9bce8a91d33d54e0711e1d8b14c5bd2366f`
and
`86133142a1b47e0c16344220faf3539aadeb8f042c38622f43021eb3f1a337e6`.
The complete explicit-wallet correction run at
`7ad99c28a8a6347a186a9172d97c95be7f97213f` again reproduced every stable
value in 14 source/deployed records. Its raw and summary files are
`.codex-logs/v3-final-verification.iVY9Z1/transaction-metrics.jsonl` and
`.codex-logs/v3-final-verification.iVY9Z1/transaction-metrics-summary.json`,
with SHA-256 values
`197f74ebf8145fdf153aecfb7660e8c48a32e2b54dc333fddd964899f2f255dd`
and
`ae8ac6dc5233f22e2b991e0449ebb3eb634ad30cfe02ac412a039777cef68405`.
The development canonical source-fixture signature and subject pairs are:

- secure Config bootstrap, slot `3`:
  `3k2uidHp1shi1JKFn4A5q2wVenJECXzmmoPZjbHAksAPsSBbWEHWs2fV3FRwpx9nNgNc64YZN7Scsthvy6ppqZoH`,
  Config `522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a`;
- permissionless Token-2022 initialization, slot `11`:
  `45TpsL9epEqW8pBEnVx8x2bb3stPZpUzJ9C4kiYxEsRNUtRYhAxhhnWx7RKBFh5cx45AirYG5nXqJ5sAcrD9PjgL`,
  pool `2XTztdf4qQWXLWejdEzKSJaz6HjpigrTM4HoYAELK8rt`;
- prefunded initialization, slot `33`:
  `2JjY8PGc6eVLjPSHS5bB3BnSpmNrfiXMxcSJfYUoDL6tcxgLGzwdj3hnQHodUtvwRQtVAzrKyziVhLNh3ojeBUoi`,
  pool `3z3vZDBcWhn5FxzdtbxXi3XzG6EphKJFvvWmppTx4NXq`;
- normal add-and-lock, slot `70`:
  `4Gi7p6yPjDgWjdH6vxpfqMH7utnJHwnTESUpywJRYKBCnzeKDyicskAKSFVrp6KYNfrhMDBnBtDFiGcwGMCGkKBu`,
  position `91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs`;
- surplus add-and-lock, slot `82`:
  `66v9FzbvSNF8EHVxVVUt74maFaAYYNJmpCC7DghyQFKfRGz7HTJfTXWnRXvM1DxvpaHMpzwozu5N2kFecYLZ7zTQ`,
  position `91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs`;
- badge-required initialization, slot `97`:
  `kLGR986qvhrzRYW2BzTs9tvSsMVegQ53ErLoCheJ7213tbb5M7s9gNf41rTsvda8mk19jwXmxxxExfuFejpPMiF`,
  pool `8Rn7pqAzprnysAJC3Koa8qKqqtGC3EadweNhsHGroquM`; and
- post-swap add-and-lock, slot `120`:
  `5qVUHnJrWQugy3cR52gEv5xMUNfLrTdUaqyRE8mywtq8cWzzRRejgYSAXjB6DKaTH4SebpswYZ14nsqC493mQFTJ`,
  position `BVvksVvPc8N88agJyFyPyZng5fJLtvJciH28RPxrrjzA`.

The development canonical second-fixture rows use the same stable values. Their
exact confirmation slots and signatures, plus all clean-clone rows, are in the
closure-audit log above. Every row records wrapper program
`EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv`. Phase 7 metric evidence is
complete.

The Phase 8 development and clean-clone reruns on commit
`96336c611cbf6639dd744663fe0e3f3ad34d86ba` reproduced every stable value
above. Their exact run-specific identifiers are:

| profile / scenario | development slot / signature | clone slot / signature | subject |
| --- | --- | --- | --- |
| deployed / badge-required initialization | `94` / `2SXJZ2tKKSJPQkwnC8hDxGRm4qoFgGkTx4PWRrtCRfSG2kEVdLsMBmYoo2sJx74jXfsD9ynV4q1wzDVVeeXRewp5` | `94` / `jHEZhueXDg3hQsBaNDEDX5jUw99RxsSxhqpExPGi4KqYjaj8evkxEq7mQJWXHXGb51rdF5XkwD4n91JHbqgWGik` | `8Rn7pqAzprnysAJC3Koa8qKqqtGC3EadweNhsHGroquM` |
| deployed / normal add-and-lock | `69` / `5Ub8CS3dXbqfvxgjugyHszNfT2BGFeU9EQxUvV6YzHa67wwfHxDUUNBSSJZaK4aRGgqQT4AiSAwGdcXyPSeVSKeF` | `71` / `42afuJkcze8Z14P3kHuMc7CYjBhc6C6ffeqqsRxgaEt7JqudixQvhNTcBndBx4vtPTnvrC7ATNG7iKc52FqjsGsa` | `91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs` |
| deployed / permissionless Token-2022 initialization | `11` / `3LaX8fnfDU92Y9ZvHQhQfjVdzxpLe5rkrHmBrsvAxe77EBPqkpVDr7peVogtKECWfx6Up8fspF62mQk6fJd7V4YH` | `11` / `3FcpNCTPSM32wYEh2chRhHobya8MXCQJpax3yXxi1YMJqais6Bd63SRVJXY1Sa9TY3iTT65mmtGbcF7B38dvpubR` | `2XTztdf4qQWXLWejdEzKSJaz6HjpigrTM4HoYAELK8rt` |
| deployed / post-swap add-and-lock | `117` / `5Jwd1nVoKzDztq4uXFLHn3PjSErnyXzjyQRNsjYe3dd17KmJFgVfw7ss2fTEE7p1zoeW5EFXe1y1neKb2BMgKSu4` | `120` / `5gqCURfwXKdqLZo5oKBgwinjvXdN7o4wi4sTgPW6Z523jfdxosfxL524aKCuUjvWYDtYpedWCJJ7qNBNLsLJ1rYm` | `BVvksVvPc8N88agJyFyPyZng5fJLtvJciH28RPxrrjzA` |
| deployed / prefunded initialization | `33` / `3nib85Nmo2rB4unyJRc2Z56pnd1d67WXRFxyDJdsr7avRRb2NyXdHvwQwR3ZjFAyg5iiEeQdcDGAgQnrV5vrz5Fo` | `32` / `fd7FuUWKmxzx59E2Tio5ADdqM2qwTcodNPBWfFb1GJweTAt3xyF21AWCQbqcGWNu3Pf9AFNmzrJpc39MeW15XkS` | `3z3vZDBcWhn5FxzdtbxXi3XzG6EphKJFvvWmppTx4NXq` |
| deployed / secure Config bootstrap | `3` / `2gCBcX243e5oxDS1q1kUFAp9BPPupRhNgjidoKXv5DiNXe1LtHdUppgNTpbcfTTjbJ6Nkk3Cz5yeDb2ykaQGnBsn` | `3` / `3RDKDHCSAHoC1TbNBFiLULjeD6c79pBmfdqdRuqWbuGqhUrGPhPahsoia6Q6RgRD6ZygtfJsu5oZN2ycCiaGFGBm` | `522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a` |
| deployed / surplus add-and-lock | `81` / `26jVFMZf133J9K57BvgZESkQn3X7hbuoY9jNMBSrfgZRHfVNJkxyx4fBksLFfNvQmenhvovP6NdsutcLoJXDmEGs` | `80` / `6yLb8yHp9ZdgVPTqTSwxxYf2gVPJmTuMztrUUCFjDRzankgzLHdno3aqnEhWmzQzw6aj512GyaNhn6DAJsSZqjq` | `91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs` |
| source / badge-required initialization | `96` / `2P5Muj6r6b8V2FsJWy2ZjbrH3jLaPpPWtH6aEfLTH5JLVJq66YGVqNEsqSFrTtGrSFPRP2ZNiyJF5WH8hmS9gVka` | `93` / `2yhYGfNwc5psvK5ZzMoY3o5QD5BJu6REFVgASU2G2zS37fmf2JCxgJuxiajnWiaqUWivy6uLVn7F9MxZYekTe3fT` | `8Rn7pqAzprnysAJC3Koa8qKqqtGC3EadweNhsHGroquM` |
| source / normal add-and-lock | `69` / `4kjoHNWFhmCNqX2vGRH98j9A23Tt9S2KtQWNB7dJ3bhL2pfvY2cSD4BPCSn7FEwJmsyi4AJ1ELKuMCfy6aCqYKv5` | `69` / `3ZRyH8naSN9HUEFVVhvoscvF6QUHrnoFywERW64QJsXTqpQhxD88YPJBjTr4xD7fkKRBK5qo7aznmKj6Ft4iVWsQ` | `91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs` |
| source / permissionless Token-2022 initialization | `12` / `2e5o48EXghZSCZRiGLbapKL7cPmxTizXPMnn5rrnpvexUHZAGbffNWKKoSh8moe3c31vRikuMX18wNrXoeo3qEjK` | `11` / `578vJY6VznaC8FDsPWdiAjXeNchi7TUyPA3p3PDsYCYR3sGUrpB9zp6Gi3UJhEbouVWMWWjkcGx42axwmgDfvLVR` | `2XTztdf4qQWXLWejdEzKSJaz6HjpigrTM4HoYAELK8rt` |
| source / post-swap add-and-lock | `119` / `2GDEZH86nkcmdRJLFfpoNwzD3TJT6bfiFJeHxm8Jsk38BkKA73NZVLuPCGByREK3YbT4REsNBAE7bc5Z6sBRZKk6` | `116` / `VJQuoK5dEgUooRbmv2yKCmyoLxNxhXsoRiaurC2Lf1V8XUYk8x1x8QBq9vDccsMwFeKroVkg1nmea2xsg64UaYM` | `BVvksVvPc8N88agJyFyPyZng5fJLtvJciH28RPxrrjzA` |
| source / prefunded initialization | `34` / `54arWCaGSw8kk5xDQnot88PZr3iTQGN7bvcWEwgHgJVeafVn2ZLByMmn1dEqCZ7j2YwZF8gLrt3StM1xmoiho5Cc` | `33` / `27VWmKA15tZkCbV9TgtphZjyB4wQMqityWVY6hVx57TBWogRaViwp2QLCEgd44EGWTdXng9wSPvXS3jFmhV6Pdax` | `3z3vZDBcWhn5FxzdtbxXi3XzG6EphKJFvvWmppTx4NXq` |
| source / secure Config bootstrap | `3` / `4fjxQFKMU7V69TU5EyThqYnmsSzkA8BXZKBS1NBpzVXj2p29kZY6KhhG7TD2bSYU4bNd567FWqk1iUHXr2Snuk45` | `3` / `4h3dudUb97FuzHdyqT1Zs3GiSEVMWJaKmySNmv6oFS8y2bCWQ8G1ry9zQ4bYj3o73VQZockKdnk7ffjMZ7s4nUZ9` | `522eYq37xfNsBW41zya4uX9EfVfff9sizcpmytkSdx6a` |
| source / surplus add-and-lock | `81` / `58WiZ1PCukf86Sb1CipDqWErrn6RQxL1teKHLUsvFL1Lsjwakwdq8Jm7Mi5XcRKuGhUhfzAmZHKmypXCNx8RiKus` | `80` / `59m9uFnhd6YxZyMEKG6Q24jRCcZxwifE3YaYKFAwgnK2eNX8wvFAtmLGosFd9gVBQ6Brbk8QssKHA2UvrMFbibZy` | `91LeiQEZ4t8geEPjne6WZXvjuFetzLrEC6KdAYMiTacs` |

The Phase 8 raw development and clone metric files have SHA-256 values
`4ea7558bed3e11bb2e319b434c81cc5abc1ebf03eb94f10417420bf6e87f37ba`
and
`b7c6544f6f13619a312dd10d1a61aa2ce55eee23ce87338f13e29958d513eeb5`.
The Phase 8 closure-audit log that compares all stable fields has SHA-256
`06c8e857df415697e3d7e24aa5070a94c02eac1a33f4a668b644fd4861bb3938`.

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

Phase 4 implementation and verifier review:

- Medium, resolved — the first later-add implementation retained only the two
  surplus numbers. It now retains complete tracked, physical, and surplus
  values through both post-CPI comparisons.
- Low, resolved — generic base-only validation helpers could have accepted
  WSOL if reused incorrectly. Both base-source and base-vault APIs now reject
  WSOL explicitly.
- Medium, resolved — the first Broad Test 1 proof used genesis-preloaded
  one-lamport accounts because standalone under-rent transfers are rejected.
  The final test instead puts six ordinary transfers before initialization in
  one transaction and passes against Agave `3.1.10`, satisfying the frozen
  transfer order without committed preload fixtures.
- Low, resolved — the first Phase 4 verifier could return success if a filtered
  test name stopped matching. It now asserts exactly one declaration for each
  selected test before execution.
- Low, resolved — the verifier did not make the known Anchor
  `RUSTUP_TOOLCHAIN` prerequisite explicit. It now rejects a nonempty inherited
  value before any build.
- The final read-only Phase 4 review found no unresolved Critical, High,
  Medium, or Low implementation/verifier finding. The complete verifier was
  rerun after every review-driven change and exited `0`.
- A separate read-only compatibility audit after the historical local
  `R + 1` result established the two consistent product choices before the
  user explicitly selected Option 1.
- The first complete Option 1 verifier command was:

  ```text
  env -u RUSTUP_TOOLCHAIN AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor bash scripts/verify-phase4-liveness.sh > .codex-logs/v3-phase4-option1-verifier.log 2>&1
  ```

  It exited `1` after all five Broad Test 1 boundary cases passed. Preserved
  failure log
  `.codex-logs/v3-phase4-option1-verifier.failure-marker-check.log`, SHA-256:
  `e6f2520aa3dfe3fd9a6c97c0db07a8dcc8c9e18fce172d914f373521a8757213`;
  status SHA-256:
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`;
  Broad Test 1 log SHA-256:
  `b9e6398845363365f264c9db259e4889b460968d0e23bc41b6c8aaf7c44efbc4`;
  validator log SHA-256:
  `686c769fd0db549427e824f6bcb13a268740c5471bfba8d39afd71d525132bb9`.
  Classification: verification-script implementation. Narrow root cause: the
  result check used a start-of-line expression, but the Rust runner prefixes
  the first emitted result with the test name. Correction: match the unique
  marker anywhere on its line. The smallest script-syntax and five-marker
  rerun exited `0`; its empty log SHA-256 is
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- The immediate post-exit port-bind check:

  ```text
  python3 - <<'PY'
  import socket
  ports = [18899, 18900, 29001, *range(29002, 29101)]
  for port in ports:
      for kind in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
          probe = socket.socket(socket.AF_INET, kind)
          try:
              probe.bind(("127.0.0.1", port))
          finally:
              probe.close()
  print("PHASE4_OPTION1_PORTS_FREE")
  PY
  ```

  exited `1` with `OSError: [Errno 48] Address already in use` immediately
  after validator exit. Classification: validator/runtime observation. Narrow
  cause: one recently closed binding had not yet become available to the
  no-reuse probe. No persistent log or file mutation occurred. The corrected
  smallest per-port diagnostic rerun seconds later found an empty failure list
  and exited `0`.
- The same exact per-port diagnostic immediately after the corrected complete
  verifier again exited `1` only for TCP port `18899`; preserved log
  `.codex-logs/v3-phase4-option1-ports.failure-transient.log`, SHA-256
  `dd5eb7e5bf5929cacd93cb29a1ac1ae43fa14ed51f3d5f00163dffe54d14e565`.
  Classification and cause are the same recently closed binding interval.
  The identical rerun after ten seconds exited `0` with an empty failure list;
  log `.codex-logs/v3-phase4-option1-ports.log`, SHA-256
  `37517e5f3dc66819f61f5a7bb8ace1921282415f10551d2defa5c3eb0985b570`.
- Independent Option 1 production review: no unresolved Critical, High,
  Medium, or Low finding. It confirmed the canonical pre-CPI `P` snapshot,
  runtime-derived and initialized-account-validated `R`, exact
  `max(P - R, 0)`, checked initialization-only
  reserve-minus-protocol-fee/physical-minus-tracked calculations, zero initial
  base surplus, checks before and after permanent locking, unchanged
  later-operation reserve-plus-protocol-fee accounting, exact later surplus
  preservation, and cumulative WSOL based only on measured source debit.
  `git diff --check` exited `0`; the review changed no file and reran no test.
- Independent Option 1 test/verifier review: no unresolved Critical, High,
  Medium, or Low finding. It confirmed all five table-driven `P`/`R` cases,
  exact rent contribution across all six creation accounts, runtime native
  reserve and final vault lamports, zero base surplus, exact synchronized
  WSOL surplus, source-debit-only Launch accounting, complete permanent lock,
  retained Broad Test 3 token/native-surplus preservation, exactly seven broad
  declarations, five unique result markers, error propagation, and validator
  cleanup. Read-only syntax and diff checks exited `0`; the review changed no
  file and did not rerun the complete verifier.
- The final document proof after both independent reviews exited `0`. It
  retained exact acceptance counts `300/0/300`, exactly seven broad tests, the
  required 23-heading status sequence, the frozen constants and hierarchy,
  and a clean diff check. Log
  `.codex-logs/v3-phase4-option1-final-docs.log`, SHA-256
  `b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`.
- The identical precommit document proof after recording the final verifier
  result also exited `0`; log
  `.codex-logs/v3-phase4-option1-precommit-docs.log`, SHA-256
  `b01c541de0811d914a9560a64e3b800bdbb2c7a39bc601b55f36fef392e955c6`.
- The complete post-review Phase 4 rerun exited `0` with all five Option 1
  cases and the later-preservation case passing. Its exact log and validator
  hashes are recorded under `Last verified result`; no correction was needed.
- Phase 5 runner-map inspection correction: one read-only composite inspection
  used `rg -n "..." . --glob '!target/**' --glob '!.codex-logs/**'`, placing
  both `--glob` options after the search path. That subcommand printed its
  usage error, while the composite shell cell exited `0` because later hash
  and JSON reads succeeded. Classification: read-only planning command. Narrow
  cause: option order. The corrected smallest command
  `rg -n --glob '!target/**' --glob '!.codex-logs/**' -- '...' .` exited `0`.
  No repository file changed and no persistent log was created.
- First complete Phase 5 source-suite command:
  `env -u RUSTUP_TOOLCHAIN
  AGAVE_BIN_DIR=/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin
  ANCHOR_BIN=/Users/statius/Desktop/alignment-liquidity/.tools/anchor-1.0.2/bin/anchor
  bash scripts/verify-phase5-source-suite.sh >
  .codex-logs/v3-phase5-source-suite.log 2>&1`. It exited `101` during the
  Phase 4 Broad Test 1 prerequisite. Preserved failure log
  `.codex-logs/v3-phase5-source-suite.failure-broad1-layout.log`, SHA-256
  `381844b2ddc29a8d8edd746e8c2efa5e3f7e1ed423e5fb5dda15a8aaba6eb008`;
  status SHA-256
  `39b8dc3fc8b44765c8e6f1adee04c5b465e555ab791cc42d0d9e810d5b64297c`.
  Classification: integration expectation. Narrow root cause: Broad Test 1
  retained the 178-byte transfer-fee vault-layout assertion after Phase 5
  changed its required base profile to permissionless Token-2022, whose vault
  is 165 bytes. Correction: derive the expected base-vault length from the
  actual base-mint extensions. A separate pre-execution review also corrected
  one mistyped badge-fixture SHA-256 literal in the new runner. Formatting,
  script syntax, diff, and the smallest compile check then exited `0`; the
  fresh runtime rerun is in progress.
- Phase 5 rerun orchestration correction: after preserving the failure log,
  `rm .codex-logs/v3-phase5-source-suite.status && tmux send-keys -t
  alignment-liquidity-v3:22 './.codex-logs/run-v3-phase5-source-suite.sh'
  C-m` exited `1` because the completed tmux window had already closed. The
  intended stale status file was removed; no repository file changed.
  Classification: local session orchestration. Narrow cause: the target window
  no longer existed. The corrected `tmux new-window -d -t
  alignment-liquidity-v3 -n phase5-source
  './.codex-logs/run-v3-phase5-source-suite.sh'` command exited `0` and started
  the rerun in a new window. No persistent orchestration log was created.
- Second complete Phase 5 source-suite command exited `1` after Broad Test 1
  passed and Broad Test 2 reached the exact canonical-pool collision. Preserved
  outer log
  `.codex-logs/v3-phase5-source-suite.failure-test2-code-format.log`, SHA-256
  `eb0dbe2b792b5e693460cead45663458771189cf36e1ee74e033b2074caf6cf7`;
  status SHA-256
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Broad Test 1 log/status SHA-256 values were
  `078717ffc920f98f45fe8a979505279b5a60d95b7ff812190b9b106c8a8f1f47`
  / `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`;
  Broad Test 2 log/status SHA-256 values were
  `f5b994288153d179df6b517f270350857dd0ae27b4f547a601fce37c820baa55`
  / `39b8dc3fc8b44765c8e6f1adee04c5b465e555ab791cc42d0d9e810d5b64297c`.
  Classification: test result rendering. Narrow root cause: the assertion
  searched the RPC client's rendered error for decimal text `Custom(6042)`,
  while that client renders the value in hexadecimal; the program log already
  contained `Error Number: 6042` and the exact collision message/address.
  Correction: assert the stable decimal error number from the program log.
  The ordered rerun will treat the exact Broad Test 2 log as the smallest
  affected result before continuing to Tests 3–7.
- Third complete Phase 5 source-suite command passed Broad Tests 1–3 and exited
  `1` in the WSOL-mint substitution row of Broad Test 4. Preserved outer
  log/status SHA-256 values:
  `c8810d65c5a18e25fbe2b27309931e9c3c632ee8612eedaf382ee7e742f2b88b`
  / `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Broad Test 4 log/status SHA-256 values:
  `d801b757f2e24259fd9f3e59e413ea7b7ea3a7daa91c7b699fb5c92e513b9cbb`
  / `39b8dc3fc8b44765c8e6f1adee04c5b465e555ab791cc42d0d9e810d5b64297c`.
  Classification: test fixture specificity. Narrow root cause: the alternate
  non-WSOL legacy mint used six decimals, so the account constraint returned
  the exact decimals result before the intended noncanonical-mint result.
  Correction: create the alternate mint with nine decimals so only its address
  differs. The ordered rerun will treat Broad Test 4 as the smallest affected
  result before continuing.
- Fourth complete Phase 5 source-suite command exited `0`. It passed all seven
  exact broad tests serially against the source fixture. The exact outer,
  validator, per-test, fixture, harness, wrapper, and IDL hashes are recorded
  under `Last verified result`.
- Phase 5 implementation review found one Medium item, now resolved: Broad Test 5
  retained the transfer-fee mint profile but did not yet assert the exact
  `1,010,000` gross source debit, `1,000,000` tracked pool reserve, and matching
  Launch cumulative base deposit after successful initialization.
- Phase 5 verifier review found two Medium items and one overlapping Low item,
  now resolved. The runner accepted Cargo exit `0` without proving each exact
  filter ran and passed one test; failure output was finalized only after all
  seven tests; and the successful pre-review run identified Phase 4 HEAD while
  testing uncommitted Phase 5 files. The correction must require the exact
  seven-name set, one passing execution per name, early runtime-directory
  output, available log/status hashes on every exit, tracked runner state, and
  `git diff HEAD --check`. The final closure run must execute from the clean
  Phase 5 commit.
- Final runner review found one additional Medium output-matching item. Tests 1
  and 7 print their evidence marker on the named-test line under
  `--nocapture`, so requiring that line to end in `ok` would reject their valid
  output even though the separate result line proves `1 passed`. The retained
  passing logs confirm this shape. Correction: require exactly one line
  beginning with the exact named-test prefix and retain the separate exact
  one-pass result-line check.
- The corrected matcher was applied to all seven retained passing logs. Every
  exact name had one named-test prefix and one exact one-pass result line; the
  check exited `0` and printed `PHASE5_SAVED_SEVEN_LOG_PROOF_OK`. Log
  `.codex-logs/v3-phase5-saved-seven-log-proof.log` has SHA-256
  `0258d00e98d251c4900e504e0a9bfa99da87b87e63206614b2682483d10f529b`;
  its status contains `0`, SHA-256
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The production-test and verifier corrections for those findings are now
  implemented. Their formatting, shell syntax, HEAD diff, and seven-test
  declaration checks exited `0`; runtime confirmation and the final clean
  source-suite rerun remain pending.
- The first focused post-review Test 5 helper command was
  `bash .codex-logs/run-v3-phase5-test5-review.sh >
  .codex-logs/v3-phase5-test5-review.log 2>&1`. The broad test itself passed
  `1/1` in `5.30s` and its status contains `0`, but the helper exited `2`
  while checking the passing output. Preserved outer log/status SHA-256 values
  are
  `2481c805f6af0eaaae6bc25c39e6397477388155b15bc32f03708bc5b774bad4`
  /
  `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3`.
  Runtime directory
  `.codex-logs/v3-phase5-test5-review.HDd9Ce` contains validator/test/status
  SHA-256 values
  `55c8138c3c82a368b6d814b222da65c2d40dbeae29cb56004a2eeb39b7582c60`,
  `ec15148330276d2b88d9bd037598a670096f044843a4c0bf467481ab725e630d`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Classification: verifier output matching. Narrow root cause: both new
  ripgrep expressions used two backslashes before literal dots inside
  single-quoted shell strings, so they did not match the ordinary Cargo output
  and supplied an empty integer operand. Correction: use an exact fixed-string
  match for the named test line and single-backslash regex escapes for the
  result line, then rerun only Test 5.
- The corrected smallest saved-log matcher check exited `0` and printed
  `PHASE5_RESULT_MATCH_CORRECTION_OK`. The focused Test 5 rerun then exited
  `0`, passed `1/1` in `5.23s`, and printed
  `PHASE5_TEST5_TRANSFER_FEE_ACCOUNTING_OK`. Outer log/status SHA-256 values
  are
  `1c961d6641a53284c6a93421fed6c5d9d68ef1770cfc717ddfaf55e6e4ce2efb`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  Runtime directory
  `.codex-logs/v3-phase5-test5-review.UENFzM` contains validator/test/status
  SHA-256 values
  `72f3c3e4ac31c5652fc484c7e6750b4d09a1101d7683ec29691757461abe1c62`,
  `719fad2f9aa5d6f032be9b6890bc68bb83261069950420b067a7938c344c53e4`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The immediate focused-run port check exited `1` only for TCP port `32800`;
  all other checked TCP/UDP bindings were available. Classification:
  validator/runtime observation. Narrow cause: the recently closed RPC
  binding was not yet available to the no-reuse probe. No persistent log or
  repository mutation was created. The identical smallest check must be
  repeated after the binding becomes available.
- The immediate identical retry also exited `1` only for TCP port `32800`.
  `lsof`, process, and socket-state inspection found no listening validator or
  retained process. Classification and narrow cause remain the recently closed
  TCP binding interval. No persistent log or repository mutation was created.
  The same complete TCP/UDP port check after ten seconds exited `0` with an
  empty failure list. Its log/status SHA-256 values are
  `250f7d5ab1899b5b8c67375930c5aa08064b7bbcf1fcfb8c1fd69f73daf0da6d`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The final independent Phase 5 implementation/test review reported no
  unresolved Critical, High, Medium, or Low finding. It confirmed the exact
  transfer-fee gross/net/cumulative accounting, separate later base and WSOL
  rollback rows, exactly seven broad declarations, collision context, runner
  execution/evidence logic, and the focused Test 5 `1/1` result. Its read-only
  diff, syntax, declaration-count, and evidence checks passed; it changed no
  file and ran no long test.
- The final independent runner review reported no unresolved Critical, High,
  Medium, or Low finding after the named-test-prefix correction. It confirmed
  exact seven-test proof, failure evidence and original exit preservation,
  cleanup on both paths, fixture identities, artifact hashing, and tracked
  clean-tree checks at both ends. Current runner SHA-256:
  `c007a19ea74abe6c900696b41c3d02587cece16fdbcaa9507ec931f5d1bcb263`.
- During that final runner review, the exact read-only command
  `bash -n scripts/verify-phase5-source-suite.sh && git diff HEAD --check &&
  git ls-files --error-unmatch scripts/verify-phase5-source-suite.sh &&
  printf 'branch=%s\nhead=%s\n' "$(git branch --show-current)" "$(git rev-parse
  HEAD)" && git status --short && rg -n '^#\[test\]$|^fn test_[1-7]_'
  tests/src/meteora_integration.rs` exited `1` at `git ls-files` after the
  preceding syntax and diff checks passed. Classification: review-state check.
  Narrow cause: the new runner is intentionally untracked until the Phase 5
  commit. Correction: include it in the exact Phase 5 commit, then execute the
  clean closure run. Later separate read-only checks passed; no file changed
  and no persistent log was created.
- The final precommit formatting, verifier syntax, document proof,
  `300/0/300` acceptance count, exact-seven-test count, heading-order, and HEAD
  diff checks exited `0` and printed `PHASE5_PRECOMMIT_STRUCTURE_OK`. No
  persistent log was created.
- Post-closure evidence lookup
  `phase4_dir=.codex-logs/v3-phase4-runtime.DWvvld; shasum -a 256
  "$phase4_dir"/validator.log "$phase4_dir"/*.log "$phase4_dir"/*.status
  2>/dev/null || true` encountered zsh `nomatch` for the absent `*.status`
  path. The surrounding read-only composite completed later commands and
  exited `0`. Classification: evidence lookup. Narrow cause: an unguarded
  optional zsh glob. Correction: `find
  .codex-logs/v3-phase4-runtime.DWvvld -maxdepth 1 -type f \( -name '*.log'
  -o -name '*.status' \) -exec shasum -a 256 {} +` exited `0` and returned
  the validator and Broad Test 1 hashes recorded under
  `Last verified result`. No file changed and no persistent log was created.
- The immediate post-closure Phase 5 port check exited `1` only for TCP port
  `32600`. Classification: validator/runtime observation. Narrow cause: the
  recently closed RPC binding was not yet available to the no-reuse probe.
  Log `.codex-logs/v3-phase5-clean-closure-ports.log` has SHA-256
  `21ef7389eac21e22a80d68fb43dac059388b4e3b3f2f8424d7903c52d31a3c31`;
  its status contains `1`, SHA-256
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  The identical complete check after the binding became available exited `0`
  with an empty failure list. Corrected log/status SHA-256 values are
  `250f7d5ab1899b5b8c67375930c5aa08064b7bbcf1fcfb8c1fd69f73daf0da6d`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.

- Phase 6 fixture-audit correction: the exact nested `bash -c` artifact loop
  using `hash=$(shasum -a 256 "$artifact" | awk "{print \\$1}")` printed an
  awk syntax error in all ten iterations, left every reported `sha256=` field
  empty, and nevertheless returned overall exit `0` because each final
  `printf` succeeded. Classification: read-only evidence-reporting command.
  Narrow cause: nested quoting produced an invalid awk program. Correction:
  the otherwise identical loop replaced awk with
  `cut -d " " -f 1`; it exited `0` and reported nonempty exact SHA-256 values
  plus `tracked=yes` for all ten artifacts. No file changed and no persistent
  log or status was created.
- The final independent Phase 6 requirements and fixture audits found no
  fixture-identity inconsistency. They confirmed that Phase 6 adds no product
  behavior, the integration harness must remain byte-identical at SHA-256
  `347acf17697521c79cc6a35a340b61daffd6cfbdf91267f45b28eb964ee7539e`,
  and the smallest runner design is an allowlisted `source|deployed` profile
  in the Phase 5 runner plus a thin Phase 6 wrapper. Only the loaded Meteora
  ELF, evidence label, runtime directory, and port range may differ.
- Phase 6 runner review found one Medium and two Low items. The first version
  checked a clean tree before work but did not snapshot and recheck the exact
  commit/tree across each long profile run. Its failure cleanup retained the
  original result but suppressed the final port-release outcome, and neither
  runner asserted the required commit author/committer identity. Corrections:
  snapshot and recheck commit/tree before and after every profile, assert
  `gr777dt <302641503+gr777dt@users.noreply.github.com>` for both identities,
  and emit explicit port-release success/failure markers while preserving the
  original result. The review found all other selection, fixture, test,
  cleanup, evidence, and clean-tree properties sound.
- Implemented all three runner-review corrections. Both profiles and the
  parent wrapper now snapshot the exact commit/tree before work, assert both
  values before and after each long profile, assert the required author and
  committer identities, and print those identities with the final evidence.
  Port cleanup now prints an explicit release or failure marker on every path
  while retaining the original command result. Both shell syntax checks, the
  embedded Python syntax check, HEAD diff check, and unchanged-harness check
  exited `0` and printed `PHASE6_REVIEW_CORRECTIONS_STATIC_OK`. No persistent
  log was created.
- The follow-up runner review found one narrowed Medium item: the standalone
  profile runner captured its commit and tree only after completing its Phase
  4 prerequisite. The Phase 6 parent already bracketed both profile runs with
  its own fixed commit/tree assertions, but the standalone source-profile
  result did not independently identify the prerequisite commit. Correction:
  perform the tracked clean-tree check and snapshot/assert the exact
  commit/tree/author/committer immediately after fixed-profile selection,
  before the Phase 4 prerequisite, then repeat the state and clean-tree checks
  after that prerequisite. The exact consolidated precommit command recorded
  under `Completed` exited `0` after this correction; its log/status SHA-256
  values remain
  `004ff8eaa8166ea71d0622853196db678ec944e7a59b9549ae22aa8ffe14211b`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The final independent Phase 6 runner and evidence re-reviews report no
  unresolved Critical, High, Medium, or Low finding. They confirmed the
  corrected pre-prerequisite commit/tree/identity snapshot, repeated state
  checks around both profiles, explicit cleanup results, current runner
  hashes, unchanged seven-test harness, exact preliminary evidence records,
  executable mode, shell and embedded-Python syntax, 23 status headings, and
  the intended three-file scope. Neither review ran the complete suite or
  changed a file.
- The independent Phase 6 evidence review reported no Critical or High
  finding. Its two Medium items were stale current-state text and omitted
  exact commands for the preliminary evidence; both are corrected in this
  status update. Its Low item noted that the retained focused Broad Test 1
  helper does not independently bind every loaded artifact to the final
  commit; the tracked complete dual-fixture runner provides that binding and
  remains the required clean-commit closure result.
- The first exact consolidated precommit evidence command shown under
  `Completed` exited `1` after the document, syntax, hash, and diff checks
  passed. Failure log
  `.codex-logs/v3-phase6-precommit-evidence.failure-program-show-shape.log`
  has SHA-256
  `c73c37fa213ec7fae0e8ea89dd6114cdb75ab8f3aaa456afb330df1f2e8cb958`;
  its status SHA-256 is
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Classification: preliminary evidence assertion. Narrow root cause: the
  helper compared the program-show object to a five-field object even though
  the committed record also contains exact owner and lamport fields.
  Correction: assert all seven fields individually. The identical smallest
  rerun exited `0`; its helper, log, and status hashes are recorded under
  `Completed`.
- The initial tmux launch-and-immediate-status command exited `1` after
  creating the `phase6-dual` window because it attempted to read
  `.codex-logs/v3-phase6-dual-suite.status` before the new window had created
  that file. Its exact command was:

  ```text
  chmod +x .codex-logs/run-v3-phase6-dual-suite.sh
  if tmux list-windows -t alignment-liquidity-v3 -F '#{window_name}' | rg -qx 'phase6-dual'; then
    tmux kill-window -t alignment-liquidity-v3:phase6-dual
  fi
  tmux new-window -d -t alignment-liquidity-v3 -n phase6-dual './.codex-logs/run-v3-phase6-dual-suite.sh'
  tmux list-windows -t alignment-liquidity-v3 -F '#{window_index}:#{window_name}:#{pane_current_command}:#{window_active}' | tail -n 5
  shasum -a 256 .codex-logs/run-v3-phase6-dual-suite.sh
  cat .codex-logs/v3-phase6-dual-suite.status
  ```

  Classification: local session observation. Narrow root cause: the immediate
  status read raced the helper startup. The exact corrected follow-up was:

  ```text
  tmux capture-pane -p -t alignment-liquidity-v3:phase6-dual -S -80
  ls -l .codex-logs/v3-phase6-dual-suite.status .codex-logs/v3-phase6-dual-suite.log 2>/dev/null || true
  if test -f .codex-logs/v3-phase6-dual-suite.status; then cat .codex-logs/v3-phase6-dual-suite.status; fi
  pgrep -af 'verify-phase6-deployed-suite|run-v3-phase6-dual-suite|solana-test-validator' || true
  ```

  It exited `0` and found status `running`, active runner processes, and a
  growing log. No dedicated orchestration log/status was created; the run's
  eventual preserved outer log/status are recorded under `Completed`. No
  tracked file changed.
- The first complete clean-commit Phase 6 run exited `1` after all seven
  source-profile tests passed because the source RPC binding was still
  unavailable after the success-path ten-second port wait and the additional
  failure-cleanup ten-second wait. The exact command, outer/runtime logs,
  statuses, and hashes are recorded under `Completed`. Classification:
  validator/runtime cleanup observation. Narrow root cause: the bounded wait
  was shorter than this observed recently closed binding interval. Correction:
  increase the polling limit from `40` to `240` quarter-second attempts while
  retaining early success and the exact final port check. The identical
  standalone port probe used:

  ```text
  bash .codex-logs/run-v3-phase6-source-port-probe.sh > .codex-logs/v3-phase6-source-port-probe.log 2>&1
  phase6_source_port_probe_code=$?
  printf '%s\n' "$phase6_source_port_probe_code" > .codex-logs/v3-phase6-source-port-probe.status
  ```

  It exited `0` with an empty failure list. The helper, log, and status
  SHA-256 values are
  `6f65d0ea2b924a48709ca2199bbb2b2d2c97cf8f6f79f22d59aa3f992d24a81f`,
  `250f7d5ab1899b5b8c67375930c5aa08064b7bbcf1fcfb8c1fd69f73daf0da6d`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  The exact consolidated static command was:

  ```text
  bash .codex-logs/run-v3-phase6-precommit-evidence.sh > .codex-logs/v3-phase6-port-wait-correction-static.log 2>&1
  phase6_port_wait_static_code=$?
  printf '%s\n' "$phase6_port_wait_static_code" > .codex-logs/v3-phase6-port-wait-correction-static.status
  ```

  It exited `0`; log/status SHA-256 values are
  `004ff8eaa8166ea71d0622853196db678ec944e7a59b9549ae22aa8ffe14211b`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  The complete clean-commit rerun is required before Phase 6 closes.
- The final port-wait reviewer used this first exact evidence lookup:

  ```text
  find .codex-logs/v3-phase5-source.rOYGLf -maxdepth 1 -type f -print | sort
  rg -n "PHASE5_SOURCE_TEST|PHASE5_SOURCE_PORTS|PHASE5_SOURCE_RUN_FAILED|PHASE6|failure|FAILED|exit=" .codex-logs/v3-phase6-dual-suite.failure-source-port-release.log | tail -n 80
  for status in .codex-logs/v3-phase5-source.rOYGLf/test-*.status; do printf '%s=' "$status"; tr -d '\n' < "$status"; printf ' '; shasum -a 256 "$status" | cut -d ' ' -f 1; done
  for log in .codex-logs/v3-phase5-source.rOYGLf/test-*.log; do shasum -a 256 "$log"; done
  ```

  It exited `1` because the files use `test_...`, while both optional globs
  used `test-...`; zsh reported no match. The listing and outer-log inspection
  had completed. Classification: read-only evidence lookup. No persistent
  artifact or mutation was created.
- The corrected-name lookup then used:

  ```text
  find .codex-logs/v3-phase5-source.rOYGLf -maxdepth 1 -type f -name 'test_*.status' -print0 | sort -z | while IFS= read -r -d '' status; do printf '%s=' "$status"; tr -d '\n' < "$status"; printf ' '; shasum -a 256 "$status" | cut -d ' ' -f 1; done
  find .codex-logs/v3-phase5-source.rOYGLf -maxdepth 1 -type f -name 'test_*.log' -print0 | sort -z | xargs -0 shasum -a 256
  ```

  It exited `1` because `status` is a read-only zsh variable. Classification:
  read-only evidence lookup. No persistent artifact or mutation was created.
  The smallest corrected command replaced that loop variable with
  `evidence_file`:

  ```text
  find .codex-logs/v3-phase5-source.rOYGLf -maxdepth 1 -type f -name 'test_*.status' -print0 | sort -z | while IFS= read -r -d '' evidence_file; do printf '%s=' "$evidence_file"; tr -d '\n' < "$evidence_file"; printf ' '; shasum -a 256 "$evidence_file" | cut -d ' ' -f 1; done
  find .codex-logs/v3-phase5-source.rOYGLf -maxdepth 1 -type f -name 'test_*.log' -print0 | sort -z | xargs -0 shasum -a 256
  ```

  It exited `0` and confirmed the seven status and seven ordered log hashes
  already recorded under `Completed`. No persistent artifact or mutation was
  created.
- The final independent reviews of the port-wait correction and its evidence
  report no unresolved Critical, High, Medium, or Low finding. They confirmed
  the exact two-file worktree scope, current runner/wrapper/harness hashes,
  early-success behavior, final exact port check, shell syntax, diff check,
  exact-seven count, failed-suite evidence, source-profile results,
  source-port probe, static evidence, session-observation record, and reviewer
  lookup corrections. Neither review ran the complete suite or changed a file.
- The immediate post-Test-1 Phase 6 port check exited `1` only for TCP port
  `33200`. Classification: validator/runtime observation. Narrow cause: the
  recently closed RPC binding was not yet available to the no-reuse probe.
  Log/status SHA-256 values are
  `7817b39fd983d7d5f68a4630a077946f75bfba85acf2117913027ef6c55a16e9`
  /
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  The identical complete check after ten seconds exited `0` with an empty
  failure list. Corrected log/status SHA-256 values are
  `250f7d5ab1899b5b8c67375930c5aa08064b7bbcf1fcfb8c1fd69f73daf0da6d`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The corrected complete clean-commit Phase 6 run exited `0`; both fixture
  profiles passed all seven exact tests, emitted explicit port-release
  results, and retained the exact commit/tree/identity throughout. The
  post-closure port proof and independent closure-evidence proof also exited
  `0`.
- Final Phase 6 review status: zero unresolved Critical, High, Medium, or Low
  finding. No Phase 6 review-driven production or test-harness change remains.
- The first Phase 7 source-inventory command
  `rg -n --glob '!target/**' --glob '!.codex-logs/**' --glob
  '!tests/fixtures/**'
  'compute|units_consumed|transaction size|serialized|Message::|VersionedTransaction|Transaction::|send_and_confirm|simulate|account count|writable|signer|instruction count|METRIC|metric'
  scripts tests programs .github 2>/dev/null` exited `2` after returning the
  available matches. Classification: read-only inventory command. Narrow root
  cause: this Phase 7 checkout does not yet contain a `.github` path.
  Correction: repeat the identical search over existing `scripts`, `tests`,
  and `programs` paths only. The corrected command exited `0`, identified the
  shared transaction helper, the 1,400,000-unit test limit, current transaction
  construction points, and no existing complete Phase 7 metric recorder. No
  persistent log or repository mutation was created.
- A follow-up verifier-gate search included the planned but not yet created
  path `scripts/verify-phase2-evidence.sh` and exited `2` after returning the
  other matches. Classification: read-only inventory command. Narrow root
  cause: the search named a future path before it existed. The corrected
  command searched only the five current verifier paths and exited `0`. It
  confirmed that the current canonical script still contains the Phase 2
  gates and that Phase 3 invokes it, so Phase 7 must first move those gates to
  a non-recursive internal script before making
  `scripts/verify-meteora-wsol.sh` the final Phase 7 entry point. No
  persistent log or repository mutation was created.
- The first combined Phase 7 static command exited `1` without printing output
  after shell syntax and formatting had passed. Classification: local static
  verification command. Narrow root cause: it counted a nonexistent
  `#[tokio::test]` marker, while this harness declares its seven broad tests
  with `#[test]`. The smallest correction split every check and used the
  harness's actual declaration marker. Shell syntax, formatting, and
  `git diff --check` each exited `0`; the incorrect marker search alone
  returned no match, exactly identifying the cause. The canonical verifier
  already uses `rg -c '^#\[test\]$'` and requires the result to equal seven, so
  no script correction was required.
- Phase 7 Rust review finding, Medium, resolved:
  the first metric draft retained the five ordinary one-lamport downstream
  prefunds only in the `below_r` Broad Test 1 row. Classification: test
  evidence scope. Narrow cause: the draft reduced the measured prefunded
  transaction shape while mapping Phase 7 scenarios, which weakened the
  already closed Phase 4 proof. Correction: restore those five one-lamport
  prefunds in every Option 1 boundary row, including both measured
  initialization rows. The transaction-support tests, strict test-crate
  Clippy, focused seven-record source run, and exact-arithmetic evidence check
  all exited `0`.
- Phase 7 Rust review finding, Medium, resolved:
  the first recorder checked both headroom thresholds before appending the
  confirmed metric row. Classification: evidence persistence. Narrow cause:
  assertion order preceded durable evidence output. Correction: write and
  flush the full confirmed row first, include exact compute, size, and combined
  pass/fail fields, then return a threshold error when required. The same
  smallest affected reruns exited `0`.
- Phase 7 Rust review finding, Low, resolved:
  metric mode defaulted an absent fixture profile to `source` and opened the
  evidence path after confirmation. Classification: deterministic metric
  configuration. Correction: require and validate both
  `METEORA_FIXTURE_PROFILE` and `ALIGNMENT_PHASE7_METRICS_FILE`, and open the
  evidence file before constructing or executing the measured transaction.
  The corrected focused source run and exact-evidence check exited `0`.
- During that read-only review,
  `/Users/statius/Desktop/alignment-liquidity/.tools/agave-3.1.10/bin/solana-test-validator
  --help | rg -n -C 3 'transaction-history|enable-rpc'` exited `1`.
  Classification: optional local tool-capability lookup. Narrow cause: the
  help output contains no matching explicit option. Correction: print the
  complete help with the same tool and `sed -n '1,240p'`; exit `0`. A later
  optional source lookup first used an unmatched zsh glob but was protected by
  `|| true`, so the shell result was `0`; the corrected `rg --files` lookup
  also exited `0` and found no local Agave 3.1 validator source. Neither lookup
  changed a file or affects the runtime metric result.
- Phase 7 verifier review finding, Medium, resolved: the first measured
  prefunded initialization row contained only the WSOL-vault transfer.
  Classification: metric scenario coverage. This was the same narrow cause as
  the Rust review's ordinary-prefund finding. Restoring all five ordinary
  one-lamport prefunds makes the measured above-`R` row contain compute budget,
  six transfers, and the wrapper instruction. The corrected source result is
  exactly `8` instructions, `1,070/1,232` bytes, and
  `318,889/1,400,000` compute units.
- Phase 7 verifier review finding, Medium, resolved: embedded Python evidence
  checks could be disabled by a nonempty `PYTHONOPTIMIZE`. Classification:
  verifier environment determinism. Correction: all five relevant entry
  points reject that environment before other work. The smallest proof invoked
  each script with `PYTHONOPTIMIZE=1`; every script exited `1` immediately, and
  the combined corrected check exited `0`.
- Phase 7 verifier review finding, Medium, resolved: the first metric validators
  checked thresholds but not the four exact arithmetic identities.
  Classification: metric-evidence integrity. Correction: both suite-level and
  canonical validators now require exact compute remainder, compute basis
  points, byte remainder, and size basis points. The corrected JSONL passed all
  four identities for all seven records.
- Phase 7 verifier review finding, Low, resolved: the first placeholder scan
  treated every nonzero search result as no match and named only parenthesis-
  form macros. Classification: verifier source scan. Correction: distinguish
  match, no-match, and command-error statuses, preserve the scan log, and match
  `todo!` and `unimplemented!` independently of delimiter. The focused brace-
  form proof and all script syntax checks exited `0`.
- The independent Rust and verifier reviews otherwise confirmed exactly seven
  broad test functions, all seven metric call sites, the same source functions
  for both fixture profiles, correct legacy transaction shape calculations,
  non-recursive verifier ordering, deterministic ledger reset, strong
  commit/tree checks, and portable byte-size checks. After the recorded
  corrections, neither review has an unresolved finding.
- Phase 7 Rust follow-up finding, Low, resolved: the corrected source-run
  entry initially named its runtime and hashes but omitted the exact corrected
  outer command, log/status paths, and current helper hash. Classification:
  status evidence provenance. The entry now records all four values. The
  follow-up confirmed the Rust changes, corrected JSONL, metric table, hashes,
  and `git diff --check`; no Rust finding remains.
- Phase 7 final closure review found no remaining implementation or verifier
  finding. The exact commit passed the complete development canonical run, a
  fresh clean-clone canonical run, byte comparison of generated artifacts,
  exact comparison of all 28 metric records, and the independent closure
  audit. There is no unresolved Phase 7 Critical, High, Medium, or Low finding.
- Phase 8 workflow review finding, Medium, resolved before commit: the first
  draft installed primary Rust, Anchor, and Agave but relied on the clean
  runner to supply Anchor's `+nightly` IDL helper and allowed
  `cargo-build-sbf` to obtain platform tools during its build. Classification:
  clean-runner tool reproducibility. Narrow root cause: both dependencies were
  present on the development machine and were not named in the original
  minimal install map. Correction: pin dated nightly
  `nightly-2025-07-13`, verify its exact Rust/Cargo versions, download
  platform-tools `v1.52` separately, require its official SHA-256 before
  extraction, and verify SBF rustc `1.89.0-dev`. The strict workflow audit and
  corrected platform-tools artifact proof both exited `0`.
- Phase 8 workflow review finding, Medium, resolved before commit: an
  intermediate draft extracted the root-relative platform-tools archive with
  `--strip-components 1`. Classification: Linux tool installation layout.
  Narrow root cause: the Agave release archive has a top-level
  `solana-release/` directory, while the platform-tools build archives the
  contents of its deployment directory as `./rust`, `./llvm`, and
  `./version.md`. Correction: retain stripping for Agave only and extract
  platform tools directly into
  `$HOME/.cache/solana/v1.52/platform-tools`. The actual official archive
  listing and strict workflow audit both passed.
- Phase 8 workflow review finding, Medium, resolved before commit: the first
  failure-artifact pattern selected every JSON file under `.codex-logs`,
  including temporary local-validator wallet and keypair files.
  Classification: CI evidence selection. Narrow root cause: a generic
  `**/*.json` pattern was broader than the useful evidence set. Correction:
  allow only logs, status files, `cargo-metadata.json`,
  `transaction-metrics.jsonl`, and `transaction-metrics-summary.json`.
  Temporary test key files and ledger data are not selected. The strict
  workflow audit and actionlint rerun exited `0`.
- Phase 8 workflow review finding, Medium, resolved before commit: the first
  push event selected only `main`, so publishing the exact v3 branch alone
  would not start its hosted run. Classification: CI event coverage. Narrow
  root cause: the draft assumed a later default-branch or pull-request route
  that is not presently authorized. Correction: allow the single job on every
  pushed branch while retaining pull-request and manual events. A later
  authorized push of the exact v3 commit can therefore create an unambiguous
  run for that commit without requiring a different publication action. The
  strict workflow audit and actionlint rerun exited `0`.
- The first final pre-commit helper invocation exited `1` after its workflow,
  actionlint, document, count, heading, and diff checks had passed.
  Classification: local audit-helper assertion. Narrow root cause: the next
  assertion used an over-escaped canonical-command regular expression; the
  same helper draft also named an obsolete broad-test source path and did not
  explicitly handle the expected zero-match checked-box query. Correction:
  use a fixed-string canonical-command count, count `#[test]` in
  `tests/src/meteora_integration.rs`, and handle the zero checked-box result.
  The smallest rerun exited `0` and printed
  `PHASE8_PRECOMMIT_FINAL_OK`. Failure log and status SHA-256 values are
  `0c4873980705e61b4ee6d0b79704139b43d9cc6fcaaad73e9cc0bee76ad1bfbf`
  and
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`;
  the corrected helper, log, and status hashes are recorded under
  `Completed`.
- Final independent Phase 8 requirements and clean-runner reviews found no
  remaining Critical, High, Medium, or Low issue in the current workflow,
  `UPSTREAM.md`, or `STATUS.md` diff. The earlier artifact-scope review was
  repeated against the current file and confirmed that temporary wallet,
  keypair, and ledger JSON files are excluded.
- The first Ruby workflow audit log contained
  `NoMethodError: undefined method 'filter_map'` because the host Ruby predates
  `Array#filter_map`. Its surrounding shell group nevertheless returned `0`
  because later commands succeeded. Classification: local audit
  compatibility and result propagation. Narrow root causes: one unsupported
  Ruby method and a non-fail-fast group. Correction: replace `filter_map` with
  `map.compact` and run the final group with `set -euo pipefail`. The original
  helper/log SHA-256 values are
  `5bf69fbc593c0ba0abe81feb4292b32bee2e654fe06123283c139ee1d6820ddd`
  and
  `3404efadd19e8d94648250d33082fab5a59540da1e68bffdf658ab6b866cdc0b`;
  the original aggregate status was `0`, which is the propagation defect.
  The smallest strict rerun exited `0` with the final helper/log/status hashes
  recorded under `Completed`.
- The first SBF artifact proof exited `1` after successfully verifying the
  official archive digest and Agave source constants. Classification: local
  evidence assertion. Narrow root cause: its four archive-list regular
  expressions contained one extra backslash and did not match valid paths
  such as `./rust/bin/rustc`. Correction: use literal-dot patterns and permit
  reuse of the already verified runtime. First helper, log, and status
  SHA-256 values are
  `8352e779443991fc1e7284991a3291b0a07cbe013e10b797bf687ee0c2cdef9a`,
  `20cb4c13458db2e9a78144e8f5df315c801cfec53bced710f55042914fd1828c`,
  and
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  The smallest rerun exited `0`; its exact command and corrected hashes are
  recorded under `Completed`.
- The optional local container availability command
  `docker info --format '{{.ServerVersion}}'` exited `1`.
  Classification: optional Linux-container availability check. Narrow root
  cause: the local Docker service was not running. No repository or host
  setting was changed because a container is not required for the Phase 8
  local proof. The correction used actual checksum-verified Linux artifacts,
  source inspection, actionlint, and the structural workflow audit; all
  replacement checks exited `0`. Preserved availability log and status
  SHA-256 values are
  `11325b0482b965a046d92f85833cba3c600caf27ff32fdbe3ee7f45ba3612d71`
  and
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
- A read-only Agave source query initially left `?ref=v3.1.10` unquoted under
  zsh and exited `1`. Classification: source-evidence command construction.
  Narrow root cause: zsh treated the query string as a filename pattern.
  Correction: quote the complete API path. The corrected query exited `0` and
  returned the exact `v1.52`/`1.89.0` source constants. Failure log/status
  SHA-256 values are
  `4eda8db5503b63f37ed8be170f610716b02b57d4da995898361bd8f0d80fc39e`
  and
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`;
  corrected log/status SHA-256 values are
  `550f4c36486453a481c78a4678dfbc5d82b039d2b5c78bd36c85f114833e9659`
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The Ubuntu runner inventory search for four runtime library package names
  returned no match with status `1`. Classification: read-only inventory
  no-match. Narrow cause: the published inventory does not enumerate those
  base runtime packages. Correction: inspect the actual downloaded Linux
  binaries, identify their required standard libraries, and explicitly
  install `libudev1` plus the small canonical-script prerequisites in the
  workflow. The empty search log/status SHA-256 values are
  `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
  and
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`;
  corrected evidence log/status SHA-256 values are
  `f405e87f7ec296de675307bb4c8183465345fc1e35c440d66dca2a831abeae`
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- The post-commit Phase 8 development run, clean-clone run, and independent
  closure audit found no new implementation, workflow, artifact, metric, or
  cleanup issue. Both complete runs passed all 23 gates and both seven-test
  fixture suites. The closure audit matched all stable metric fields across
  the 28 combined records, compared all three generated artifacts
  byte-for-byte, confirmed the exact workflow hash in both checkouts, and
  confirmed all verifier ports were released.
- The first remote workflow-byte lookup used
  `gh workflow view meteora-wsol.yml --repo gr777dt/alignment-liquidity
  --yaml` without naming the non-default v3 branch. `gh` returned nonzero
  because public `main` does not contain that workflow; the following
  `shasum` hashed an empty stream and later read-only commands allowed the
  composite shell cell to exit `0`. Classification: hosted workflow evidence
  lookup. Narrow root cause: the lookup omitted `--ref` for a workflow that
  exists only on the published v3 branch. The corrected command used workflow
  name `Meteora WSOL` with
  `--ref agent/meteora-wsol-production-closure-v3`, exited `0`, and reproduced
  exact committed workflow SHA-256
  `1852b3386d5d0be375091d3bf732bace50f4f7a83c5dba74ff807c6b74e21c4a`.
- Hosted Phase 8 finding, Medium, resolved: run `30207776364` passed checkout,
  every pinned-tool
  installation, and canonical gates 1 through 5, then Linux `rust-lld`
  rejected duplicate native `entrypoint` symbols from three direct SPL
  program dependencies while building all workspace targets. Production
  program code already uses its own `no-entrypoint` feature correctly. The
  test crate now enables the existing `no-entrypoint` feature on
  `spl-associated-token-account 8.0.0`, `spl-token 9.0.0`, and
  `spl-token-2022 10.0.0`. Versions, default features, Token-2022 `zk-ops`,
  and `Cargo.lock` remain unchanged. The focused feature/build/Clippy/support
  proof exited `0`. Hosted run `30209566482` passed the corrected Linux
  all-target link, confirming the resolution.
- Two independent read-only audits agree that the exact three-line
  `tests/Cargo.toml` correction is necessary and sufficient. All three
  dependencies must select `no-entrypoint`; changing only one would leave two
  strong native symbols. Both audits confirmed the current resolved feature
  sets, exact versions, unchanged lockfile, failure at
  `scripts/verify-meteora-wsol.sh` gate 6, and no production-code effect.
  They also confirmed why both prior macOS runs passed: the Mach-O linker
  omitted the unused program-entrypoint archive sections, while Linux
  `rust-lld` selected the relevant objects and rejected their duplicate strong
  symbols. Neither review changed a file or reported another Critical, High,
  Medium, or Low finding in this correction.
- Hosted Phase 8 finding, Medium, resolved: replacement run
  `30208666847` passed canonical gates 1 through 14, including the corrected
  Linux all-target link, then stopped during the offline Anchor IDL build in
  gate 15 because locked optional package `cargo_toml 0.19.2` had not been
  downloaded into the new runner's Cargo cache. The package and its exact
  checksum are already present in `Cargo.lock`; it is selected only by
  Anchor's `idl-build` feature. The proposed correction performs a locked
  fetch before the offline build and preserves the offline IDL step, every
  pinned version, and the committed lockfile. Two independent fresh-cache
  proofs and one independent placement audit passed. The complete canonical
  rerun passed all 23 gates, and hosted run `30209566482` passed both the
  locked fetch and later offline Anchor IDL build, confirming the resolution.
- The first complete clean-commit rerun after that correction found one
  expected evidence-maintenance item rather than another linkage issue.
  Canonical gates 1 through 8 passed, proving the observed all-target link was
  corrected. The Phase 2 evidence body then rejected the intentionally changed
  test-manifest hash. Classification: verification evidence pin. Correction:
  replace the single literal hash in
  `scripts/verify-phase2-evidence.sh` and the matching exact fact in
  `UPSTREAM.md`; retain the unchanged lockfile hash and all exact versions.
  The complete canonical verifier after this correction passed all 23 gates,
  both exact seven-test fixture suites, and all required metric assertions.
  Hosted run `30209566482` also passed this evidence pin, confirming the
  resolution.
- Hosted Phase 8 finding, Medium, resolved: run `30209566482` passed both
  preceding hosted corrections and stopped in the Phase 3 immutable-program
  proof because its read-only `solana program show` invocation relied on a
  default signer absent from the clean runner. The proof already created and
  used a local wallet. Correction: pass that wallet through `--keypair` to
  this command. The smallest complete Phase 3 rerun and complete 23-gate local
  verifier passed, two independent traces confirmed the exact command and the
  sufficiency of the one-line correction, and replacement hosted run
  `30210775920` passed the complete canonical workflow on exact commit
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`. No production code, workflow,
  fixture, IDL, lockfile, dependency version, or release file changed.
- Phase 9 finding, Medium, resolved — production emits
  `MeteoraPoolInitialized` at
  `programs/alignment-liquidity/src/features/meteora/flow.rs:547-556` and
  `MeteoraLiquidityAddedAndLocked` at
  `programs/alignment-liquidity/src/features/meteora/flow.rs:1023-1030`.
  The shared confirmed-record helper now requires complete text logs, exact
  event discriminator, exactly one matching event, successful full payload
  decode, and no trailing bytes. Broad Test 1 asserts every initialization
  event field across all five `P/R` rows. Broad Test 3 asserts every
  later-liquidity event field for normal and surplus-preserving additions.
  Exactly seven broad tests remain. Both fixture suites and the complete
  development and clean-clone verifiers pass, closing the deterministic
  evidence requirement for `ACCEPTANCE.md:293-294`.
- Phase 9 finding, Medium, resolved — earlier clean-clone canonical-verification
  evidence is for commits before the Phase 8 hosted corrections. Hosted run
  `30210775920` proves a fresh runner can verify exact published commit
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`, but the frozen same-platform
  reproducibility criteria separately require a newly created temporary clone,
  a complete canonical verifier run on the final selected correction commit,
  and byte comparison of the development and clone ELF/IDL artifacts. New
  clone
  `/Users/statius/Desktop/meteora_init_contract/.codex-logs/v3-phase9-clean-clone.yY8vsH/repository`
  verified exact correction commit
  `5ae530c54a0122e79f34d5a5135246255f95d923`, passed all 23 gates and both
  seven-test suites, matched all 14 stable metric rows, preserved clean states
  and released ports, and reproduced byte-identical ELF and IDL artifacts.
- Phase 9 finding, Medium, resolved — production classifies a Token-2022
  TransferHook extension with both optional fields unset as permissionless and
  classifies any configured hook authority or program as badge-required in
  `programs/alignment-liquidity/src/core/mint.rs:163-175`, matching the pinned
  Meteora rule. The focused tests do not construct a TransferHook mint or
  prove the four required combinations: neither field, authority only, program
  only, and both fields. This leaves `SPEC.md:1517-1522` and
  `ACCEPTANCE.md:103,351` without their required focused proof. Required
  Correction: the new compact in-memory table-driven test asserts the
  resulting flags, profile, badge requirement, and non-disabled marker for all
  four rows. Its exact focused test and the complete `49/49` production suite
  pass.
- Phase 9 finding, Low, resolved — badge validation requires exact account length
  and zero trailing padding in
  `programs/alignment-liquidity/src/features/meteora/mint.rs:54-75`, but the
  current focused negatives cover missing badge, wrong mint, wrong
  discriminator, and wrong owner only. The existing focused test now also
  rejects short data, oversized data, and nonzero reserved padding; its exact
  test and the complete `49/49` production suite pass.
- Phase 9 focused-command incident, resolved — the initial grouped
  proof used incomplete names with `--exact`, so both named production
  invocations selected zero tests, then used an unfiltered integration-library
  command that selected all seven validator-based tests without starting their
  fixture. The group was intentionally stopped with status `130`; no test
  reported an implementation failure. The exact classification, root cause,
  log/status hashes, and smallest corrected rerun are recorded under
  `Last verified result`. The corrected run exited `0`.
- Phase 9 review lookup incident, resolved — a combined optional dependency
  search exited `1` because its second `rg` pattern had no Cargo-manifest
  match. The first search confirmed direct `base64 = "=0.22.1"` test
  dependency. Classification: optional read-only dependency lookup. The
  smallest rerun explicitly accepted the no-match result, exited `0`, produced
  no output, and changed no file.
- Phase 9 script-inspection incident, resolved — the first read-only lookup
  named nonexistent `scripts/run-meteora-wsol-test-suite.sh`, so `sed` exited
  `1`. `rg --files scripts` showed the exact phase scripts; the corrected
  read inspected `verify-phase4-liveness.sh`,
  `verify-phase5-source-suite.sh`, and
  `verify-phase6-deployed-suite.sh` and exited `0`. No file changed.
- Phase 9 source-event run incident, resolved — the first Phase 4
  invocation inherited the unrelated default Solana 1.18.20 tools and no
  Anchor command, then exited `1` at its initial exact-version check before
  compilation or validator startup. The classification, narrow cause,
  corrected pinned paths, and empty log/status hashes are recorded under
  `Last verified result`. The pinned rerun exited `0`; exact source-fixture
  Broad Tests 1 and 3 passed with all event assertions.
- Phase 9 finding, Medium, resolved in the current working document — the
  published Phase 8 commit's current-state `STATUS.md` sections preceded the
  successful replacement hosted run and still named the prior commit and
  pending Phase 8 work. The current working document now identifies exact
  commit `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`, hosted run
  `30210775920`, job `89816498892`, completed Phase 8 state, active Phase 9
  review, and the exact current findings while preserving historical incident
  records. Heading/order/count validation remains required after all Phase 9
  edits settle.
- Phase 9 finding, Medium, resolved — `validate_initial_liquidity` and
  `validate_liquidity_delta` implement the frozen positive-liquidity rules in
  `programs/alignment-liquidity/src/features/meteora/fee.rs:110-122`, but no
  focused test proves exact rejection/success at the required boundaries.
  The new compact table proves initial values `0`, `DEAD_LIQUIDITY`, and
  `DEAD_LIQUIDITY + 1`, plus later delta values `0` and `1`, with the exact
  stable error names. Its exact test, complete `50/50` production suite, and
  `11/11` support suite pass, closing `ACCEPTANCE.md:288,313`.
- Phase 9 review hash-query incident, resolved — one read-only query named
  guessed nonexistent paths while suppressing its expected lookup errors. The
  reviewer immediately inventoried tracked paths and hashed the exact files.
  No file changed and no review conclusion depended on the first query.
- Phase 9 local pin-inventory incident, resolved — the first read-only hash
  loop used `path` as its zsh loop variable, which overwrote zsh's special
  executable-search array and caused subsequent `shasum` and `rg` lookups to
  exit `127`. No file changed. The corrected loop uses `artifact_file`,
  exited `0`, and found one directly affected verifier pin: the integration
  harness hash in `scripts/verify-phase6-deployed-suite.sh`. Corrected
  log/status SHA-256 values are
  `16818eb3d479ecd1ce215c0a712caf682ad7cd466fbe74feeb310fd9f29f76ee`
  /
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Phase 9 correction review, no finding — the independent read-only review
  confirmed complete event type/count/field coverage, exact RPC decoding,
  seven-test preservation, the four-row TransferHook proof, and all three
  badge-layout negatives. It reported zero Critical, High, Medium, or Low
  finding and changed no file.
- Phase 9 pin-map review, no finding — the independent read-only map confirmed
  that the two integration-harness literals in the dual-fixture runner are the
  only directly affected tracked pins, both match the current harness, and no
  fixture, size, manifest, lockfile, workflow, dependency, or toolchain pin
  requires a change. It changed no file.
- Phase 9 clean-clone audit, no finding — the independent read-only audit
  confirmed the exact correction commit, tree and identity; all 23 gates;
  seven zero-status tests for each fixture; complete event assertions; 14
  stable-equal metric rows; required headroom; byte-identical ELF and IDLs;
  one exact workflow; clean checkouts before the status-only record; and all
  verifier port ranges clear. It reported no evidence discrepancy and changed
  no file.
- Phase 9 hosted-evidence helper incident, resolved — the first reusable
  helper invocation exited `2` after its metadata and zero-artifact checks
  passed. Classification: local evidence-helper compatibility. Narrow root
  cause: host Bash `3.2` did not expand the zero-padded `{01..23}` numeric
  range, so the first gate count was empty. Correction: use an explicit
  `01`–`23` gate list without changing any evidence assertion. The identical
  smallest rerun exited `0` and printed `PHASE9_HOSTED_EVIDENCE_OK`.
  Preserved failed helper/log/status SHA-256 values are
  `f3bab09dfeb9153442b87596d4bec52e6f9e948c6e2ee950c7a647be37c74093`,
  `c0aadaa4065c01128e13b70b178a73dda499bb4c05fcddf53f408697bf5fa6c2`,
  and
  `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3`.
  Corrected helper/log/status SHA-256 values are
  `f1285bd68b098457ec763ca153bf05ecc7e0db72def66e7555575ba8118ed40e`,
  `0425b46629cd6f00144c156a659dc0226f4ddff23c8362653c62de472506cd7f`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
  The hosted workflow itself had already passed and was unaffected.
- Phase 9 closure-status helper incident, resolved — the first helper
  invocation exited `1` before its evidence assertions because Bash rejected
  two input redirections whose paths began on the following physical lines.
  Classification: local evidence-helper syntax. Narrow root cause: the helper
  split each redirection operator and path across incompatible line breaks.
  Correction: keep each input path on the same logical redirection line. The
  identical smallest rerun exited `0` and printed
  `PHASE9_HOSTED_CLOSURE_STATUS_OK`. Preserved failed helper/log/status
  SHA-256 values are
  `7f1b955bb6db435034721f185a3e19bac1b82903a37b35297e1893099b7c6f1f`,
  `572e87376011578bc4e2861ed5009ab4f8048d8494be4ce37179e1ff868b50ee`,
  and
  `4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865`.
  Corrected helper/log/status SHA-256 values are
  `80de3289ec86407b2e6fe007ac5cc5be12de0d287e9c445ebba207db4b978370`,
  `7467ef956f368ddf8cf6c9825ea18f9b121f2bef7321b6430272d8dc72574bc8`,
  and
  `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa`.
- Phase 10 finding, High, resolved —
  `RELEASE.md` described the protocol-authority derivation with only the UTF-8
  prefix and omitted the Config public-key seed. Proof: production
  `find_protocol_authority` uses both values. Resolution: the manifest now
  distinguishes the UTF-8 seed from
  `authorities.config.address`, and the static validator requires the exact
  structured list. The focused release validator passes.
- Phase 10 findings, Medium, resolved — the preliminary release package
  omitted wrapper ProgramData, WSOL badge, pool authority, and event authority
  derivations; omitted the complete frozen pool configuration; and used
  ambiguous symbolic seed labels. Affected files: `RELEASE.md` and
  `scripts/verify-phase10-release.sh`. Proof: comparison with production PDA
  and fee helpers. Resolution: add all four exact addresses and bumps,
  structured UTF-8/public-key seed descriptions, full fee/activation/dynamic
  fee/layout/token-program postconditions, and source-linked validator
  assertions. Focused static validation passes.
- Phase 10 findings, Medium, resolved — Python assertions could be disabled;
  primary canary evidence was weakly bound; the historical canary object was
  not required to be an ancestor; JSON booleans/floats could compare equal to
  integer fields; artifact paths and several nested schemas were not exact;
  and the primary diagnostics list allowed a valid duplicate to replace
  another entry. Affected file:
  `scripts/verify-phase10-release.sh`. Proof: independent mutation review and
  exact-history inspection. Resolution: reject optimized assertion mode,
  require exact retained-or-shallow history and ancestry, exact primary
  literals and formats, global float rejection, exact boolean paths, exact
  artifact paths/schema, strict nested key sets, and the literal ordered
  diagnostic list. Both positive static validation and negative environment
  checks pass.
- Phase 10 finding, Medium, resolved — the local-canary procedure named the
  production Alignment Controller authority instead of the fresh local-only
  canary authority. Affected file: `RELEASE.md`. Proof: the primary canary used
  public key `AhVEJtyrModpQceDMAWprui1RpQHVkfSVeSRSQc8YKGi`. Resolution:
  parameter scope and local step 5 now name that exact local key, while
  production deployment separately substitutes its deployment-time Alignment
  Controller authority PDA public key. The validator requires both roles.
- Phase 10 findings, Low, resolved — local market values were not explicitly
  separated from approved authority/rent values; generated and committed IDL
  bytes were not compared by the release validator; port-release failure
  could be suppressed; a supplied local key lacked all intended file checks;
  and final Launch/Pool/Position/NFT identity was not repeated after the later
  operation. Affected files: `RELEASE.md`,
  `scripts/verify-phase10-release.sh`,
  `scripts/verify-phase10-release-canary.sh`, and
  `tests/src/meteora_integration.rs`. Resolution: exact parameter maps and IDL
  comparison, cleanup-status propagation, non-symlink/untracked/ignored/mode
  `0600` checks, platform-specific mode reading, and repeated final state
  assertions. Rust check, strict Clippy, static validation, and exact-seven
  checks pass.
- Phase 10 corrected canary review, no finding — the independent read-only
  review confirmed loopback-only execution, local key handling, public-only
  result content, commit/tree binding, cleanup propagation, complete final
  state assertions, both exact harness pins, and exactly seven broad tests.
  It reported zero Critical, High, Medium, or Low findings and changed no
  file. The full dynamic canary correctly remains pending a clean correction
  commit.
- Phase 10 corrected release review, no finding — after the recorded
  corrections, the independent read-only review confirmed exact canary
  ancestry and shallow-history handling, exact JSON types and nested schemas,
  artifact paths/hashes, generated-versus-committed IDL bytes, local versus
  production authority roles, pool configuration, funding arithmetic, canary
  rent evidence, and publication-pending language. It reported zero Critical,
  High, Medium, or Low findings and changed no file. Reviewed
  `RELEASE.md` / release-validator SHA-256 values were
  `e3655b501b831f0d9704a1aa509165ec6817cb397130d93e3afe6fede1fd150f`
  /
  `0588539e88f9ec74377524f05278a77759ea5fdb8635be935e5d01391859ca90`.
- Phase 10 evidence-audit command incidents, resolved — one read-only nested
  `find ... -exec` construction reported
  `find: -exec: no terminating ";" or "+"`; direct listing of the known
  runtime directory corrected it. A separate initial `jq` summary query named
  nonexistent `compute_headroom_bps` / `size_headroom_bps` fields and returned
  errors/nulls; the corrected query used
  `limiting_compute_headroom_bps` /
  `limiting_size_headroom_bps` and confirmed `7,722` / `1,314` basis points
  across seven scenarios. These delegated read-only incidents created no
  persistent log and changed no file.
- Phase 10 evidence-record commit incident, resolved — the first
  `git -c user.name=gr777dt
  -c user.email=302641503+gr777dt@users.noreply.github.com commit
  --author='gr777dt <302641503+gr777dt@users.noreply.github.com>'
  -m 'Record corrected Phase 10 canary evidence'` invocation exited `1`
  before creating a commit because `STATUS.md` had not been staged.
  Classification: local evidence-record preparation. Narrow root cause: the
  staging step was omitted. Correction: stage only `STATUS.md`, run
  `git diff --cached --check`, and retain the exact author/committer
  configuration. The smallest affected rerun used the same commit arguments
  with `--dry-run`, exited `0`, and listed only `STATUS.md` as staged. No
  tracked content was lost and no publication action occurred.
- Phase 10 status-evidence finding, Medium, resolved — the first
  corrected-canary record named nonexistent input
  `PHASE10_CANARY_AUTHORITY_KEYPAIR`, while the canary runner reads
  `PHASE10_CANARY_KEYPAIR`. The retained result itself proved that a provided
  local key was used, but the displayed command would not reproduce that
  authority selection in a fresh shell. Correction: rerun the primary-key
  canary on clean checkpoint `85ab081c…` with the exact supported key variable,
  exact expected public key, direct outer-log redirection, and explicit status
  capture. The rerun exited `0`; its exact command, result, paths, signatures,
  slots, and hashes are recorded under `Last verified command`, `Last verified
  result`, and `Completed`.
- Phase 10 current-state finding, Medium, resolved in the current working
  record — after evidence commit `85ab081c…`, active status text still named
  parent `14700bf…`, described `STATUS.md` as pending commit, and directed the
  already-completed evidence-record step. Correction: identify exact
  checkpoint `85ab081c…` / tree `3ebe1a49…`, record its clean full-verifier and
  canary results, identify the then-current checklist/status change, and set
  the next action to the corrected-candidate verifier and clean clone. The
  later acceptance-order correction restored the checklist and leaves only
  `STATUS.md` modified.
- Phase 10 metric-summary query incident, resolved — a read-only Python
  extraction printed the correct `14` rows and minimum `7,722` / `1,314`
  headroom values, then exited `1` with `KeyError: 'profile'` while listing
  profile names. Classification: evidence-field lookup. Narrow root cause:
  metric rows use `fixture_profile`, not `profile`. The smallest rerun used
  `fixture_profile`, exited `0`, and reported profiles `source` / `deployed`
  plus the exact seven scenario names. No file changed.
- Phase 10 preliminary final-diff review, no additional finding — the
  independent read-only review confirmed the bounded linear Phase 10 history,
  required commit identity, exact release manifest and artifacts, one
  workflow/job, exactly seven broad tests, clean `85ab081c…` checkpoint, and
  no publication action. Its first workflow job-count helper exited `1`
  because optional Python module `yaml` was unavailable. Classification:
  read-only review helper dependency. Correction: use Ruby standard-library
  YAML. The smallest rerun exited `0`, returned exact job
  `canonical-verification`, and counted one job. No file changed.
- Phase 10 acceptance-order finding, Medium, resolved — the conditional
  `292/8` endpoint was first applied before the final clean-clone,
  independent-review, and local-candidate-selection prerequisites existed.
  Classification: checklist evidence order. Narrow root cause: the conditional
  post-review endpoint was treated as the current pre-review state.
  Correction: restore `ACCEPTANCE.md` byte-for-byte to its tracked `0/300`
  checkpoint, preserve the exact conditional ordinal map as audit evidence,
  run the final clean-clone and reviews first, and apply `292/8` only
  afterward. The smallest rerun exited `0`, printed
  `PHASE10_ACCEPTANCE_DEFERRED_OK`, and its log/status hashes are recorded
  under `Completed`.
- Phase 10 final checkpoint reviews, Medium, resolved — three independent
  reviews agreed that release content, local canary behavior, raw evidence,
  artifact identity, bounded history, workflow/test counts, and publication
  state were consistent at `ad61c22…`. Their only Medium finding was that
  active `STATUS.md` text still named `85ab081c…` and omitted the completed
  `ad61c22…` development, fresh-clone, artifact, and final-audit evidence.
  This record updates every active section and retains the exact paths,
  hashes, test totals, canary results, remote state, and `292/8` checklist
  result.
- Phase 10 final acceptance audit helper incidents, resolved — the first
  helper attempt used unavailable `Enumerator#filter_map` and exited `1`; the
  next attempt counted obsolete broad-test names and exited `1`. Both failure
  logs/statuses and hashes are retained under `Completed`. The corrected
  helper uses compatible iteration and the exact `test_1_*` through
  `test_7_*` declarations; it exited `0`, proved only intended check marks and
  summary counts changed, and confirmed all final local checklist invariants.
- Phase 10 final precommit review, no finding — an independent read-only
  review confirmed exact `300/292/8` counts and open ordinals, checkmark/count
  only acceptance changes, all `23` required STATUS headings in order, an
  unstaged two-file scope, valid whitespace, accurate parent-checkpoint versus
  candidate wording, unchanged remote refs, and no unsupported publication,
  hosted-CI, completion, `300/300`, final-report, or freeze claim. It reported
  no Critical, High, Medium, or Low finding.

## Open implementation risks

- Phase 7 is complete at exact clean commit
  `36e463bffc815bc61128ce8c1d95dd2a5dfaf719`: both fixture profiles, all 23
  canonical gates, all required metrics, and the clean-clone reproduction
  pass.
- Phase 8 is complete on exact published commit
  `92b92b8933a3e99bde9aa20acb6b5361dc1fbe68`; hosted run `30210775920`
  passed the complete canonical workflow.
- The separate Phase 9 final review has zero unresolved Critical, High,
  Medium, or Low finding. Exact correction commit
  `5ae530c54a0122e79f34d5a5135246255f95d923` passes complete development and
  clean-clone verification. Exact published status-only descendant
  `e52a9ed8308a76ae2acc46d81e4ebba967c73e94` passed hosted run
  `30213925614`, closing Phase 9.
- The primary local canary, corrected static release validator, and full local
  canary rerun on the corrected clean commit pass. The generated canary public
  key is local-only; the production operational authority remains a
  deployment-time Alignment Controller authority PDA input.
- Complete development and fresh-clone verification, artifact comparison, and
  final independent reviews pass on evidence checkpoint `ad61c22…`. The
  current `ACCEPTANCE.md` / `STATUS.md` record requires the same complete
  development and fresh-clone reruns on the resulting exact local
  release-candidate commit before handoff.
- Exact-candidate hosted CI remains unavailable until the user separately
  authorizes pushing the final local candidate. Consequently the final CI
  result/run-ID, zero-incomplete, and fully frozen acceptance items must remain
  unchecked after all locally authorized work is complete.

## Exact next action

Commit `ACCEPTANCE.md` and `STATUS.md` with the required identity as the local
release candidate. Run the complete development verifier on that exact clean
commit, then run the same verifier in a new fresh clone, byte-compare the
artifacts, and perform the final read-only diff/history/publication-state
review. Do not publish it. After those local results pass, request separate
authorization for the exact-candidate push and hosted verification.
