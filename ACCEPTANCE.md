# Meteora Production Closure v3.0 Acceptance Checklist

A box may be checked only when all three forms of evidence exist:

1. The required production behavior or final artifact is implemented.
2. A matching automated test or deterministic validation command passes.
3. The exact command and result are recorded in `STATUS.md`.

Historical v2.0 results are baseline evidence only. A v3.0 box remains
unchecked until the final v3.0 implementation satisfies its complete criterion.

**Frozen total: 300 criteria.**
**Completed: 0.**
**Unchecked: 300.**
**Required broad behavioral test functions: exactly 7.**

Frozen quote identity:

- Mint: `So11111111111111111111111111111111111111112`
- Token program: `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`
- Decimals: `9`

## 33.1 Repository and durable memory — 9

- [ ] v3.0 branch created from the exact clean starting commit.
- [ ] AGENTS.md is v3.0 and current.
- [ ] SPEC.md is v3.0 and current.
- [ ] UPSTREAM.md is current.
- [ ] ACCEPTANCE.md is complete and counted.
- [ ] STATUS.md is current.
- [ ] Source hierarchy is recorded.
- [ ] Final active artifacts describe base/WSOL.
- [ ] Every final claim has evidence.

## 33.2 Toolchain — 10

- [ ] Rust 1.93.0.
- [ ] Edition 2021.
- [ ] Anchor CLI 1.0.2.
- [ ] anchor-lang =1.0.2.
- [ ] anchor-spl =1.0.2.
- [ ] Agave 3.1.10.
- [ ] Cargo.lock committed.
- [ ] Exact Meteora source pin.
- [ ] Exact matching IDL pin.
- [ ] Clean locked build.

## 33.3 WSOL specialization — 15

- [ ] WSOL mint constant exact.
- [ ] WSOL token program exact.
- [ ] WSOL decimals exact.
- [ ] Base differs from WSOL.
- [ ] Launch quote fixed to WSOL.
- [ ] Pool token A is base.
- [ ] Pool token B is WSOL.
- [ ] WSOL source ATA canonical.
- [ ] WSOL vault canonical.
- [ ] WSOL badge sentinel canonical.
- [ ] WSOL native-account state validated.
- [ ] Unsynchronized lamport surplus handled.
- [ ] Wrong quote rejected.
- [ ] Wrong orientation rejected.
- [ ] IDL updated.

## 33.4 Secure Config bootstrap — 11

- [ ] Executable wrapper account validated.
- [ ] ProgramData validated.
- [ ] Loader ownership validated.
- [ ] Upgrade authority parsed.
- [ ] Bootstrap signer matched.
- [ ] Operational authority stored.
- [ ] Unauthorized signer rejected.
- [ ] Wrong ProgramData rejected.
- [ ] Immutable-before-init state rejected.
- [ ] Duplicate Config initialization rejected.
- [ ] Bootstrap support proof passes.

## 33.5 Protocol authority — 13

- [ ] Canonical seeds.
- [ ] System-owned.
- [ ] Zero-data.
- [ ] Non-executable.
- [ ] Correct bump.
- [ ] Correct source-ATA authority.
- [ ] Correct pool creator.
- [ ] Correct position owner.
- [ ] Correct NFT owner.
- [ ] Correct rent payer.
- [ ] Correct invoke_signed path.
- [ ] Rent maximum enforced.
- [ ] Reserve enforced.

## 33.6 Base-mint validation — 11

- [ ] Legacy base supported.
- [ ] Actual base token program validated.
- [ ] Base decimals validated.
- [ ] Raw units used.
- [ ] Permissionless Token-2022 profile exact.
- [ ] Disabled TransferHook rule exact.
- [ ] Badge-required profile exact.
- [ ] Missing badge rejected.
- [ ] Mismatched badge rejected.
- [ ] Spoofed badge rejected.
- [ ] Base profile stored and revalidated.

## 33.7 Pool — 14

