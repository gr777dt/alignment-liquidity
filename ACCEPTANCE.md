# Meteora Production Closure v3.0 Acceptance Checklist

A box may be checked only when all three forms of evidence exist:

1. The required production behavior or final artifact is implemented.
2. A matching automated test or deterministic validation command passes.
3. The exact command and result are recorded in `STATUS.md`.

Historical v2.0 results are baseline evidence only. A v3.0 box remains
unchecked until the final v3.0 implementation satisfies its complete criterion.

**Frozen total: 300 criteria.**
**Completed: 292.**
**Unchecked: 8.**
**Required broad behavioral test functions: exactly 7.**

Frozen quote identity:

- Mint: `So11111111111111111111111111111111111111112`
- Token program: `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`
- Decimals: `9`

## 33.1 Repository and durable memory — 9

- [x] v3.0 branch created from the exact clean starting commit.
- [x] AGENTS.md is v3.0 and current.
- [x] SPEC.md is v3.0 and current.
- [x] UPSTREAM.md is current.
- [x] ACCEPTANCE.md is complete and counted.
- [x] STATUS.md is current.
- [x] Source hierarchy is recorded.
- [x] Final active artifacts describe base/WSOL.
- [x] Every final claim has evidence.

## 33.2 Toolchain — 10

- [x] Rust 1.93.0.
- [x] Edition 2021.
- [x] Anchor CLI 1.0.2.
- [x] anchor-lang =1.0.2.
- [x] anchor-spl =1.0.2.
- [x] Agave 3.1.10.
- [x] Cargo.lock committed.
- [x] Exact Meteora source pin.
- [x] Exact matching IDL pin.
- [x] Clean locked build.

## 33.3 WSOL specialization — 15

- [x] WSOL mint constant exact.
- [x] WSOL token program exact.
- [x] WSOL decimals exact.
- [x] Base differs from WSOL.
- [x] Launch quote fixed to WSOL.
- [x] Pool token A is base.
- [x] Pool token B is WSOL.
- [x] WSOL source ATA canonical.
- [x] WSOL vault canonical.
- [x] WSOL badge sentinel canonical.
- [x] WSOL native-account state validated.
- [x] Unsynchronized lamport surplus handled.
- [x] Wrong quote rejected.
- [x] Wrong orientation rejected.
- [x] IDL updated.

## 33.4 Secure Config bootstrap — 11

- [x] Executable wrapper account validated.
- [x] ProgramData validated.
- [x] Loader ownership validated.
- [x] Upgrade authority parsed.
- [x] Bootstrap signer matched.
- [x] Operational authority stored.
- [x] Unauthorized signer rejected.
- [x] Wrong ProgramData rejected.
- [x] Immutable-before-init state rejected.
- [x] Duplicate Config initialization rejected.
- [x] Bootstrap support proof passes.

## 33.5 Protocol authority — 13

- [x] Canonical seeds.
- [x] System-owned.
- [x] Zero-data.
- [x] Non-executable.
- [x] Correct bump.
- [x] Correct source-ATA authority.
- [x] Correct pool creator.
- [x] Correct position owner.
- [x] Correct NFT owner.
- [x] Correct rent payer.
- [x] Correct invoke_signed path.
- [x] Rent maximum enforced.
- [x] Reserve enforced.

## 33.6 Base-mint validation — 11

- [x] Legacy base supported.
- [x] Actual base token program validated.
- [x] Base decimals validated.
- [x] Raw units used.
- [x] Permissionless Token-2022 profile exact.
- [x] Disabled TransferHook rule exact.
- [x] Badge-required profile exact.
- [x] Missing badge rejected.
- [x] Mismatched badge rejected.
- [x] Spoofed badge rejected.
- [x] Base profile stored and revalidated.

## 33.7 Pool — 14

- [x] Canonical customizable pool derived.
- [x] Existing-pool collision detected.
- [x] Correct base and WSOL mints.
- [x] Correct orientation.
- [x] Fixed 25-BPS fee.
- [x] Compounding mode 2.
- [x] 10,000 Compounding BPS.
- [x] Dynamic fee disabled.
- [x] Timestamp activation.
- [x] Immediate activation.
- [x] Alpha vault disabled.
- [x] Full-range Compounding values.
- [x] Exact creator.
- [x] Full post-CPI validation.

## 33.8 Position and permanent locking — 17

