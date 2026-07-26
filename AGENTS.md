# Meteora Production Closure v3.0 Working Agreement

This repository is executing one bounded production-closure pass for the
base-token / canonical-WSOL Meteora DAMM v2 module.

## Mandatory start-of-turn reading

At the beginning of every agent turn, before assigning work, inspecting state,
running commands, or editing any file, read this file and then read these
complete durable-memory files in order:

1. `SPEC.md`
2. `ACCEPTANCE.md`
3. `UPSTREAM.md`
4. `STATUS.md`

Do not begin task work until all five files have been read completely. Treat
them as durable memory and re-read the relevant source whenever a requirement,
upstream fact, or current-state claim is uncertain.

## Source-of-truth hierarchy

When sources conflict, use this exact order:

1. The frozen user goal for Meteora Production Closure v3.0
2. `SPEC.md`
3. `ACCEPTANCE.md`
4. `UPSTREAM.md`
5. `AGENTS.md`
6. `STATUS.md`
7. Current implementation
8. Comments, temporary notes, and assumptions

Do not weaken, narrow, reinterpret, or replace a v3.0 requirement because the
generic baseline or a historical quote-specific test already passes.

## Frozen product scope

For every registered base mint, the final module:

- fixes canonical WSOL mint
  `So11111111111111111111111111111111111111112` as quote/token B;
- fixes legacy SPL Token
  `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA` and nine decimals for WSOL;
- securely bootstraps Config through the wrapper's current deployment
  authority, which selects the stored operational authority;
- creates one canonical Meteora DAMM v2 customizable Compounding pool and one
  canonical protocol-owned position per base mint;
- stores base as token A and WSOL as token B;
- permanently locks every lockable unit of initial liquidity atomically;
- permanently locks every later addition atomically in the same position;
- preserves zero unlocked and zero vested position liquidity;
- remains operational with eligible prefunded deterministic accounts,
  unsolicited base/WSOL vault-token surplus, and harmless unsynchronized WSOL
  lamport surplus;
- passes the same exactly seven broad tests against both the reproducible
  source-built and freshly pinned deployed Meteora fixtures;
- records exact dependency evidence, metrics, clean-clone verification, CI,
  final review, and canary evidence; and
- freezes immediately when every acceptance criterion passes simultaneously.

Work that does not map directly to a v3.0 acceptance criterion is outside
scope.

## Required process

- Preserve the verified generic implementation as the baseline. Make surgical,
  acceptance-mapped changes only.
- Map every code, test, fixture, script, workflow, and document change to a
  frozen acceptance criterion.
- Update `STATUS.md` after every meaningful discovery, command result,
  implementation milestone, fixture change, test result, metric result, review
  finding, or verification result.
- For every meaningful evidence-producing action, successful or failed, record
  the exact command, exit status, relevant persistent log path, hashes, slots,
  program addresses, account addresses, and metrics in `STATUS.md`.
- For every failed command or test, additionally record its classification,
  narrow root cause, correction, smallest affected rerun, and rerun result
  before continuing.
- Keep `STATUS.md` in the exact top-level heading sequence required by
  `SPEC.md`; place verification-incident details within an existing required
  section rather than adding top-level headings.
- Reuse upstream evidence only where its exact commit, tree, slot, command,
  response, hash, address, and source location remain valid.
- Record every failed command, exit status, classification, narrow root cause,
  correction, and smallest rerun before continuing.
- Check an `ACCEPTANCE.md` item only when all three exist:
  implemented production behavior, passing deterministic evidence, and a
  matching exact `STATUS.md` record.
- Continue through the fixed Phase 0–10 order until all acceptance items pass
  together. Partial passing subsets are progress, not completion.
- Freeze the module immediately after completion; do not add unrelated cleanup
  or speculative features.

## Code and dependency boundaries

- Keep modules small, domain-oriented, and narrowly named.
- Keep shared types, errors, constants, seeds, checked arithmetic, and pure
  validation in `core/` only when genuinely shared.
- Keep Meteora-specific logic under `features/meteora/`.
- Keep side effects at instruction, CPI, RPC, filesystem, fixture, and workflow
  edges.
- Preserve inward dependency direction and narrow public APIs.
- Use dependency injection or narrow adapters at external boundaries where
  deterministic tests need substitutes.
- Add no general-purpose abstraction for hypothetical reuse.
- Keep helpers directly connected to a frozen invariant and cover deterministic
  helpers with focused tests.
- Retain Rust 1.93.0, edition 2021, Anchor 1.0.2, Agave 3.1.10, the committed
  lockfile, compatibility-sensitive resolved versions, exact Meteora source
  pin, and matching IDL.
- Do not upgrade unrelated dependencies.

## Test and fixture rules

- Maintain exactly one broad integration harness.
- Maintain exactly seven broad behavioral integration test functions.
- Use compact table-driven subcases inside those seven tests.
- Keep bootstrap, fixture integrity, WSOL constants/native-account behavior,
  PDA, layout, arithmetic, and other small invariants in focused unit/support
  tests.
- Run the same seven source functions and assertions against both Meteora
  fixtures.
- Reset validator state deterministically between fixture suites.
- Regenerate every synthetic fixture into a fresh temporary directory and
  compare committed bytes.
- Record exact fixture paths, source commits, RPC slots, ProgramData addresses,
  upgrade authorities, sizes, SHA-256 hashes, and validation results.
- Measure actual compute consumption, transaction size, account count, signer
  count, writable count, and instruction count for every required transaction.
- Require at least 10% compute headroom and 5% transaction-size headroom.

## Reproducibility and operations

- Use the dedicated `alignment-liquidity-v3` tmux session for long-running
  builds, validator work, captures, tests, and CI monitoring.
- Keep persistent logs under ignored `.codex-logs/`.
- Use `scripts/verify-meteora-wsol.sh` as the sole canonical final verification
  entry point.
- Use exactly one required GitHub Actions workflow, which invokes that script.
- Never make verification depend on an untracked deploy keypair, another
  checkout, a local-only fixture, or undocumented environment state.
- For local validator testing, build the declared wrapper with
  `anchor build --ignore-keys` and load that ELF at the frozen wrapper ID.
- Preserve exactly named source-built and deployed-program Meteora fixtures.
- Keep commit author and committer attribution linked to GitHub user
  `gr777dt <302641503+gr777dt@users.noreply.github.com>`.
- Publication, pushing, merging, and tagging require the corresponding phase
  and explicit repository authority from the user.

## Completion discipline

The final commit is complete only when:

- every frozen v3.0 acceptance box has implementation, deterministic evidence,
  and a matching `STATUS.md` record;
- exactly seven broad tests pass against both Meteora fixtures;
- all focused tests, fixture proofs, headroom assertions, canonical local
  verification, clean-clone verification, and CI pass on that same commit;
- the separate final review has no unresolved Critical, High, or Medium
  findings;
- final documents, hashes, deployment manifest, and canary sequence reference
  that same commit; and
- no further Meteora contract change is required before a controlled canary.