- [ ] Canonical customizable pool derived.
- [ ] Existing-pool collision detected.
- [ ] Correct base and WSOL mints.
- [ ] Correct orientation.
- [ ] Fixed 25-BPS fee.
- [ ] Compounding mode 2.
- [ ] 10,000 Compounding BPS.
- [ ] Dynamic fee disabled.
- [ ] Timestamp activation.
- [ ] Immediate activation.
- [ ] Alpha vault disabled.
- [ ] Full-range Compounding values.
- [ ] Exact creator.
- [ ] Full post-CPI validation.

## 33.8 Position and permanent locking — 17

- [ ] Canonical position-mint PDA.
- [ ] Position mint signs.
- [ ] Canonical position.
- [ ] Canonical NFT account.
- [ ] NFT account owned by protocol authority.
- [ ] Position belongs to pool.
- [ ] One position per base mint.
- [ ] Exact dead-liquidity handling.
- [ ] Initial lock exact.
- [ ] Later lock exact.
- [ ] Pool lock totals exact.
- [ ] Position lock totals exact.
- [ ] Zero unlocked after success.
- [ ] Zero vested after success.
- [ ] Initial flow atomic.
- [ ] Later flow atomic.
- [ ] Permanent removal rejected.

## 33.9 Debits and accounting — 17

- [ ] Initial expected base debit.
- [ ] Initial expected WSOL debit.
- [ ] Transfer-fee-inclusive base handling.
- [ ] Initial base maximum.
- [ ] Initial WSOL maximum.
- [ ] Rent maximum.
- [ ] Later native base threshold.
- [ ] Later native WSOL threshold.
- [ ] Later wrapper base maximum.
- [ ] Later wrapper WSOL maximum.
- [ ] Checked subtraction.
- [ ] Checked cumulative addition.
- [ ] Underflow rejected.
- [ ] Overflow rejected.
- [ ] Actual values stored.
- [ ] Caller maxima never stored as actuals.
- [ ] Rollback after post-CPI failure.

## 33.10 Prefunded accounts — 10

- [ ] Pool prefunding supported.
- [ ] Position prefunding supported.
- [ ] NFT-mint prefunding supported.
- [ ] NFT-account prefunding supported.
- [ ] Base-vault prefunding supported.
- [ ] WSOL-vault prefunding is supported for every `P >= 0` when the canonical future account is System-owned, zero-data, and non-executable, independently of whether `P` is below, equal to, or above `R`.
- [ ] Incorrect owner rejected.
- [ ] Populated data rejected.
- [ ] Executable account rejected.
- [ ] Reduced actual rent debit measured.

## 33.11 Vault and WSOL surplus — 11

- [ ] Tracked liabilities include protocol fees.
- [ ] Initial base-vault token surplus is zero and initial WSOL-vault token surplus equals `max(P - R, 0)` exactly.
- [ ] Positive base token surplus accepted.
- [ ] Positive prefund-derived synchronized WSOL surplus is accepted as donated canonical-vault value and excluded from protocol liquidity, protocol deposits, tracked reserves, protocol fees, source debit, Launch cumulative WSOL deposited, and permanently locked liquidity.
- [ ] Base surplus preserved.
- [ ] WSOL token surplus, including prefund-derived initial surplus, is measured before and preserved exactly after every later add-and-lock.
- [ ] Vault deficit rejected.
- [ ] WSOL unsynchronized lamport surplus accepted.
- [ ] Synchronized WSOL token surplus and unsynchronized lamport surplus are measured independently; both may be positive, neither enters the other's accounting, and neither is consumed or altered by a wrapper operation.
- [ ] Expected initial surplus and physical-versus-tracked vault accounting use checked arithmetic and cover every required `P`/`R` boundary.
- [ ] Post-swap behavior coherent.

## 33.12 Tests — 16

