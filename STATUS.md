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

`4121271b4ba86f4e915a90da885f06494288a905` on local branch
`agent/meteora-production-closure-v2`, before the first v2.0 implementation
commit.

## Phase

Phase 2 — capture finalized official PUMP and live Meteora production
dependencies and build deterministic fixtures.

## Frozen product definition

For each launched token, securely register official PUMP mint
`pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn` as the fixed quote/token B,
initialize exactly one canonical Meteora DAMM v2 Compounding pool and one
protocol-owned position, and atomically permanently lock all initial and later
liquidity. The final release must also satisfy secure Config bootstrap,
prefunded-account and vault-surplus liveness, dual Meteora fixture
compatibility, measured transaction headroom, clean-clone verification,
canonical CI, adversarial review, and canary-package requirements.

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
  checklist. Eight repository/durable-memory criteria currently have complete
  implementation, deterministic validation, and this status record; 184 remain
  unchecked.
- Verified the required `STATUS.md` structure, source hierarchy, official PUMP
  constant text, exactly-seven test requirement, checklist counts, and
  whitespace validity.

## In progress

- Capturing official PUMP mint and canonical badge through a finalized
  mainnet RPC response.
- Capturing the live Meteora program and ProgramData at finalized commitment.

## Remaining

- Phases 1 through 10 from the frozen v2.0 work sequence.

## Current blocker

None.

## Last verified command

```text
test "$(rg -c '^- \[[ x]\]' ACCEPTANCE.md)" -eq 192
test "$(rg -c '^- \[x\]' ACCEPTANCE.md)" -eq 8
test "$(rg -c '^- \[ \]' ACCEPTANCE.md)" -eq 184
test "$(rg -c '^\s*#\[test\]' tests/src/meteora_integration.rs)" -eq 7
git diff --check
```

## Last verified result

All commands exited zero. The v2.0 checklist has exactly 192 criteria: 8 checked
and 184 unchecked. The existing integration source still has exactly seven
broad test functions. All five documents contain the frozen target and pass
`git diff --check`.

## Current repository state

- Branch: `agent/meteora-production-closure-v2`, created from `origin/main`.
- Remote: `https://github.com/gr777dt/alignment-liquidity.git`.
- Imported canonical Markdown documents are currently uncommitted.
- No production source has been changed.
- The pre-existing `shared_chat_transcript.txt` remains local-only and is
  excluded through `.git/info/exclude`; it is not a project dependency.

## Files changed

- `AGENTS.md` — v2.0 working agreement and completion discipline.
- `SPEC.md` — complete frozen v2.0 specification and fixed phase sequence.
- `UPSTREAM.md` — v2.0 evidence record with source facts and explicit pending
  PUMP/live-capture fields.
- `ACCEPTANCE.md` — fixed counted 192-item v2.0 checklist.
- `STATUS.md` — current Phase 2 evidence and next action.

## PUMP snapshot

Pending finalized capture and independent decoding in Phase 2.

## Meteora source fixture

Historical fixture present at `tests/fixtures/cp_amm.so`; its reported
1,523,720-byte size and SHA-256 were reverified as
`b25ffdcbd984891d937500cddbcb8f1a7c29d13d92d4e40f1acdbb86c0ff2d63`
from this workspace. The matching 153,207-byte IDL hash is
`77dbfc4eb160873fc0e3a6d793765bdd4d8a41abd025907ed0defc0dd09db4c7`.

## Meteora deployed fixture

Pending fresh finalized capture in Phase 2. The historical observed dump is
orientation only and is not final evidence.

## Compute and transaction metrics

Pending instrumentation and measurement in Phase 7.

## Security review findings

No v2.0 final adversarial review has occurred. The isolated review is Phase 9.

## Open implementation risks

- Secure ProgramData/upgrade-authority bootstrap is not implemented.
- Official PUMP is not yet hard-enforced as token B.
- Prefunded downstream-account liveness is not yet implemented or verified.
- Existing vault coherence rejects harmless positive surplus.
- Live-deployed Meteora fixture compatibility is not yet tested.
- Required compute/size/account metrics, canonical verification script, CI,
  clean-clone proof, final review, and canary package do not yet exist.

## Exact next action

Fetch official PUMP and its canonical badge in one finalized
`getMultipleAccounts` response, preserve the raw response, derive and decode
the profile with pinned libraries, then capture the live Meteora
program/ProgramData and deployed ELF at finalized commitment.
