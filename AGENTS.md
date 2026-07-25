# Meteora Production Closure v2.0 Working Agreement

This repository is executing one bounded production-closure pass for the
launched-token / official-PUMP Meteora DAMM v2 module.

## Mandatory reading order

Before editing production code, tests, fixtures, scripts, workflows, or release
artifacts, read these durable-memory files in order:

1. `SPEC.md`
2. `ACCEPTANCE.md`
3. `UPSTREAM.md`
4. `STATUS.md`

Read this file before assigning or beginning work. Re-read the relevant
sections whenever a requirement, upstream fact, or current-state claim is
uncertain.

## Source-of-truth hierarchy

When sources conflict, use this order:

1. The frozen user goal for Meteora Production Closure v2.0
2. `SPEC.md`
3. `ACCEPTANCE.md`
4. `UPSTREAM.md`
5. `AGENTS.md`
6. `STATUS.md`
7. Current implementation
8. Comments and temporary working notes

Do not weaken, narrow, reinterpret, or replace a v2.0 requirement merely
because the historical v1 implementation or tests already pass.

## Frozen product scope

The final module:

- fixes official PUMP mint
  `pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn` as quote/token B;
- securely bootstraps Config through the wrapper's current upgrade authority;
- creates one canonical Meteora DAMM v2 Compounding pool and one canonical
  protocol-owned position for each launched-token base;
- permanently locks all lockable initial liquidity atomically;
- permanently locks every later addition atomically in the same position;
- remains live under harmless deterministic-account lamport prefunding and
  unsolicited token-vault surplus;
- passes the same exactly seven broad tests against both the reproducible
  source-built and pinned live-deployed Meteora fixtures;
- records exact production dependency snapshots, transaction headroom,
  clean-clone verification, CI, adversarial review, and canary evidence; and
- freezes immediately when all 192 acceptance criteria pass simultaneously.

Work that does not map directly to a v2.0 acceptance criterion is outside
scope.

## Required process

- Preserve the current tested architecture as the baseline. Make surgical,
  acceptance-mapped changes only.
- Update `STATUS.md` after every meaningful discovery, command failure, code
  milestone, fixture change, test result, metric result, review finding, or
  verification result.
- Reuse completed upstream research only where its exact commit, slot, command,
  response, hash, and source location remain valid.
- Record every failed command, exit status, classification, narrow root cause,
  fix, and smallest rerun before continuing.
- Check an `ACCEPTANCE.md` item only when all three exist:
  production implementation, passing deterministic evidence, and a matching
  exact `STATUS.md` record.
- Continue until all acceptance items pass together. Partial green subsets are
  progress, not completion.
- Freeze the module immediately after completion; do not add opportunistic
  cleanup or unrelated features.

## Code and dependency boundaries

- Keep modules small, domain-oriented, and narrowly named.
- Keep shared types, errors, constants, seeds, checked arithmetic, and pure
  validation in `core/` only when genuinely shared.
- Keep Meteora-specific logic under `features/meteora/`.
- Keep side effects at instruction, CPI, RPC, filesystem, fixture, and workflow
  edges.
- Preserve inward dependency direction and narrow public APIs.
- Add no general-purpose abstraction for hypothetical reuse.
- Keep helper functions directly connected to a frozen invariant and cover
  deterministic helpers with focused tests.
- Retain Rust 1.93.0, edition 2021, Anchor 1.0.2, Agave 3.1.10, the committed
  lockfile, compatibility-sensitive resolved versions, the exact Meteora source
  pin, and matching IDL.
- Do not upgrade unrelated dependencies.

## Test and fixture rules

- Maintain exactly one broad integration harness.
- Maintain exactly seven broad behavioral integration test functions.
- Put bootstrap proof, fixture integrity, PDA, layout, arithmetic, and other
  small invariants in focused unit/support tests so the broad count stays seven.
- Run those same seven source functions and assertions against both Meteora
  fixtures.
- Reset shared validator state deterministically between fixture suites.
- Regenerate every synthetic fixture into a fresh temporary directory and
  compare bytes.
- Record exact fixture paths, source commits, RPC slots, ProgramData addresses,
  upgrade authorities, sizes, and SHA-256 hashes.
- Measure actual compute consumption, serialized transaction size, account
  count, signer count, writable count, and instruction count for every required
  representative transaction.

## Reproducibility and operations

- Use the dedicated `alignment-liquidity-v2` tmux session for long-running
  builds, validator work, captures, tests, and CI monitoring.
- Keep persistent command logs under the ignored `.codex-logs/` directory.
- Use `scripts/verify-meteora.sh` as the sole canonical final verification entry
  point.
- Use exactly one required GitHub Actions workflow, which invokes that script.
- Never make the fresh-clone verification depend on an untracked program deploy
  keypair, old checkout, local fixture, or undocumented environment state.
- For local validator testing, build the declared wrapper with
  `anchor build --ignore-keys`; Anchor's validator configuration must load the
  resulting ELF at the frozen program ID.
- Keep commit author and committer attribution linked to GitHub user `gr777dt`.

## Completion discipline

The final commit is complete only when:

- all 192 acceptance boxes are checked with three-part evidence;
- exactly seven broad tests pass against both Meteora fixtures;
- all focused tests, fixture proofs, headroom assertions, local verification,
  clean-clone verification, and CI pass on that same commit;
- the isolated final review has no unresolved Critical, High, or Medium
  findings;
- `STATUS.md`, hashes, release manifest, and canary sequence all reference that
  same commit; and
- no further Meteora contract change is required before a controlled canary.