- [ ] Exactly seven broad tests.
- [ ] Broad Test 1 passes.
- [ ] Broad Test 2 passes.
- [ ] Broad Test 3 passes.
- [ ] Broad Test 4 passes.
- [ ] Broad Test 5 passes.
- [ ] Broad Test 6 passes.
- [ ] Broad Test 7 passes.
- [ ] Secure-bootstrap support test passes.
- [ ] Unit/support tests pass.
- [ ] Fixture integrity passes.
- [ ] Source-fixture seven-test suite passes.
- [ ] Deployed-fixture seven-test suite passes.
- [ ] Tests deterministic.
- [ ] One bounded harness.
- [ ] Fresh ledger behavior deterministic.

## 33.13 Metrics — 12

- [ ] Permissionless Token-2022 base/WSOL initialization CU recorded.
- [ ] Prefunded initialization CU recorded.
- [ ] Badge-required initialization CU recorded.
- [ ] Normal add CU recorded.
- [ ] Surplus add CU recorded.
- [ ] Post-swap add CU recorded.
- [ ] Bootstrap CU recorded.
- [ ] Every required case has at least 10% CU headroom.
- [ ] Transaction sizes recorded.
- [ ] Every required case has at least 5% size headroom.
- [ ] Account counts recorded.
- [ ] Signer and writable counts recorded.

## 33.14 Reproducibility and CI — 12

- [ ] Canonical script exists.
- [ ] Canonical script exits zero locally.
- [ ] Final clean clone exits zero.
- [ ] No untracked dependency.
- [ ] Fixture regeneration exact.
- [ ] Final ELF hash recorded.
- [ ] Final IDL hash recorded.
- [ ] Single CI workflow exists.
- [ ] CI installs exact tools.
- [ ] CI runs canonical script.
- [ ] CI green on final commit.
- [ ] Workflow run ID recorded.

## 33.15 Final review — 7

- [ ] Separate review completed.
- [ ] Critical findings resolved.
- [ ] High findings resolved.
- [ ] Medium findings resolved.
- [ ] Resolutions have regression evidence.
- [ ] Low/informational findings recorded.
- [ ] Full verification rerun after review changes.

## 33.16 Release readiness — 11

- [ ] Final commit identified.
- [ ] Final branch or tag identified.
- [ ] Source and deployed Meteora hashes recorded.
- [ ] WSOL constants recorded.
- [ ] Deployment manifest complete.
- [ ] Secure Config-bootstrap sequence complete.
- [ ] Local canary sequence complete.
- [ ] Canary passes against deployed Meteora fixture.
- [ ] STATUS.md reports zero incomplete criteria.
- [ ] Final diff contains acceptance-mapped changes only.
- [ ] Module frozen.

## Cross-cutting explicit goal requirements — 104

