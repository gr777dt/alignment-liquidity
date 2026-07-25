# Meteora Production Closure v2.0 Acceptance Checklist

A box may be checked only when all three forms of evidence exist:

1. Production implementation.
2. A passing automated test or deterministic validation command.
3. The exact command and result recorded in `STATUS.md`.

**Frozen total: 192 criteria.**
**Completed: 30.**
**Unchecked: 162.**
**Required broad behavioral test functions: exactly 7.**


ACCEPTANCE.md must contain explicit checkboxes for every item below.

## 27.1 Repository and durable memory

- [x] Fresh clone uses public starting commit.
- [x] Git history is based on the public root.
- [x] AGENTS.md is v2.0 and current.
- [x] SPEC.md is v2.0 and current.
- [x] UPSTREAM.md is current.
- [x] ACCEPTANCE.md is complete and counted.
- [x] STATUS.md is current.
- [x] Source hierarchy is recorded.
- [ ] Every final claim has evidence.

## 27.2 Toolchain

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

## 27.3 Official PUMP

- [ ] PUMP_MINT constant exact.
- [x] Finalized mint capture recorded.
- [x] Context slot recorded.
- [x] Token program recorded.
- [x] Raw data hash recorded.
- [x] Decimals recorded.
- [x] Authorities recorded.
- [x] Extensions recorded.
- [x] TransferHook state recorded where present.
- [x] Canonical badge PDA recorded.
- [x] Badge existence and contents recorded.
- [x] Deterministic mint fixture passes integrity checks.
- [ ] Canonical PUMP source ATA fixture passes integrity checks.

## 27.4 Secure Config bootstrap

- [ ] Canonical executable program account validated.
- [ ] Canonical ProgramData validated.
- [ ] Loader ownership validated.
- [ ] Upgrade authority parsed.
- [ ] Bootstrap signer matched.
- [ ] Explicit operational authority stored.
- [ ] Unauthorized signer rejected.
- [ ] Wrong ProgramData rejected.
- [ ] Immutable-before-init state rejected.
- [ ] Duplicate Config initialization rejected.
- [ ] Successful bootstrap validator proof passes.

## 27.5 PUMP specialization

- [ ] Launch quote is fixed to PUMP.
- [ ] Base differs from PUMP.
- [ ] Pool token A is launched token.
- [ ] Pool token B is PUMP.
- [ ] PUMP token program validated.
- [ ] PUMP profile stored.
- [ ] PUMP profile revalidated.
- [ ] PUMP badge address validated.
- [ ] PUMP source ATA canonical.
- [ ] PUMP vault canonical.
- [ ] Wrong quote rejected.
- [ ] Wrong orientation rejected.
- [ ] IDL updated.

## 27.6 Protocol authority

- [ ] Canonical seeds.
- [ ] System-owned.
- [ ] Zero-data.
- [ ] Non-executable.
- [ ] Correct bump.
- [ ] Correct source-ATA authority.
- [ ] Correct pool creator.
- [ ] Correct NFT owner.
- [ ] Correct rent payer.
- [ ] Correct invoke_signed path.
- [ ] Rent maximum enforced.
- [ ] Reserve enforced.

## 27.7 Pool

- [ ] Canonical customizable PDA.
- [ ] Pre-existing pool collision detected.
- [ ] Correct mints.
- [ ] Correct A/B orientation.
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

## 27.8 Position and locking

- [ ] Canonical position-mint PDA.
- [ ] Position mint signs.
- [ ] Canonical position.
- [ ] Canonical NFT account.
- [ ] NFT account owned by protocol authority.
- [ ] Position belongs to pool.
- [ ] One position only.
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

## 27.9 Debits and accounting

- [ ] Initial expected base debit.
- [ ] Initial expected PUMP debit.
- [ ] Transfer-fee-inclusive handling.
- [ ] Initial base maximum.
- [ ] Initial PUMP maximum.
- [ ] Rent maximum.
- [ ] Later native base threshold.
- [ ] Later native PUMP threshold.
- [ ] Later wrapper base maximum.
- [ ] Later wrapper PUMP maximum.
- [ ] Checked subtraction.
- [ ] Checked cumulative addition.
- [ ] Underflow rejected.
- [ ] Overflow rejected.
- [ ] Actual values stored.
- [ ] Caller maxima never stored as actual values.
- [ ] Rollback after post-CPI failure.

## 27.10 Prefunded accounts

- [ ] Pool prefunding supported.
- [ ] Position prefunding supported.
- [ ] NFT-mint prefunding supported.
- [ ] NFT-account prefunding supported.
- [ ] Base-vault prefunding supported.
- [ ] PUMP-vault prefunding supported.
- [ ] Incorrect owner rejected.
- [ ] Populated data rejected.
- [ ] Executable account rejected.
- [ ] Actual reduced rent debit measured.

## 27.11 Vault surplus

- [ ] Tracked liabilities include protocol fees.
- [ ] Exact zero-surplus initialization.
- [ ] Positive base surplus accepted.
- [ ] Positive PUMP surplus accepted.
- [ ] Base surplus preserved.
- [ ] PUMP surplus preserved.
- [ ] Deficit rejected.
- [ ] Overflow/underflow rejected.
- [ ] Post-swap behavior remains coherent.

## 27.12 Tests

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
- [x] PUMP fixture integrity passes.
- [ ] Source-fixture seven-test suite passes.
- [ ] Live-fixture seven-test suite passes.
- [ ] Tests are deterministic.
- [ ] One bounded harness.
- [ ] Fresh ledger handling is deterministic.

## 27.13 Metrics

- [ ] PUMP initialization CU recorded.
- [ ] Prefunded initialization CU recorded.
- [ ] Badge initialization CU recorded.
- [ ] Normal add CU recorded.
- [ ] Surplus add CU recorded.
- [ ] Post-swap add CU recorded.
- [ ] Every case has at least 10% CU headroom.
- [ ] Transaction sizes recorded.
- [ ] Every case has at least 5% size headroom.
- [ ] Account counts recorded.
- [ ] Signer/writable counts recorded.

## 27.14 Reproducibility and CI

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

## 27.15 Final review

- [ ] Separate review completed.
- [ ] Critical findings resolved.
- [ ] High findings resolved.
- [ ] Medium findings resolved.
- [ ] Resolutions have regression evidence.
- [ ] Low/informational findings recorded.
- [ ] Full verification rerun after review changes.

## 27.16 Release readiness

- [ ] Final commit identified.
- [ ] Final branch/tag identified.
- [ ] Final source/live Meteora hashes recorded.
- [ ] Final PUMP snapshot recorded.
- [ ] Deployment manifest complete.
- [ ] Secure Config bootstrap sequence complete.
- [ ] Canary sequence complete.
- [ ] Canary sequence passes locally against live Meteora fixture.
- [ ] STATUS.md reports zero incomplete criteria.
- [ ] Final diff contains only acceptance-mapped changes.
- [ ] Module is frozen.