- [x] Canonical position-mint PDA.
- [x] Position mint signs.
- [x] Canonical position.
- [x] Canonical NFT account.
- [x] NFT account owned by protocol authority.
- [x] Position belongs to pool.
- [x] One position per base mint.
- [x] Exact dead-liquidity handling.
- [x] Initial lock exact.
- [x] Later lock exact.
- [x] Pool lock totals exact.
- [x] Position lock totals exact.
- [x] Zero unlocked after success.
- [x] Zero vested after success.
- [x] Initial flow atomic.
- [x] Later flow atomic.
- [x] Permanent removal rejected.

## 33.9 Debits and accounting — 17

- [x] Initial expected base debit.
- [x] Initial expected WSOL debit.
- [x] Transfer-fee-inclusive base handling.
- [x] Initial base maximum.
- [x] Initial WSOL maximum.
- [x] Rent maximum.
- [x] Later native base threshold.
- [x] Later native WSOL threshold.
- [x] Later wrapper base maximum.
- [x] Later wrapper WSOL maximum.
- [x] Checked subtraction.
- [x] Checked cumulative addition.
- [x] Underflow rejected.
- [x] Overflow rejected.
- [x] Actual values stored.
- [x] Caller maxima never stored as actuals.
- [x] Rollback after post-CPI failure.

## 33.10 Prefunded accounts — 10

- [x] Pool prefunding supported.
- [x] Position prefunding supported.
- [x] NFT-mint prefunding supported.
- [x] NFT-account prefunding supported.
- [x] Base-vault prefunding supported.
- [x] WSOL-vault prefunding is supported for every `P >= 0` when the canonical future account is System-owned, zero-data, and non-executable, independently of whether `P` is below, equal to, or above `R`.
- [x] Incorrect owner rejected.
- [x] Populated data rejected.
- [x] Executable account rejected.
- [x] Reduced actual rent debit measured.

## 33.11 Vault and WSOL surplus — 11

- [x] Tracked liabilities include protocol fees.
- [x] Initial base-vault token surplus is zero and initial WSOL-vault token surplus equals `max(P - R, 0)` exactly.
- [x] Positive base token surplus accepted.
- [x] Positive prefund-derived synchronized WSOL surplus is accepted as donated canonical-vault value and excluded from protocol liquidity, protocol deposits, tracked reserves, protocol fees, source debit, Launch cumulative WSOL deposited, and permanently locked liquidity.
- [x] Base surplus preserved.
- [x] WSOL token surplus, including prefund-derived initial surplus, is measured before and preserved exactly after every later add-and-lock.
- [x] Vault deficit rejected.
- [x] WSOL unsynchronized lamport surplus accepted.
- [x] Synchronized WSOL token surplus and unsynchronized lamport surplus are measured independently; both may be positive, neither enters the other's accounting, and neither is consumed or altered by a wrapper operation.
- [x] Expected initial surplus and physical-versus-tracked vault accounting use checked arithmetic and cover every required `P`/`R` boundary.
- [x] Post-swap behavior coherent.

## 33.12 Tests — 16

- [x] Exactly seven broad tests.
- [x] Broad Test 1 passes.
- [x] Broad Test 2 passes.
- [x] Broad Test 3 passes.
- [x] Broad Test 4 passes.
- [x] Broad Test 5 passes.
- [x] Broad Test 6 passes.
- [x] Broad Test 7 passes.
- [x] Secure-bootstrap support test passes.
- [x] Unit/support tests pass.
- [x] Fixture integrity passes.
- [x] Source-fixture seven-test suite passes.
- [x] Deployed-fixture seven-test suite passes.
- [x] Tests deterministic.
- [x] One bounded harness.
- [x] Fresh ledger behavior deterministic.

## 33.13 Metrics — 12

- [x] Permissionless Token-2022 base/WSOL initialization CU recorded.
- [x] Prefunded initialization CU recorded.
- [x] Badge-required initialization CU recorded.
- [x] Normal add CU recorded.
- [x] Surplus add CU recorded.
- [x] Post-swap add CU recorded.
- [x] Bootstrap CU recorded.
- [x] Every required case has at least 10% CU headroom.
- [x] Transaction sizes recorded.
- [x] Every required case has at least 5% size headroom.
- [x] Account counts recorded.
- [x] Signer and writable counts recorded.

## 33.14 Reproducibility and CI — 12

- [x] Canonical script exists.
- [x] Canonical script exits zero locally.
- [x] Final clean clone exits zero.
- [x] No untracked dependency.
- [x] Fixture regeneration exact.
- [x] Final ELF hash recorded.
- [x] Final IDL hash recorded.
- [x] Single CI workflow exists.
- [x] CI installs exact tools.
- [x] CI runs canonical script.
- [ ] CI green on final commit.
- [ ] Workflow run ID recorded.

## 33.15 Final review — 7