- [ ] The prior v2.0 branch remains preserved as historical evidence.
- [ ] Publication remains a separate explicit repository action.
- [ ] Phases 0–10 execute in order and every phase exit condition is recorded.
- [ ] Every command failure follows and records the complete section 32 procedure.
- [ ] Every final build, test, metric, and review result names the exact commit and dependency graph.
- [ ] Canonical Config PDA, version, reserve, Config bump, and protocol-authority bump are validated and stored.
- [ ] Operational authority is non-default, stored exactly, and required by every later privileged flow.
- [ ] Launch PDA derives exactly from `[b"launch", base_mint]`.
- [ ] Exactly one Launch may register per base mint and duplicate registration is rejected.
- [ ] Launch persists the complete frozen v3.0 field set.
- [ ] Launch becomes Active only after all initialization and lock postconditions and later additions require Active.
- [ ] Canonical base source ATA address, program owner, mint, authority, usable state, and raw amount are validated.
- [ ] Canonical WSOL uses its badge sentinel address without requiring initialized badge data.
- [ ] Exact Meteora program ID is validated.
- [ ] Canonical Meteora pool authority is validated.
- [ ] Canonical Meteora event authority is validated.
- [ ] Canonical base vault is validated.
- [ ] Base and WSOL badge accounts are supplied and validated in exact token-A/token-B order.
- [ ] Initial price uses bounded Q64.64 `sqrt(raw WSOL units / raw base units)` semantics.
- [ ] Initial liquidity must exceed pinned dead liquidity.
- [ ] Frozen pool identity and configuration are revalidated before every later addition while documented mutable fields remain permitted.
- [ ] Every later addition uses the same canonical position.
- [ ] Pool liquidity increases by exactly `liquidity_delta`.
- [ ] Position unlocked liquidity increases by exactly `liquidity_delta` before permanent locking.
- [ ] Initialization event contents are emitted and validated.
- [ ] Later-liquidity event contents are emitted and validated.
- [ ] Requested, actual, remaining, and percentage compute units are recorded for every required transaction.
- [ ] Effective transaction-size ceiling, remaining bytes, and percentage headroom are recorded.
- [ ] Instruction count is recorded for every required transaction.
- [ ] Canonical verification script implements all 23 mandatory section 26 gates.
- [ ] Clean-clone ELF and IDL are byte-compared with development artifacts or exact platform differences are recorded.
- [ ] CI enforces download checksums, useful failure-log retention, and cache safety.
- [ ] Final review uses a clean checkout, every required input/topic, and the required finding-record schema.
- [ ] Final completion report contains all 22 mandatory fields.
- [ ] AGENTS.md requires every agent turn to begin by reading AGENTS.md, SPEC.md, ACCEPTANCE.md, UPSTREAM.md, and STATUS.md completely in the required order before any assignment, inspection, command, or edit.
- [ ] AGENTS.md requires exact successful and failed commands, exit statuses, log paths, hashes, slots, program addresses, account addresses, and metrics to be recorded.
- [ ] STATUS.md uses exactly the mandated top-level heading sequence without additional top-level sections.
- [ ] Final local delivery has a clean v3.0 worktree and one fully verified commit or intentional small commit series, with the exact final SHA reported.
- [ ] Cargo remains the package manager, compatibility-sensitive resolved versions remain pinned, and no unrelated dependency is upgraded.
- [ ] The canonical WSOL mint account owner, initialized legacy-mint profile, and stored Launch quote profile are validated exactly.
- [ ] A required base TokenBadge validates canonical address, Meteora ownership, exact account length, discriminator, embedded mint, and required zero padding or pinned layout fields.
- [ ] Stable errors cover wrong WSOL mint, wrong WSOL token program, wrong WSOL decimals, base equal to WSOL, wrong A/B orientation, wrong WSOL ATA, wrong WSOL vault, wrong WSOL badge sentinel, and invalid WSOL native-account state.
- [ ] WSOL is not caller-selectable as a product parameter; any retained explicit quote account is validation-only.
- [ ] The initialization flow deposits actual base-token and synchronized source WSOL, permanently locks the resulting liquidity, and records only the measured source-account WSOL debit in Launch cumulative accounting.
- [ ] Later add-and-lock requires `liquidity_delta > 0`.
- [ ] The source-built Meteora fixture and matching IDL are freshly rebuilt from the exact commit, tree, command, and frozen toolchain, with sizes, SHA-256 values, and byte comparisons recorded.
- [ ] A fresh finalized deployed-Meteora program and ProgramData capture records context slot, deployment slot, ProgramData address, current upgrade authority, ELF path, size, and SHA-256.
- [ ] The source-built and deployed Meteora fixtures are separately named, compared explicitly, and their behavioral and wrapper-interface relationship is recorded.
- [ ] A committed same-context finalized WSOL mint and badge-sentinel response records complete account metadata, raw bytes and hashes, canonical derivation and lookup result, and pinned-library decode.
- [ ] Deterministic runtime WSOL proof covers canonical native-mint exposure, runtime creation of the protocol-authority WSOL ATA, lamport funding plus `sync_native`, positive unsynchronized surplus, underbacking, invalid reserve, and non-native rejection.
- [ ] The final deterministic token-fixture set contains canonical WSOL setup, legacy base, permissionless Token-2022 base, transfer-fee base, badge-required base and canonical badge, donor base, and donor WSOL accounts.
- [ ] Every committed synthetic fixture validates address, owner, raw-data length, decimals, extension list, badge derivation and layout, raw-data hash, ATA derivation, and WSOL native-account state, and regenerates byte-for-byte.
- [ ] The exact same seven broad test source functions and assertions run against both Meteora fixtures with deterministic validator-state reset between suites.
- [ ] The explicit 1,400,000-compute-unit request remains the ceiling unless the pinned runtime provides exact evidence for another effective value.
- [ ] Clean-clone evidence records the clone path, exact commit, commands, exit statuses, summarized results, and confirms every final result references that same passing commit.
- [ ] CI uses exactly one operating-system target, one frozen dependency graph, and a clean hosted runner.
- [ ] The final report states total, completed, and unchecked v3.0 criteria; broad-test count; focused unit/support-test count; and final verification commit.
- [ ] The Meteora module exposes the frozen four-flow lifecycle and semantically exact interfaces: secure Config initialization, fixed-WSOL Launch registration, `initialize_meteora_compounding_pool(init_sqrt_price: u128, initial_liquidity: u128, max_base_debit: u64, max_quote_debit: u64, max_rent_debit_lamports: u64)`, and `add_and_lock_meteora_liquidity(liquidity_delta: u128, max_base_debit: u64, max_quote_debit: u64)`, with `max_quote_debit` interpreted as synchronized raw WSOL.
- [ ] Before initialization CPIs, the wrapper snapshots protocol-authority lamports, base-source balance, WSOL-source balance, WSOL-source unsynchronized surplus, and `P` at the future canonical WSOL vault; after execution it reloads every affected account and validates the exact initial surplus result.
- [ ] Before later add-and-lock CPIs, the wrapper snapshots complete tracked, physical, token-surplus, and native-lamport-surplus values, including prefund-derived WSOL surplus, and proves exact preservation after reloading every affected account.
- [ ] Every canonical deterministic creation account accepts any zero or positive lamport balance while System-owned, zero-data, and non-executable; WSOL-vault eligibility has no limit relative to `R`, and successful initialization assigns every account its exact final owner and data.
- [ ] An already initialized canonical customizable pool returns the specific collision result, reports the conflicting pool address, leaves Launch Uninitialized, and leaves all sources and canonical accounts unchanged.
- [ ] No genuine product blocker is claimed without exact canonical WSOL state, source/account evidence, binary/IDL evidence, deterministic reproduction, and identification of the precise unsupported canonical or atomic guarantee.
- [ ] Phase 0 records branch, HEAD, clean status, tracked files, remote, and reproduces the inherited locked host checks.
- [ ] Every former-quote-only active file, fixture, script, environment flag, acceptance item, and status entry is removed or replaced.
- [ ] Reusable Meteora, Token-2022, badge-required-base, source-ATA, PDA, and generic integration evidence is retained.
- [ ] The v3.0 checklist is reset and no historical v2.0 result receives v3.0 completion credit.
- [ ] AGENTS.md encodes every section 5.1 operating rule, including baseline preservation, acceptance mapping, status updates, compact subcases, evidence reuse, and immediate freeze.
- [ ] UPSTREAM.md contains every enumerated Meteora and WSOL fact, each tied to exact source, account, deterministic command, or hash evidence.
- [ ] STATUS.md remains concise, current, and factual and is updated after every required discovery, failure, milestone, fixture change, test, metric, or review finding.
- [ ] Acceptance completion itself enforces implemented behavior, a passing deterministic proof, and matching exact STATUS.md evidence.
- [ ] The exact Meteora CPI repository, commit, release, program ID, matching IDL artifact commit, and IDL/lockfile relationship remain pinned together.
- [ ] One-global-Config, one-global-protocol-authority, and one shared canonical protocol-authority WSOL ATA are enforced alongside one Launch, pool, position, and canonical base-source ATA per base mint.
- [ ] Protocol authority is SOL-funded and its address, bump, owner, data length, and executable state are revalidated before every relevant CPI.
- [ ] The wrapper executable account is canonically linked to the supplied ProgramData account.
- [ ] ProgramData deserializes as the correct upgradeable-loader state.
- [ ] ProgramData belonging to another program is independently rejected.
- [ ] `initialize_config` requires the exact canonical Config, protocol authority, bootstrap signer, wrapper executable, ProgramData, and System Program account set.
- [ ] Launch stores the legacy quote token program and quote decimals `9` exactly in addition to the canonical Legacy WSOL quote profile.
- [ ] The WSOL source owner program, mint, token authority, initialized usable state, and synchronized raw amount are explicitly validated.
- [ ] WSOL source and vault accounts require a valid native reserve and `lamports >= reserve + synchronized_amount` in production validation.
- [ ] WSOL mint, program, decimals, profile, orientation, source, vault, and sentinel are independently reasserted at every boundary where each field or account is supplied, stored, or relevant.
- [ ] Every Token-2022 extension on a base mint is decoded before the pinned Meteora rules are applied.
- [ ] The accepted base profile is revalidated before every later addition and immediately before each sensitive lock CPI.
- [ ] Sensitive identities and mint profiles are revalidated immediately before the initial permanent lock.
- [ ] The initialized WSOL vault is independently proven native and correctly backed, its exact runtime reserve `R` is validated, and its observed initial synchronized surplus equals `max(P - R, 0)`.
- [ ] Later add-and-lock starts only when position unlocked liquidity and vested liquidity are both zero.
- [ ] Later-flow sensitive identities are revalidated after add and before lock, and every affected account is reloaded before measurements and postconditions.
- [ ] Broad Test 1 table-drives `P = 0`, `0 < P < R`, `P = R`, `P = R + 1`, and a larger deterministic above-`R` value; every initialization succeeds with exact `max(P - R, 0)` surplus, exact final account shape, reduced rent debit, full lock, Active Launch, retained authority reserve, zero initial base surplus, and source-debit-only cumulative accounting.
- [ ] Broad Test 3 performs deterministic base and WSOL vault transfers from unrelated donors and records both pre-operation surpluses.
- [ ] Focused native-account tests separately prove exact backing and that native-token transfer preserves pre-existing extra lamports.
- [ ] The pure unordered customizable-pool PDA unit proof is retained.
- [ ] Broad Test 4 executes every specified substitution, requires meaningful logs and no mutation, then proves valid badge-required-base/WSOL success.
- [ ] Broad Test 5 proves exact rollback snapshots for every specified account in both initialization and later-add post-CPI failure paths.
- [ ] Broad Test 6 executes a real swap, derives expected output and fees, separates LP reserve, protocol, and pending fees, validates native WSOL, then performs post-swap add-and-lock.
- [ ] Broad Test 7 reaches the downstream authorized-liquidity check and documents its permanent-lock state-proof boundary.
- [ ] Every section 24 focused invariant, including table-driven `P`/`R` boundary calculation and checked physical/tracked/surplus accounting, and every inherited PDA, layout, fee, arithmetic, authority, and state-transition test remains present and passes.
- [ ] Every intended source, test, fixture, IDL, script, workflow, lockfile, and canonical document is committed before clean-clone verification.
- [ ] Final review begins only after deterministic tests pass and uses a clean checkout of the exact final commit.
- [ ] Every review-driven change reruns both the complete canonical verifier and CI.
- [ ] The release package records the final wrapper ID, Config and protocol-authority PDAs, bootstrap accounts and arguments, intended authority, reserve, and required SOL funding.
- [ ] The release package records Launch, position, Meteora, and source-ATA derivations; instruction arguments; events; postconditions; diagnostics; compute recommendation; size result; and deployed snapshot slot and hash.
- [ ] The canary uses the final ELF, a disposable base, canonical WSOL, trivial bounded amounts, final authority, and canonical source ATAs.
- [ ] The canary performs initialization and one later add-and-lock, verifying state after each on local Agave with the deployed Meteora fixture, canonical WSOL, and final wrapper ELF.