- [x] Separate review completed.
- [x] Critical findings resolved.
- [x] High findings resolved.
- [x] Medium findings resolved.
- [x] Resolutions have regression evidence.
- [x] Low/informational findings recorded.
- [x] Full verification rerun after review changes.

## 33.16 Release readiness — 11

- [x] Final commit identified.
- [x] Final branch or tag identified.
- [x] Source and deployed Meteora hashes recorded.
- [x] WSOL constants recorded.
- [x] Deployment manifest complete.
- [x] Secure Config-bootstrap sequence complete.
- [x] Local canary sequence complete.
- [x] Canary passes against deployed Meteora fixture.
- [ ] STATUS.md reports zero incomplete criteria.
- [x] Final diff contains acceptance-mapped changes only.
- [ ] Module frozen.

## Cross-cutting explicit goal requirements — 104

- [x] The prior v2.0 branch remains preserved as historical evidence.
- [x] Publication remains a separate explicit repository action.
- [ ] Phases 0–10 execute in order and every phase exit condition is recorded.
- [x] Every command failure follows and records the complete section 32 procedure.
- [x] Every final build, test, metric, and review result names the exact commit and dependency graph.
- [x] Canonical Config PDA, version, reserve, Config bump, and protocol-authority bump are validated and stored.
- [x] Operational authority is non-default, stored exactly, and required by every later privileged flow.
- [x] Launch PDA derives exactly from `[b"launch", base_mint]`.
- [x] Exactly one Launch may register per base mint and duplicate registration is rejected.
- [x] Launch persists the complete frozen v3.0 field set.
- [x] Launch becomes Active only after all initialization and lock postconditions and later additions require Active.
- [x] Canonical base source ATA address, program owner, mint, authority, usable state, and raw amount are validated.
- [x] Canonical WSOL uses its badge sentinel address without requiring initialized badge data.
- [x] Exact Meteora program ID is validated.
- [x] Canonical Meteora pool authority is validated.
- [x] Canonical Meteora event authority is validated.
- [x] Canonical base vault is validated.
- [x] Base and WSOL badge accounts are supplied and validated in exact token-A/token-B order.
- [x] Initial price uses bounded Q64.64 `sqrt(raw WSOL units / raw base units)` semantics.
- [x] Initial liquidity must exceed pinned dead liquidity.
- [x] Frozen pool identity and configuration are revalidated before every later addition while documented mutable fields remain permitted.
- [x] Every later addition uses the same canonical position.
- [x] Pool liquidity increases by exactly `liquidity_delta`.
- [x] Position unlocked liquidity increases by exactly `liquidity_delta` before permanent locking.
- [x] Initialization event contents are emitted and validated.
- [x] Later-liquidity event contents are emitted and validated.
- [x] Requested, actual, remaining, and percentage compute units are recorded for every required transaction.
- [x] Effective transaction-size ceiling, remaining bytes, and percentage headroom are recorded.
- [x] Instruction count is recorded for every required transaction.
- [x] Canonical verification script implements all 23 mandatory section 26 gates.
- [x] Clean-clone ELF and IDL are byte-compared with development artifacts or exact platform differences are recorded.
- [x] CI enforces download checksums, useful failure-log retention, and cache safety.
- [x] Final review uses a clean checkout, every required input/topic, and the required finding-record schema.
- [ ] Final completion report contains all 22 mandatory fields.
- [x] AGENTS.md requires every agent turn to begin by reading AGENTS.md, SPEC.md, ACCEPTANCE.md, UPSTREAM.md, and STATUS.md completely in the required order before any assignment, inspection, command, or edit.
- [x] AGENTS.md requires exact successful and failed commands, exit statuses, log paths, hashes, slots, program addresses, account addresses, and metrics to be recorded.
- [x] STATUS.md uses exactly the mandated top-level heading sequence without additional top-level sections.
- [x] Final local delivery has a clean v3.0 worktree and one fully verified commit or intentional small commit series, with the exact final SHA reported.
- [x] Cargo remains the package manager, compatibility-sensitive resolved versions remain pinned, and no unrelated dependency is upgraded.
- [x] The canonical WSOL mint account owner, initialized legacy-mint profile, and stored Launch quote profile are validated exactly.
- [x] A required base TokenBadge validates canonical address, Meteora ownership, exact account length, discriminator, embedded mint, and required zero padding or pinned layout fields.
- [x] Stable errors cover wrong WSOL mint, wrong WSOL token program, wrong WSOL decimals, base equal to WSOL, wrong A/B orientation, wrong WSOL ATA, wrong WSOL vault, wrong WSOL badge sentinel, and invalid WSOL native-account state.
- [x] WSOL is not caller-selectable as a product parameter; any retained explicit quote account is validation-only.
- [x] The initialization flow deposits actual base-token and synchronized source WSOL, permanently locks the resulting liquidity, and records only the measured source-account WSOL debit in Launch cumulative accounting.
- [x] Later add-and-lock requires `liquidity_delta > 0`.
- [x] The source-built Meteora fixture and matching IDL are freshly rebuilt from the exact commit, tree, command, and frozen toolchain, with sizes, SHA-256 values, and byte comparisons recorded.
- [x] A fresh finalized deployed-Meteora program and ProgramData capture records context slot, deployment slot, ProgramData address, current upgrade authority, ELF path, size, and SHA-256.
- [x] The source-built and deployed Meteora fixtures are separately named, compared explicitly, and their behavioral and wrapper-interface relationship is recorded.
- [x] A committed same-context finalized WSOL mint and badge-sentinel response records complete account metadata, raw bytes and hashes, canonical derivation and lookup result, and pinned-library decode.
- [x] Deterministic runtime WSOL proof covers canonical native-mint exposure, runtime creation of the protocol-authority WSOL ATA, lamport funding plus `sync_native`, positive unsynchronized surplus, underbacking, invalid reserve, and non-native rejection.
- [x] The final deterministic token-fixture set contains canonical WSOL setup, legacy base, permissionless Token-2022 base, transfer-fee base, badge-required base and canonical badge, donor base, and donor WSOL accounts.
- [x] Every committed synthetic fixture validates address, owner, raw-data length, decimals, extension list, badge derivation and layout, raw-data hash, ATA derivation, and WSOL native-account state, and regenerates byte-for-byte.
- [x] The exact same seven broad test source functions and assertions run against both Meteora fixtures with deterministic validator-state reset between suites.
- [x] The explicit 1,400,000-compute-unit request remains the ceiling unless the pinned runtime provides exact evidence for another effective value.
- [x] Clean-clone evidence records the clone path, exact commit, commands, exit statuses, summarized results, and confirms every final result references that same passing commit.
- [x] CI uses exactly one operating-system target, one frozen dependency graph, and a clean hosted runner.
- [ ] The final report states total, completed, and unchecked v3.0 criteria; broad-test count; focused unit/support-test count; and final verification commit.
- [x] The Meteora module exposes the frozen four-flow lifecycle and semantically exact interfaces: secure Config initialization, fixed-WSOL Launch registration, `initialize_meteora_compounding_pool(init_sqrt_price: u128, initial_liquidity: u128, max_base_debit: u64, max_quote_debit: u64, max_rent_debit_lamports: u64)`, and `add_and_lock_meteora_liquidity(liquidity_delta: u128, max_base_debit: u64, max_quote_debit: u64)`, with `max_quote_debit` interpreted as synchronized raw WSOL.
- [x] Before initialization CPIs, the wrapper snapshots protocol-authority lamports, base-source balance, WSOL-source balance, WSOL-source unsynchronized surplus, and `P` at the future canonical WSOL vault; after execution it reloads every affected account and validates the exact initial surplus result.
- [x] Before later add-and-lock CPIs, the wrapper snapshots complete tracked, physical, token-surplus, and native-lamport-surplus values, including prefund-derived WSOL surplus, and proves exact preservation after reloading every affected account.
- [x] Every canonical deterministic creation account accepts any zero or positive lamport balance while System-owned, zero-data, and non-executable; WSOL-vault eligibility has no limit relative to `R`, and successful initialization assigns every account its exact final owner and data.
- [x] An already initialized canonical customizable pool returns the specific collision result, reports the conflicting pool address, leaves Launch Uninitialized, and leaves all sources and canonical accounts unchanged.
- [x] No genuine product blocker is claimed without exact canonical WSOL state, source/account evidence, binary/IDL evidence, deterministic reproduction, and identification of the precise unsupported canonical or atomic guarantee.
- [x] Phase 0 records branch, HEAD, clean status, tracked files, remote, and reproduces the inherited locked host checks.
- [x] Every former-quote-only active file, fixture, script, environment flag, acceptance item, and status entry is removed or replaced.
- [x] Reusable Meteora, Token-2022, badge-required-base, source-ATA, PDA, and generic integration evidence is retained.
- [x] The v3.0 checklist is reset and no historical v2.0 result receives v3.0 completion credit.
- [x] AGENTS.md encodes every section 5.1 operating rule, including baseline preservation, acceptance mapping, status updates, compact subcases, evidence reuse, and immediate freeze.
- [x] UPSTREAM.md contains every enumerated Meteora and WSOL fact, each tied to exact source, account, deterministic command, or hash evidence.
- [x] STATUS.md remains concise, current, and factual and is updated after every required discovery, failure, milestone, fixture change, test, metric, or review finding.
- [x] Acceptance completion itself enforces implemented behavior, a passing deterministic proof, and matching exact STATUS.md evidence.
- [x] The exact Meteora CPI repository, commit, release, program ID, matching IDL artifact commit, and IDL/lockfile relationship remain pinned together.
- [x] One-global-Config, one-global-protocol-authority, and one shared canonical protocol-authority WSOL ATA are enforced alongside one Launch, pool, position, and canonical base-source ATA per base mint.
- [x] Protocol authority is SOL-funded and its address, bump, owner, data length, and executable state are revalidated before every relevant CPI.
- [x] The wrapper executable account is canonically linked to the supplied ProgramData account.
- [x] ProgramData deserializes as the correct upgradeable-loader state.
- [x] ProgramData belonging to another program is independently rejected.
- [x] `initialize_config` requires the exact canonical Config, protocol authority, bootstrap signer, wrapper executable, ProgramData, and System Program account set.
- [x] Launch stores the legacy quote token program and quote decimals `9` exactly in addition to the canonical Legacy WSOL quote profile.
- [x] The WSOL source owner program, mint, token authority, initialized usable state, and synchronized raw amount are explicitly validated.
- [x] WSOL source and vault accounts require a valid native reserve and `lamports >= reserve + synchronized_amount` in production validation.
- [x] WSOL mint, program, decimals, profile, orientation, source, vault, and sentinel are independently reasserted at every boundary where each field or account is supplied, stored, or relevant.
- [x] Every Token-2022 extension on a base mint is decoded before the pinned Meteora rules are applied.
- [x] The accepted base profile is revalidated before every later addition and immediately before each sensitive lock CPI.
- [x] Sensitive identities and mint profiles are revalidated immediately before the initial permanent lock.
- [x] The initialized WSOL vault is independently proven native and correctly backed, its exact runtime reserve `R` is validated, and its observed initial synchronized surplus equals `max(P - R, 0)`.
- [x] Later add-and-lock starts only when position unlocked liquidity and vested liquidity are both zero.
- [x] Later-flow sensitive identities are revalidated after add and before lock, and every affected account is reloaded before measurements and postconditions.
- [x] Broad Test 1 table-drives `P = 0`, `0 < P < R`, `P = R`, `P = R + 1`, and a larger deterministic above-`R` value; every initialization succeeds with exact `max(P - R, 0)` surplus, exact final account shape, reduced rent debit, full lock, Active Launch, retained authority reserve, zero initial base surplus, and source-debit-only cumulative accounting.
- [x] Broad Test 3 performs deterministic base and WSOL vault transfers from unrelated donors and records both pre-operation surpluses.
- [x] Focused native-account tests separately prove exact backing and that native-token transfer preserves pre-existing extra lamports.
- [x] The pure unordered customizable-pool PDA unit proof is retained.
- [x] Broad Test 4 executes every specified substitution, requires meaningful logs and no mutation, then proves valid badge-required-base/WSOL success.
- [x] Broad Test 5 proves exact rollback snapshots for every specified account in both initialization and later-add post-CPI failure paths.
- [x] Broad Test 6 executes a real swap, derives expected output and fees, separates LP reserve, protocol, and pending fees, validates native WSOL, then performs post-swap add-and-lock.
- [x] Broad Test 7 reaches the downstream authorized-liquidity check and documents its permanent-lock state-proof boundary.
- [x] Every section 24 focused invariant, including table-driven `P`/`R` boundary calculation and checked physical/tracked/surplus accounting, and every inherited PDA, layout, fee, arithmetic, authority, and state-transition test remains present and passes.
- [x] Every intended source, test, fixture, IDL, script, workflow, lockfile, and canonical document is committed before clean-clone verification.
- [x] Final review begins only after deterministic tests pass and uses a clean checkout of the exact final commit.
- [ ] Every review-driven change reruns both the complete canonical verifier and CI.
- [x] The release package records the final wrapper ID, Config and protocol-authority PDAs, bootstrap accounts and arguments, intended authority, reserve, and required SOL funding.
- [x] The release package records Launch, position, Meteora, and source-ATA derivations; instruction arguments; events; postconditions; diagnostics; compute recommendation; size result; and deployed snapshot slot and hash.
- [x] The canary uses the final ELF, a disposable base, canonical WSOL, trivial bounded amounts, final authority, and canonical source ATAs.
- [x] The canary performs initialization and one later add-and-lock, verifying state after each on local Agave with the deployed Meteora fixture, canonical WSOL, and final wrapper ELF.
