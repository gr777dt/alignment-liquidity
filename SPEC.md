# Meteora Production Closure v3.0 Specification

Complete and freeze the Meteora DAMM v2 base-token / WSOL module.

TARGET VERSION:
Meteora Production Closure v3.0 — Base Token / WSOL

1. MISSION

Take the existing Alignment Liquidity repository and complete one bounded
production-closure pass for its Meteora DAMM v2 integration.

For every registered base mint, the completed module must:

1. Register exactly one base-token/WSOL market state.
2. Fix the quote asset permanently to canonical WSOL.
3. Create exactly one canonical Meteora DAMM v2 customizable Compounding pool
   for that base mint and WSOL.
4. Store the pool with the exact orientation:
   - token A = the registered base mint;
   - token B = canonical WSOL.
5. Create exactly one canonical protocol-owned Meteora position for that base
   mint.
6. Deposit the initial base-token and WSOL liquidity.
7. Permanently lock every lockable unit of initial position liquidity in the
   same atomic wrapper instruction.
8. Accept later base-token and WSOL liquidity additions into the same canonical
   position.
9. Permanently lock exactly each later liquidity delta in the same atomic
   wrapper instruction.
10. Preserve zero unlocked and zero vested liquidity after every successful
    protocol operation.
11. Compound 100% of Meteora’s LP-owned trading-fee portion into pool reserves.
12. Enforce canonical mints, token programs, source accounts, Meteora accounts,
    PDAs, ownership relations, frozen pool settings, debit ceilings, rent
    limits, mint profiles, badge requirements and permanent-lock
    postconditions.
13. Remain operational when deterministic downstream creation accounts have
    been harmlessly prefunded with lamports.
14. Remain operational when unsolicited token transfers create a surplus in
    either Meteora vault.
15. Use a securely bootstrapped Config authority.
16. Build and pass from a fresh clone of the final commit.
17. Pass the same bounded behavioral suite against:
    - the reproducible source-built Meteora fixture;
    - a fresh pinned snapshot of the deployed Meteora program.
18. Record actual compute consumption, transaction size, account counts,
    fixture provenance, hashes and remaining transaction headroom.
19. Be reproduced by one minimal CI workflow.
20. Complete one separate final adversarial review of the frozen implementation.
21. End as a release candidate requiring no further Meteora-contract changes
    before a controlled deployment canary.

The Meteora module begins with both required assets already present as raw token
balances in canonical token accounts controlled by the protocol-authority PDA:

- the registered base token;
- synchronized canonical WSOL.

The module’s successful endpoint is a canonical DAMM v2 position whose initial
and later liquidity are permanently locked, whose LP-owned trading fees
compound in the pool, and whose verified accounting is stored in the
per-base-mint state account.

Every implementation activity must map directly to an acceptance criterion in
this goal. Once all criteria have implementation, deterministic evidence and a
recorded result, freeze the module and stop.

2. AUTHORITATIVE STARTING STATE

Repository:

https://github.com/gr777dt/alignment-liquidity

Local workspace:

/Users/statius/Desktop/meteora_init_contract

Current branch:

agent/meteora-production-closure-v2

Current local HEAD:

acded222a99776ad2d725c66f1f6c7e877330a3a

Current public main:

4121271b4ba86f4e915a90da885f06494288a905

Starting conditions:

- Working tree is clean.
- No v2.0 commits have been pushed.
- Production source still matches the public baseline.
- Existing post-baseline commits contain canonical-document work, upstream
  evidence, quote-specific fixture work and focused compatibility checks.
- The current v2.0 checklist reports 31/192 complete.
- The integration harness contains exactly seven broad behavioral tests.
- The generic core already passed 17/17 native unit tests and 9/9
  local-validator tests.

Create a new branch from the exact clean local HEAD:

agent/meteora-wsol-production-closure-v3

Preserve the previous branch as historical evidence of the earlier target.

Base all v3.0 work on the new branch.

The final local delivery is one clean, fully verified commit or intentional
small commit series on the v3.0 branch, with the exact final commit SHA
reported. Publication is a separate explicit repository action.

3. FROZEN PRODUCT DEFINITION

The variable asset is:

base_mint = the registered project token

The fixed quote asset is:

WSOL_MINT =
So11111111111111111111111111111111111111112

The fixed WSOL token program is:

TOKEN_PROGRAM_ID =
TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA

The fixed WSOL decimals are:

WSOL_DECIMALS = 9

For every market:

token A = base_mint
token B = WSOL_MINT

The existing repository name `Launch` may remain as the state type to minimize
the implementation diff. Its frozen v3.0 meaning is one registered
base-token/WSOL Meteora market.

There is:

- one global Config;
- one global protocol-authority PDA derived from Config;
- one Launch PDA per base mint;
- one canonical DAMM v2 pool per base mint/WSOL pair;
- one canonical protocol-owned position per Launch;
- one canonical base source ATA per base mint;
- one canonical WSOL source ATA for the protocol authority;
- repeated later additions to the same canonical position.

The active production dependency set for token B is exactly:

- canonical WSOL mint;
- legacy SPL Token Program;
- nine raw decimals;
- canonical WSOL token-account semantics.

The final v3.0 source of truth, tests, fixtures and verification path must encode
this definition.

4. V3.0 DOCUMENT AND EVIDENCE MIGRATION

Before changing production code, revise the canonical project documents to
Meteora Production Closure v3.0:

AGENTS.md
SPEC.md
UPSTREAM.md
ACCEPTANCE.md
STATUS.md

The former quote-specific v2.0 target is superseded by v3.0.

The active final artifact set must contain the evidence, fixtures and scripts
used by the base-token/WSOL target. Historical investigation may remain in Git
history, but the final working tree, canonical documents, acceptance checklist,
fixture verifier and CI path must describe only the active v3.0 target.

Identify every currently active file, fixture, script, environment flag,
acceptance item and status entry whose sole purpose is the former fixed quote
mint.

Replace those active dependencies with the canonical WSOL model.

Retain generic evidence that remains valid, including:

- the pinned Meteora source and IDL;
- the source-built Meteora fixture;
- the captured deployed Meteora fixture;
- generic Token-2022 mint validation;
- the badge-required base-mint fixture;
- generic source-ATA validation;
- canonical PDA derivations;
- existing successful generic integration behavior.

At the start of v3.0, reset the active acceptance checklist to the v3.0
criteria. Historical passing results may be recorded as baseline evidence, but
a v3.0 acceptance box becomes complete only after the final v3.0 commit passes
the corresponding deterministic proof.

5. SOURCE-OF-TRUTH HIERARCHY

Use this exact priority order:

1. This /goal
2. SPEC.md
3. ACCEPTANCE.md
4. UPSTREAM.md
5. AGENTS.md
6. STATUS.md
7. Current implementation
8. Comments, temporary notes and assumptions

Every future agent turn must begin by reading:

SPEC.md
ACCEPTANCE.md
UPSTREAM.md
STATUS.md

AGENTS.md must encode that requirement.

5.1 AGENTS.md

AGENTS.md must require every agent to:

- Work against Production Closure v3.0.
- Read all canonical documents before editing.
- Treat the canonical documents as durable memory.
- Preserve the existing verified generic implementation as the baseline.
- Map each code, test, fixture and document change to an acceptance criterion.
- Update STATUS.md after every meaningful discovery, failure, implementation
  milestone, fixture change, test result, metric result or review finding.
- Reuse recorded upstream evidence.
- Keep shared helpers small, local and directly tied to a frozen invariant.
- Use exactly one broad integration harness.
- Preserve exactly seven broad behavioral test functions.
- Use compact subcases within those seven tests.
- Record exact commands, exit statuses, hashes, slots, program addresses,
  account addresses and metrics.
- Check an acceptance box only when production implementation, passing
  deterministic evidence and a matching STATUS.md record all exist.
- Continue until every acceptance item is simultaneously complete.
- Freeze the module immediately after completion.

5.2 SPEC.md

SPEC.md must contain the complete v3.0 technical specification, including:

- fixed WSOL mint, token program and decimals;
- base-mint registration rules;
- exact token orientation;
- Config bootstrap model;
- protocol-authority model;
- per-base-mint Launch model;
- canonical source ATA model;
- WSOL-native-account validation;
- pool configuration;
- one-position model;
- base-mint program and extension handling;
- WSOL handling;
- canonical Meteora derivations;
- initialization interface;
- later add-and-lock interface;
- prefunded-account behavior;
- unsolicited vault-surplus behavior;
- WSOL lamport-surplus behavior;
- debit and rent accounting;
- state transitions;
- atomicity;
- tests;
- metrics;
- fixture provenance;
- live-program compatibility;
- final review;
- definition of done.

5.3 UPSTREAM.md

UPSTREAM.md must preserve or update exact facts for:

Meteora:

- repository;
- source commit;
- source tree;
- release;
- CPI crate source;
- matching IDL source;
- program ID;
- ProgramData address;
- finalized deployment capture slot;
- deployment slot;
- observed upgrade authority;
- source-built binary path, size and SHA-256;
- live-deployed binary path, size and SHA-256;
- IDL path, size and SHA-256;
- instructions and discriminators;
- account layouts;
- PDA seeds;
- dead-liquidity behavior;
- compounding behavior;
- mint and badge validation;
- add-liquidity thresholds;
- permanent-lock behavior;
- removal behavior;
- upgradeability trust boundary.

WSOL:

- exact canonical mint;
- owner program;
- decimals;
- canonical legacy-mint profile;
- canonical associated-token derivation;
- native token-account `is_native` semantics;
- native rent-reserve semantics;
- raw amount semantics;
- `sync_native` prerequisite;
- canonical Meteora badge PDA address used as the supported-mint sentinel;
- conclusion that no initialized Meteora badge data is required for canonical
  WSOL under the pinned mint-validation path.

Every fact must be tied to exact source, account data, a deterministic command
or a recorded hash.

5.4 ACCEPTANCE.md

Create the complete v3.0 checklist before production-code changes.

Transcribe every acceptance requirement from this goal.

Count and freeze the checklist total.

Every checkbox requires:

1. implemented production behavior;
2. a passing automated test or deterministic validation;
3. the exact command and result recorded in STATUS.md.

The final report must state:

- total v3.0 criteria;
- completed criteria;
- unchecked criteria;
- broad integration-test count;
- focused unit/support-test count;
- final verification commit.

5.5 STATUS.md

Use this exact structure:

# Current Status

## Target version

## Starting branch

## Starting commit

## Current branch

## Current working commit

## Phase

## Frozen product definition

## Completed

## In progress

## Remaining

## Current blocker

## Last verified command

## Last verified result

## Current repository state

## Files changed

## WSOL evidence

## Base-mint fixture profiles

## Meteora source fixture

## Meteora deployed fixture

## Compute and transaction metrics

## Review findings

## Open implementation risks

## Exact next action

The first v3.0 update must state that the active target is now one
base-token/WSOL DAMM v2 pool and one position per base mint.

STATUS.md must remain concise, current and factual.

6. FROZEN TOOLCHAIN AND DIRECT DEPENDENCIES

Keep exact:

Rust:             1.93.0
Rust edition:     2021
Anchor CLI:       1.0.2
anchor-lang:      =1.0.2
anchor-spl:       =1.0.2
Agave/Solana:     3.1.10
Package manager:  Cargo

Retain committed Cargo.lock.

Retain the compatibility-sensitive versions already resolved by the project.

Retain the exact direct Meteora CPI dependency:

Repository:
https://github.com/MeteoraAg/damm-v2.git

Commit:
bdd8a1e355f484b3cff131578a662c560b97b72f

Release:
0.2.2

Meteora program ID:
cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG

Matching IDL artifact commit:
85b0e88dca74b5b8ee4d078624baaa29418253ed

Retain the exact matching IDL and lockfile relationship.

Every final build, test, metric and review result must identify the exact commit
and dependency graph it covers.

7. CANONICAL ACCOUNT MODEL

7.1 Config PDA

Seeds:

[b"config"]

Config stores at least:

- version;
- operational authority;
- minimum protocol-authority reserve;
- Config bump;
- protocol-authority bump.

Config initialization must use the secure bootstrap model in section 8.

7.2 Protocol-authority PDA

Seeds:

[
    b"protocol_authority",
    config.key().as_ref(),
]

The protocol authority is:

- System Program-owned;
- zero-data;
- non-executable;
- funded with SOL;
- the authority of canonical base-token ATAs;
- the authority of the canonical WSOL ATA;
- the Meteora pool creator;
- the Meteora position owner;
- the owner of the position-NFT token account;
- the payer for recoverable Meteora rent;
- an invoke_signed signer.

Before each relevant CPI, validate:

- exact PDA address;
- canonical bump;
- System Program ownership;
- zero data length;
- non-executable flag.

7.3 Per-base-mint Launch PDA

Seeds:

[
    b"launch",
    base_mint.key().as_ref(),
]

Each Launch represents exactly one base-token/WSOL market.

Launch stores:

- version;
- Uninitialized or Active status;
- Config;
- base mint;
- quote mint, fixed to WSOL_MINT;
- base token program;
- quote token program, fixed to the legacy Token Program;
- base decimals;
- quote decimals, fixed to 9;
- base mint profile;
- quote mint profile, fixed to the canonical legacy WSOL profile;
- Meteora pool;
- Meteora position;
- position-NFT mint;
- position-NFT token account;
- cumulative actual base deposited;
- cumulative actual WSOL deposited, defined only as the checked measured debit
  from the canonical protocol-authority WSOL source account and excluding all
  prefund-derived vault surplus;
- cumulative permanently locked liquidity;
- canonical bumps.

Launch becomes Active only after the complete initialization, permanent lock,
reload, debit verification and final postconditions succeed.

7.4 Canonical position mint

Position-NFT mint seeds:

[
    b"meteora_position_nft",
    launch.key().as_ref(),
]

The wrapper supplies this PDA as the required position-mint signer through
invoke_signed.

Use the pinned Meteora source to derive and validate:

- customizable pool;
- position;
- position-NFT token account;
- base vault;
- WSOL vault;
- base badge;
- WSOL badge sentinel address;
- pool authority;
- event authority.

There is exactly one canonical position for each Launch.

Every later addition uses that same position.

8. SECURE CONFIG BOOTSTRAP

The final program must bind one-time Config initialization to the wrapper
program’s current deployment authority.

Use an interface semantically equivalent to:

initialize_config(
    min_authority_reserve_lamports: u64,
    operational_authority: Pubkey,
)

Required accounts include:

- canonical Config PDA;
- canonical protocol-authority PDA;
- bootstrap-authority signer;
- wrapper executable program account;
- wrapper ProgramData account;
- System Program.

Validate:

1. The executable program account equals the wrapper program ID.
2. The executable account is owned by the expected upgradeable loader.
3. The ProgramData account is canonically linked to the wrapper program.
4. ProgramData is owned by the expected loader.
5. ProgramData deserializes as the correct loader state.
6. ProgramData’s current upgrade authority equals bootstrap_authority.
7. bootstrap_authority signed.
8. operational_authority is non-default.
9. Config is uninitialized.
10. The protocol-authority PDA has the frozen address and account shape.

On success, store operational_authority in Config.

All later privileged registration and Meteora operations use that stored
operational authority.

Required focused tests:

- correct upgrade authority initializes Config;
- unrelated signer is rejected;
- wrong ProgramData is rejected;
- ProgramData for another program is rejected;
- immutable ProgramData without an upgrade authority is rejected before Config
  initialization;
- Config cannot be initialized twice;
- the explicit operational authority is stored exactly.

This is a focused support proof and does not increase the seven broad Meteora
test count.

9. BASE-MINT REGISTRATION

The existing Launch-registration operation must create one Launch per base mint.

It must require:

- base mint differs from WSOL_MINT;
- quote mint equals WSOL_MINT;
- quote token program equals the legacy Token Program;
- quote decimals equal 9;
- quote mint profile equals canonical legacy WSOL;
- base mint account is valid under its actual token program;
- base mint profile is captured;
- Launch PDA is canonical for the base mint;
- Launch is not already registered.

The quote mint may remain an explicit account if that is the smallest
repository-compatible interface, but it is never caller-selectable as a product
parameter.

The stored quote fields must always be:

quote_mint = WSOL_MINT
quote_token_program = TOKEN_PROGRAM_ID
quote_decimals = 9
quote_profile = Legacy

10. CANONICAL SOURCE TOKEN ACCOUNTS

Before initialization or later addition, the assets are held in canonical ATAs
for:

owner = protocol_authority

Base source:

- mint = Launch base mint;
- token program = actual validated base token program.

WSOL source:

- mint = WSOL_MINT;
- token program = legacy Token Program.

For each source, validate:

- canonical ATA address using the correct token program;
- account owner program;
- mint;
- token authority;
- initialized usable state;
- raw amount.

For the WSOL source additionally validate:

- native-token-account state is present;
- the account’s native rent reserve is valid;
- account lamports are at least native reserve plus the synchronized raw token
  amount;
- any extra unsynchronized lamports are treated as harmless lamport surplus;
- raw WSOL accounting uses only the token account’s synchronized amount.

The module consumes only synchronized WSOL.

The existing surrounding system prepares the canonical WSOL ATA before calling
the Meteora module.

11. BASE-MINT PROGRAM, EXTENSION AND BADGE VALIDATION

Base-mint properties are evaluated independently for each Launch.

For the base mint:

1. Inspect the mint account.
2. Validate its owner.
3. Determine its actual token program.
4. Decode decimals.
5. Decode every Token-2022 extension when applicable.
6. Apply the exact pinned Meteora validation semantics.
7. Derive the canonical base TokenBadge PDA.
8. Validate badge data when the profile requires it.
9. Store the accepted profile in Launch.
10. Revalidate the profile before every later addition and immediately before
    sensitive lock CPIs.

Legacy SPL Token mints are supported directly.

Permissionless Token-2022 acceptance remains exactly:

- TransferFeeConfig;
- MetadataPointer;
- TokenMetadata;
- TransferHook only when both its program ID and authority are None.

Every other Token-2022 profile requires the canonical Meteora badge.

Badge validation must include:

- canonical address;
- Meteora program owner;
- exact account length;
- exact TokenBadge discriminator;
- embedded base mint;
- required zero padding or pinned layout fields.

The production-profile test set must cover:

- legacy base mint;
- permissionless Token-2022 base mint;
- transfer-fee-inclusive base debit behavior;
- badge-required Token-2022 base mint.

12. FIXED WSOL VALIDATION

At every relevant boundary, independently require:

- supplied quote mint equals WSOL_MINT;
- stored Launch quote mint equals WSOL_MINT;
- supplied quote token program equals the legacy Token Program;
- WSOL mint owner equals the legacy Token Program;
- WSOL decimals equal 9;
- WSOL occupies token B in the initialized pool;
- base mint occupies token A;
- canonical protocol-authority WSOL ATA is supplied;
- canonical Meteora WSOL vault is supplied;
- canonical Meteora WSOL TokenBadge PDA address is supplied in the expected
  A/B badge-account ordering;
- initialized badge data is not required for WSOL because the pinned mint
  validation accepts legacy SPL Token directly.

Add stable errors for:

- wrong WSOL mint;
- wrong WSOL token program;
- wrong WSOL decimals;
- base mint equal to WSOL;
- wrong token A/B orientation;
- wrong canonical WSOL ATA;
- wrong WSOL vault;
- wrong WSOL badge sentinel address;
- invalid WSOL native-account state.

13. FROZEN METEORA POOL CONFIGURATION

Create the canonical pool with exactly:

Meteora product:       DAMM v2 customizable pool
Liquidity mode:        full-range Compounding
Token A:               registered base token
Token B:               canonical WSOL
Base trading fee:      fixed 25 BPS
CollectFeeMode:        Compounding
CollectFeeMode value:  2
Compounding BPS:       10,000
Dynamic fee:           disabled
Activation type:       timestamp
Activation point:      None/current transaction timestamp
Alpha vault:           disabled
Stored min range:      canonical Compounding value
Stored max range:      canonical Compounding value
Pool creator:          protocol-authority PDA
Position owner:        protocol-authority PDA

Reload and revalidate the pool after initialization and before every later
addition.

Verify frozen identity and configuration fields while permitting legitimate
changes to:

- current price;
- token reserves;
- protocol fees;
- pool liquidity;
- permanent-lock totals;
- swap-dependent mutable state.

14. PUBLIC PROGRAM FLOWS

The final program lifecycle contains:

1. Secure Config initialization.
2. Per-base-mint Launch registration with fixed WSOL quote.
3. Meteora pool initialization and initial permanent lock.
4. Later liquidity addition and permanent lock.

The two Meteora execution interfaces remain semantically:

initialize_meteora_compounding_pool(
    init_sqrt_price: u128,
    initial_liquidity: u128,
    max_base_debit: u64,
    max_quote_debit: u64,
    max_rent_debit_lamports: u64,
)

add_and_lock_meteora_liquidity(
    liquidity_delta: u128,
    max_base_debit: u64,
    max_quote_debit: u64,
)

Within these interfaces:

max_quote_debit = maximum raw WSOL debit

`init_sqrt_price` represents the pinned Meteora Q64.64 square-root price for
raw token-B units per raw token-A unit:

sqrt(raw WSOL units / raw base-token units)

The off-chain client/helper may prepare the proposed price and liquidity
parameters. The wrapper validates the complete safety boundary and Meteora
performs the authoritative execution.

15. INITIALIZATION FLOW

Before CPI, validate:

- canonical Config;
- operational authority;
- canonical Launch;
- Uninitialized status;
- canonical base mint;
- canonical WSOL quote;
- exact token A/base and token B/WSOL orientation;
- canonical protocol authority;
- protocol-authority account shape;
- sufficient rent allowance plus reserve;
- actual base token program;
- fixed legacy WSOL token program;
- current base decimals and profile;
- fixed WSOL decimals and profile;
- canonical badge addresses;
- valid base badge data when required;
- canonical base source ATA;
- canonical WSOL source ATA;
- valid synchronized WSOL amount;
- exact Meteora program ID;
- canonical pool authority;
- canonical event authority;
- canonical customizable pool;
- canonical position-NFT mint;
- canonical position;
- canonical NFT token account;
- canonical base vault;
- canonical WSOL vault;
- frozen fee configuration;
- initial sqrt-price bounds;
- initial liquidity above dead liquidity;
- transfer-fee-inclusive base source requirement;
- raw WSOL source requirement;
- caller base and WSOL maxima;
- caller rent maximum.

Take snapshots of:

- protocol-authority lamports;
- base source raw token balance;
- WSOL source raw token balance;
- WSOL source native lamport surplus.
- `P`, the lamports present at the future canonical WSOL vault immediately
  before the initialization CPI.

Let `R` be the runtime-validated rent reserve for the initialized 165-byte
native SPL Token account. Derive:

```text
expected_initial_wsol_surplus = max(P - R, 0)
```

After Meteora initialization, calculate the initialization-specific WSOL
values with checked arithmetic:

```text
tracked_wsol =
    pool token-B reserve
    - token-B protocol fee

physical_wsol =
    initialized WSOL vault synchronized token amount

observed_initial_wsol_surplus =
    physical_wsol
        .checked_sub(tracked_wsol)?
```

Require the observed and expected initial WSOL surplus values to be equal.
This initialization-specific calculation does not change the later-operation
tracked-liability rule in section 18. The pinned initialization path has zero
token-B protocol fee.

Within one wrapper instruction:

1. Initialize the canonical customizable Compounding pool.
2. Create the initial position and position NFT.
3. Deposit initial base and WSOL liquidity.
4. Reload the position.
5. Read the actual initial unlocked liquidity.
6. Verify the exact pinned dead-liquidity behavior.
7. Revalidate sensitive identities and mint profiles.
8. Permanently lock all actual initial unlocked liquidity.
9. Reload pool, position, NFT, sources, vaults and authority.
10. Measure actual base, WSOL and rent debits.
11. Enforce maxima and reserve.
12. Verify exact frozen pool configuration.
13. Verify zero initial base-vault token surplus and exact prefund-derived
    initial WSOL token surplus.
14. Verify WSOL vault native-account validity.
15. Verify position and pool permanent-lock totals.
16. Store profiles, addresses, actual source-account debits and actual locked
    liquidity. Launch cumulative WSOL deposited records only the measured
    protocol-authority WSOL source debit.
17. Mark Launch Active.
18. Emit the initialization event.

Every failure must revert the complete transaction.

16. LATER ADD-AND-LOCK FLOW

Before CPI, validate:

- canonical Config and operational authority;
- canonical Active Launch;
- canonical base mint;
- canonical WSOL quote;
- exact token orientation;
- canonical protocol authority;
- stored/current base profile;
- fixed WSOL profile;
- canonical badges;
- canonical base source ATA;
- canonical WSOL source ATA;
- synchronized WSOL raw amount;
- exact stored pool;
- exact stored position;
- exact position-NFT mint and account;
- NFT ownership;
- exact base vault;
- exact WSOL vault;
- frozen pool identity and configuration;
- zero unlocked position liquidity;
- zero vested position liquidity;
- positive liquidity delta;
- raw base and WSOL maxima;
- tracked vault liabilities;
- existing token-vault surplus;
- valid WSOL native-account state.

Snapshot:

- base and WSOL source raw balances;
- pool liquidity;
- pool permanent-lock liquidity;
- position unlocked liquidity;
- position vested liquidity;
- position permanent-lock liquidity;
- tracked vault values;
- token-vault surplus values;
- WSOL source and vault native lamport surplus values.

Within one wrapper instruction:

1. CPI into Meteora add_liquidity.
2. Use native maximum base and WSOL thresholds.
3. Reload position and pool.
4. Prove pool liquidity increased by exactly liquidity_delta.
5. Prove the position received exactly liquidity_delta as unlocked liquidity.
6. Revalidate sensitive identities.
7. CPI into permanent_lock_position for exactly liquidity_delta.
8. Reload every affected account.
9. Measure actual base and WSOL source debits.
10. Enforce wrapper maxima.
11. Prove position permanent lock increased by exactly liquidity_delta.
12. Prove pool permanent lock increased by exactly liquidity_delta.
13. Prove unlocked and vested position liquidity are zero.
14. Prove pre-existing token-vault surplus is unchanged.
15. Prove harmless WSOL lamport surplus remains harmless.
16. Checked-add actual debits and locked delta to Launch.
17. Emit the later-liquidity event.

Every failure must revert the complete transaction.

17. PREFUNDED DETERMINISTIC-ACCOUNT LIVENESS

A canonical future Meteora creation account may already contain donated
lamports while remaining:

- System Program-owned;
- zero-data;
- non-executable.

Treat that account as eligible for initialization.

A canonical downstream creation account is accepted when:

- its address is canonical;
- its owner is the System Program;
- its data length is zero;
- it is non-executable.

Its lamport balance may be zero or positive.

For the future canonical WSOL vault, eligibility is unchanged when its lamport
balance is below, equal to, or above the runtime native-account rent reserve.
Define:

```text
P = lamports present at the future WSOL vault immediately before initialization
R = runtime rent reserve for the initialized 165-byte native SPL Token account

expected_initial_wsol_surplus = max(P - R, 0)
```

Prefund-derived synchronized WSOL surplus is valid donated value held in the
canonical Meteora vault. It is not protocol liquidity, not a protocol deposit,
and not part of Meteora's tracked reserves. It remains separate from
protocol-fee accounting, liquidity calculations, the actual WSOL source debit,
Launch cumulative WSOL deposited, and permanently locked liquidity.

Apply this behavior to:

- customizable pool;
- position;
- position-NFT mint;
- position-NFT token account;
- base vault;
- WSOL vault;
- every equivalent deterministic account initialized by the pinned Meteora
  path.

Let the exact Anchor/Meteora initialization path top up, allocate and assign a
valid prefunded System account.

Continue measuring actual protocol-authority rent debit through before/after
lamport balances.

Required proof:

1. Derive every future downstream account.
2. Retain one-lamport prefunding coverage for the deterministic creation
   accounts and table-drive the future WSOL vault through `P = 0`,
   `0 < P < R`, `P = R`, `P = R + 1`, and one larger deterministic `P > R`.
3. Confirm each supplied prefunded account remains System-owned, zero-data and
   non-executable.
4. Execute normal base-token/WSOL initialization for every WSOL-vault boundary
   case.
5. Confirm every account is created with the correct final owner and data.
6. Confirm
   `observed_initial_wsol_surplus == max(P - R, 0)` in every case.
7. Confirm the actual WSOL source debit and Launch cumulative WSOL deposited
   exclude the prefund-derived surplus.
8. Confirm the position is fully locked.
9. Confirm Launch becomes Active.
10. Confirm actual rent debit reflects only the rent contribution of each
    prefund and the configured protocol-authority reserve remains.
11. Confirm populated-data, executable and incorrectly owned accounts are
    rejected.

Fold the successful above-`R` prefunding case and all five boundary cases into
Broad Test 1.

18. UNSOLICITED TOKEN-VAULT SURPLUS LIVENESS

For an existing pool, distinguish Meteora’s tracked liabilities from physical
vault balances.

For each side:

tracked_amount =
    pool token reserve
    + separately tracked protocol fee

surplus =
    physical vault token amount
    - tracked_amount

Use checked arithmetic.

A physical vault amount below the tracked amount is a deficit and fails.

A physical vault amount above the tracked amount is harmless unsolicited
surplus.

Before later add-and-lock:

base_surplus_before =
    base_vault_before
        .checked_sub(base_tracked_before)?

wsol_surplus_before =
    wsol_vault_before
        .checked_sub(wsol_tracked_before)?

After add and permanent lock:

base_surplus_after =
    base_vault_after
        .checked_sub(base_tracked_after)?

wsol_surplus_after =
    wsol_vault_after
        .checked_sub(wsol_tracked_after)?

Enforce:

base_surplus_after == base_surplus_before
wsol_surplus_after == wsol_surplus_before

For vaults created in the same atomic initialization, require zero base-token
surplus and require WSOL token surplus to equal the prefund-derived
`max(P - R, 0)` value. The initialization-specific WSOL calculation uses the
section 15 formula. Later operations continue using reserve plus separately
tracked protocol fee for both vault liabilities and must preserve the measured
WSOL token surplus exactly.

Required proof:

1. Initialize a normal base-token/WSOL pool.
2. Create unrelated donor token accounts.
3. Transfer a deterministic raw base amount directly into the base vault.
4. Transfer a deterministic raw WSOL amount directly into the WSOL vault.
5. Record both pre-operation surplus amounts.
6. Execute add_and_lock_meteora_liquidity.
7. Confirm the same canonical position is used.
8. Confirm the full liquidity delta is locked.
9. Confirm unlocked and vested liquidity remain zero.
10. Confirm both token surpluses remain unchanged.
11. Confirm a vault deficit is rejected.
12. Confirm post-swap protocol-fee accounting remains correct.

Fold the successful token-donation scenario into Broad Test 3.

19. WSOL LAMPORT-SURPLUS HANDLING

A WSOL token account may receive direct lamport donations that have not been
synchronized into its SPL token amount.

For the canonical WSOL source and WSOL vault:

- require valid native-token-account state;
- read the native rent reserve;
- require lamports >= native reserve + synchronized token amount;
- calculate any extra lamports as unsynchronized lamport surplus;
- exclude unsynchronized surplus from WSOL token accounting;
- allow positive unsynchronized surplus;
- preserve the distinction between token amount and extra lamports;
- use only the synchronized token amount for debit and vault-liability checks.

Prefund-derived synchronized WSOL token surplus and unsynchronized WSOL
lamport surplus are independent values. Both may be positive. Synchronized
surplus participates only in physical-versus-tracked token accounting.
Unsynchronized surplus is excluded from token accounting. Neither value may
prevent a valid operation, and neither may be consumed or altered by the
wrapper operation.

Add focused tests for:

- exact native backing;
- positive unsynchronized lamport surplus;
- invalid native reserve;
- lamports below reserve plus amount;
- token transfer preserving harmless extra lamports.

20. EXISTING CANONICAL POOL POLICY

Derive the customizable pool PDA canonically from:

- base mint;
- WSOL mint;
- pinned Meteora program.

The automatic initialization path creates the pool only when that canonical
customizable pool account is uninitialized.

If it already exists:

- return a specific collision result;
- leave Launch Uninitialized;
- leave all sources and canonical accounts unchanged;
- record the conflicting pool address in logs or the program error context.

The v3.0 release candidate implements one deterministic new-pool path. This
policy remains explicit and test-covered.

21. METEORA SOURCE AND DEPLOYED FIXTURES

Maintain two separately named Meteora fixtures.

21.1 Reproducible source fixture

Retain the source-built production-feature fixture from exact commit:

bdd8a1e355f484b3cff131578a662c560b97b72f

Reverify:

- source commit;
- source tree;
- build command;
- toolchain;
- binary size;
- SHA-256;
- IDL size;
- IDL SHA-256.

21.2 Fresh deployed-program fixture

During final v3.0 closure:

1. Query the canonical Meteora program at finalized commitment.
2. Fetch its ProgramData account.
3. Record finalized context slot.
4. Record deployment slot.
5. Record ProgramData address.
6. Record current upgrade authority.
7. Dump the deployed ELF bytes.
8. Record size and SHA-256.
9. Preserve the dump as an explicitly named pinned test fixture.
10. Compare it with the source-built fixture.
11. Record the exact relationship between deployed behavior and pinned
    source/IDL.

A hash difference is acceptable only when:

- both fixture identities are explicit;
- complete deployment metadata is recorded;
- the same v3.0 behavioral suite passes against both;
- the wrapper’s instruction/account interface remains verified.

22. DETERMINISTIC TOKEN FIXTURES

The final bounded fixture set must provide:

1. Canonical WSOL mint state or deterministic confirmation that the local
   validator exposes the canonical native mint correctly.
2. Runtime-created canonical protocol-authority WSOL ATA.
3. Deterministic WSOL funding through lamport transfer and sync_native.
4. Legacy base-mint fixture.
5. Permissionless Token-2022 base-mint fixture.
6. Transfer-fee base-mint fixture.
7. Badge-required Token-2022 base-mint fixture.
8. Canonical badge for the badge-required base fixture.
9. Donor base account.
10. Donor WSOL account.

Fixture generation and validation must verify:

- address;
- owner;
- raw data length;
- decimals;
- extension list;
- canonical badge derivation;
- badge owner/discriminator/mint;
- exact raw-data hashes for committed fixtures;
- canonical ATA derivation;
- WSOL native-account state.

23. EXACTLY SEVEN BROAD BEHAVIORAL TESTS

Maintain exactly seven broad integration-test functions.

Use compact table-driven subcases inside those tests.

Run the same seven against:

- source-built Meteora fixture;
- deployed-program Meteora fixture.

23.1 Broad Test 1 — base-token/WSOL initialization, prefunded accounts and
initial permanent lock

Arrange:

- securely initialized Config;
- operational authority;
- funded System-owned protocol authority;
- permissionless Token-2022 base mint;
- canonical WSOL quote;
- canonical base source ATA;
- canonical synchronized WSOL source ATA;
- sufficient raw balances;
- one-lamport prefunding coverage for every deterministic downstream creation
  account;
- table-driven future WSOL-vault balances at `P = 0`, `0 < P < R`, `P = R`,
  `P = R + 1`, and one larger deterministic `P > R`.

Execute initialization.

Assert:

- Launch base is the supplied base mint;
- Launch quote is canonical WSOL;
- pool token A is base;
- pool token B is WSOL;
- quote token program is the legacy Token Program;
- quote decimals are 9;
- source WSOL account is canonical and native;
- canonical prefunded accounts initialize successfully;
- expected and observed initial WSOL surplus both equal `max(P - R, 0)` for
  every boundary case;
- the initial base-vault token surplus remains zero;
- prefund-derived synchronized WSOL remains separate from tracked reserves,
  protocol fees, liquidity, source debit, cumulative deposit, and permanent
  lock accounting;
- pool and position identities are exact;
- pool configuration is exact;
- actual base, WSOL and rent debits are exact and within maxima;
- prefunding reduces actual rent debit appropriately;
- authority reserve remains;
- dead liquidity is handled exactly;
- every lockable unit is permanently locked;
- unlocked and vested liquidity are zero;
- exactly one position exists;
- NFT identity and ownership are exact;
- Launch becomes Active;
- cumulative accounting is exact.

23.2 Broad Test 2 — fixed WSOL identity, duplicate initialization and pool
collision

Use compact subcases proving:

- Launch registration accepts canonical WSOL.
- A different quote mint is rejected.
- A different quote token program is rejected.
- Incorrect quote decimals are rejected.
- WSOL cannot be used as the base mint.
- Reversed base/WSOL product orientation is rejected.
- Repeating initialization on an Active Launch fails with no mutation.
- A separately pre-existing canonical base/WSOL customizable pool causes the
  wrapper initialization to fail with the specific collision result.
- The colliding Launch remains Uninitialized.
- All snapshots remain unchanged after failure.

Retain the pure unordered-pool-PDA unit proof.

23.3 Broad Test 3 — later add-and-lock with unsolicited base and WSOL vault
surplus

Initialize a base-token/WSOL pool.

Donate deterministic base and WSOL token amounts directly into both Meteora
vaults.

Execute later add-and-lock.

Assert:

- same Launch, pool, position, NFT mint and NFT account;
- exact source debits;
- pool liquidity delta exact;
- pool permanent-lock delta exact;
- position permanent-lock delta exact;
- zero unlocked liquidity;
- zero vested liquidity;
- exactly one position;
- cumulative accounting exact;
- base token surplus unchanged;
- WSOL token surplus unchanged;
- harmless WSOL lamport surplus remains harmless.

23.4 Broad Test 4 — canonical substitution and badge-required base token

Use:

- a badge-required Token-2022 base fixture;
- canonical WSOL as quote.

Table-drive representative substitutions:

- pool;
- position;
- position-NFT mint;
- position-NFT account;
- base source ATA;
- WSOL source ATA;
- base token program;
- WSOL token program;
- base vault;
- WSOL vault;
- required base badge;
- WSOL badge sentinel address;
- WSOL mint;
- pool authority;
- event authority;
- Meteora program account where deterministic execution permits.

For each case:

- require failure;
- require meaningful logs;
- prove no canonical mutation;
- prove Launch remains Uninitialized;
- prove canonical pool remains absent where expected.

Then execute the valid badge-required-base/WSOL initialization and prove
success with a fully locked position.

23.5 Broad Test 5 — atomic rollback

Initialization rollback:

- use valid base/WSOL accounts;
- permit nested Meteora creation to begin;
- force a deterministic post-CPI rent or final-postcondition failure;
- prove Launch, pool, position, NFT, sources, vaults and authority return to
  their exact previous states.

Later-add rollback:

- initialize normally;
- request a valid liquidity delta with insufficient native base or WSOL
  thresholds;
- prove Launch, pool, position, source and vault state is unchanged;
- prove original permanent lock remains exact.

23.6 Broad Test 6 — real swap, Compounding behavior and post-swap add-and-lock

Initialize a base-token/WSOL pool.

Assert:

- fixed 25-BPS fee;
- Compounding mode 2;
- 10,000 Compounding BPS;
- disabled dynamic fee;
- timestamp activation;
- no alpha vault;
- no ordinary pending LP-fee path.

Execute the smallest deterministic real Meteora swap supported by the fixture.

Calculate expected output and fee changes from the exact pinned semantics.

Assert:

- trader token balances change correctly;
- base and WSOL vault balances change correctly;
- LP-owned fee growth is reflected in reserves;
- protocol fee changes separately;
- ordinary pending position fees remain zero;
- token-vault liabilities remain coherent;
- WSOL native-account state remains valid;
- the position remains fully locked.

Then execute later add-and-lock after reserves, price and protocol-fee fields
have changed.

Assert exact new liquidity and permanent-lock deltas.

23.7 Broad Test 7 — permanently locked liquidity cannot be removed

Initialize a fully locked base-token/WSOL position.

Construct the exact pinned Meteora removal path.

Reach the downstream authorized-liquidity check through the smallest safe local
simulation mechanism.

Assert:

- removal of one permanently locked liquidity unit fails under pinned
  semantics;
- pool is unchanged;
- position is unchanged;
- Launch is unchanged;
- sources are unchanged;
- vaults are unchanged;
- unlocked liquidity remains zero;
- permanent locked liquidity remains exact.

Document precisely that this test is a downstream permanent-lock state proof.

24. FOCUSED UNIT AND SUPPORT TESTS

Add only focused tests for small deterministic invariants.

Required coverage includes:

- exact WSOL mint constant;
- exact WSOL token-program constant;
- exact WSOL decimals;
- Launch rejects a non-WSOL quote;
- Launch rejects base equal to WSOL;
- token orientation validation;
- canonical WSOL ATA derivation;
- WSOL native-account validation;
- WSOL unsynchronized-lamport-surplus handling;
- secure ProgramData/bootstrap-authority parsing;
- Config stores explicit operational authority;
- prefunded System-account eligibility;
- populated, executable and incorrectly owned account rejection;
- tracked vault-liability calculation;
- prefund-derived initial WSOL-surplus boundary calculation;
- initialization-specific checked physical/tracked/surplus accounting;
- positive token surplus;
- vault deficit rejection;
- surplus preservation;
- checked overflow/underflow;
- legacy base profile;
- permissionless Token-2022 base profile;
- disabled TransferHook profile;
- badge-required base profile;
- canonical badge derivation;
- existing PDA, layout, fee, arithmetic, authority and state-transition tests.

Keep broad behavior in the seven tests.

25. COMPUTE, TRANSACTION SIZE AND ACCOUNT HEADROOM

Record for each required successful transaction:

- requested compute-unit limit;
- actual compute units consumed;
- remaining compute units;
- percentage compute headroom;
- serialized transaction size;
- effective runtime transaction-size ceiling;
- remaining bytes;
- percentage size headroom;
- static account count;
- signer count;
- writable account count;
- instruction count.

Required scenarios:

1. Permissionless Token-2022 base/WSOL initialization.
2. Prefunded-account base/WSOL initialization.
3. Badge-required base/WSOL initialization.
4. Normal base/WSOL add-and-lock.
5. Vault-surplus add-and-lock.
6. Post-swap add-and-lock.
7. Secure Config bootstrap.

Use the current explicit 1,400,000-unit request as the ceiling unless the pinned
runtime proves another effective value.

Acceptance requires at least:

- 10% compute headroom for every successful production wrapper transaction;
- 5% serialized-size headroom under the effective runtime ceiling.

Where a scenario falls below either margin, optimize only the narrow
instruction, account list, serialization or validation path and rerun all
affected tests.

26. CANONICAL VERIFICATION SCRIPT

Create one canonical verification entry point, for example:

scripts/verify-meteora-wsol.sh

It must:

1. Print exact tool versions.
2. Print the current Git commit.
3. Run formatting.
4. Run locked metadata resolution.
5. Run locked workspace check.
6. Run locked workspace build.
7. Run strict Clippy.
8. Run program unit tests.
9. Regenerate deterministic synthetic fixtures.
10. Compare fixture bytes.
11. Verify WSOL constants and native-mint state.
12. Verify exactly seven broad integration-test functions.
13. Verify the v3.0 acceptance count.
14. Scan production and test source for behavior-affecting placeholders.
15. Run SBF build.
16. Run the secure-bootstrap support proof.
17. Run the seven broad tests against the source-built Meteora fixture.
18. Reset the ledger and environment.
19. Run the same seven broad tests against the deployed-program fixture.
20. Generate compute and transaction metrics.
21. Enforce headroom assertions.
22. Run Git diff checks.
23. Exit nonzero on any failed gate.

Persistent logs may be written under one ignored log directory.

27. CLEAN-CLONE REPRODUCTION

After implementation:

1. Commit all intended source, tests, fixtures, IDL, scripts, workflow,
   lockfile and canonical documents.
2. Create a brand-new temporary clone from that exact commit.
3. Confirm no development-only untracked file is present.
4. Select the frozen tools.
5. Run the canonical verification script.
6. Require exit status zero.
7. Record clone path, commit, commands and summarized results.
8. Compare generated wrapper ELF and IDL hashes with the development checkout.
9. Confirm byte-identical artifacts for the same platform and toolchain.
10. Record any platform-specific deterministic difference with exact evidence.

All final evidence must reference this exact passing commit.

28. MINIMAL CI

Add one GitHub Actions workflow dedicated to this module.

Use:

- one operating-system target;
- one frozen toolchain;
- one dependency graph;
- one canonical verification script;
- deterministic fixture files;
- one source-built fixture run;
- one pinned deployed-program fixture run.

The workflow must:

- start from a clean hosted runner;
- install/select Rust 1.93.0;
- install/select Anchor CLI 1.0.2;
- install/select Agave 3.1.10;
- verify downloaded tool checksums where official archives are used;
- run the canonical verification script;
- retain useful failure logs;
- report one unambiguous required status.

Cache downloads and Cargo artifacts only where cache restoration cannot
substitute for verification.

The final report identifies:

- workflow file;
- run ID;
- commit SHA;
- green result.

29. FINAL ADVERSARIAL REVIEW

After implementation and deterministic tests pass, perform one separate review
pass from a clean checkout of the final commit.

Begin from:

- this goal;
- SPEC.md;
- ACCEPTANCE.md;
- UPSTREAM.md;
- complete final diff;
- exact pinned Meteora source paths;
- WSOL evidence.

Review at least:

- Config initialization front-running;
- ProgramData and upgrade-authority validation;
- operational-authority storage;
- WSOL constant enforcement;
- base/WSOL orientation;
- Launch seed uniqueness;
- protocol-authority signer construction;
- position-mint signer construction;
- canonical source ATA validation;
- WSOL native-account validation;
- Meteora program validation;
- pool, position, NFT, vault, badge, authority and event derivations;
- prefunded-account behavior;
- account owner/data/executable checks;
- base-mint extension parsing;
- disabled TransferHook handling;
- badge owner/discriminator/mint validation;
- transfer-fee-inclusive base calculations;
- raw WSOL accounting;
- initial expected debit calculation;
- post-CPI actual debit calculation;
- rent debit and reserve protection;
- pool configuration encoding;
- dead-liquidity handling;
- initial lock transition;
- later add-and-lock transition;
- vault protocol-fee accounting;
- unsolicited token-vault surplus;
- WSOL lamport surplus;
- vault deficit behavior;
- checked arithmetic;
- rollback;
- duplicate initialization;
- existing-pool collision;
- state mutation ordering;
- event contents;
- account substitution;
- live Meteora upgradeability risk;
- client/deployment assumptions.

Record every finding with:

- severity;
- affected code;
- exact reasoning;
- reproduction or proof;
- resolution;
- regression test;
- final status.

Acceptance requires:

- zero unresolved Critical findings;
- zero unresolved High findings;
- zero unresolved Medium findings;
- every resolved material finding tied to a test or deterministic proof;
- Low and informational findings recorded with operational consequences.

Rerun the complete verification script after every review-driven code change.

30. RELEASE AND CANARY PACKAGE

Produce a precise release package usable for a controlled canary without
further Meteora contract edits.

Record:

- final wrapper program ID;
- final ELF hash;
- final IDL hash;
- exact WSOL mint constant;
- exact WSOL token program;
- Config PDA;
- protocol-authority PDA;
- secure Config-bootstrap accounts and arguments;
- intended operational authority;
- minimum authority reserve;
- required protocol-authority SOL funding;
- Launch PDA derivation;
- position-mint derivation;
- all Meteora PDA derivations;
- base and WSOL source ATA derivations;
- pool initialization arguments;
- later add-and-lock arguments;
- expected events;
- expected success postconditions;
- expected failure diagnostics;
- compute-budget recommendation;
- transaction-size result;
- deployed-Meteora snapshot slot and hash.

Provide an exact local canary sequence using:

- final wrapper ELF;
- one disposable base mint;
- canonical WSOL;
- trivial bounded token amounts;
- final operational authority;
- canonical protocol-authority source ATAs;
- normal initialization;
- one later add-and-lock;
- state verification after each.

Validate the canary sequence on local Agave using:

- the deployed-program Meteora fixture;
- canonical WSOL;
- final wrapper ELF.

31. FIXED WORK PHASES

Execute in this exact order.

Phase 0 — Create v3.0 branch and inventory

- Create agent/meteora-wsol-production-closure-v3 from the current clean HEAD.
- Confirm branch, HEAD, status, tracked files and remote.
- Inventory all current v2.0 documents, fixtures, scripts and acceptance items.
- Record the exact starting state in STATUS.md.
- Reproduce the existing locked host checks.

Exit condition:
The exact current branch state and reusable generic baseline are documented.

Phase 1 — Freeze v3.0 documents

- Rewrite the product target to base token / canonical WSOL.
- Freeze WSOL constants and token orientation.
- Add secure bootstrap, WSOL validation, prefunded-account, vault-surplus,
  dual-binary, metric, CI, review and release criteria.
- Create the complete v3.0 acceptance checklist.
- Count and freeze it.
- Reset STATUS.md to the v3.0 active phase.

Exit condition:
Every final behavior is defined before production changes.

Phase 2 — Consolidate upstream and fixture evidence

- Preserve exact Meteora source and IDL pins.
- Reverify the source-built fixture.
- Capture a fresh deployed Meteora program snapshot.
- Record canonical WSOL semantics.
- Replace the active fixed-quote fixture path with deterministic WSOL setup.
- Verify base-mint fixtures.

Exit condition:
Every production dependency has exact reproducible evidence.

Phase 3 — Secure bootstrap and WSOL specialization

- Implement secure ProgramData bootstrap.
- Store explicit operational authority.
- Add or freeze WSOL constants.
- Enforce fixed WSOL at registration, initialization and later-add boundaries.
- Add focused support tests.
- Update IDL and canonical documents.

Exit condition:
Only securely authorized base-token/WSOL operations are possible.

Phase 4 — Liveness hardening

- Support valid prefunded downstream creation accounts.
- Measure prefund-derived initial synchronized WSOL surplus as
  `max(P - R, 0)`.
- Preserve that WSOL token surplus exactly across later add-and-lock
  operations.
- Prove all five `P`/`R` boundary cases inside Broad Test 1.
- Implement tracked-liability and preserved-surplus vault accounting.
- Implement WSOL native-account and harmless lamport-surplus validation.
- Add focused tests.
- Integrate successful cases into Broad Tests 1 and 3.

Exit condition:
Lamport and token donations cannot disable valid wrapper flows.

Phase 5 — Final seven-test WSOL suite

- Revise all seven broad tests around canonical WSOL.
- Preserve legacy-base coverage.
- Preserve permissionless Token-2022 coverage.
- Preserve transfer-fee coverage.
- Preserve badge-required base coverage.
- Preserve rollback, real swap, post-swap add and permanent-removal coverage.
- Pass against the source-built fixture.

Exit condition:
All final behavior passes using the reproducible Meteora fixture.

Phase 6 — Deployed-program compatibility

- Switch to the fresh deployed-program fixture.
- Reset validator state.
- Run the same seven broad tests.
- Resolve exact interface/runtime differences through pinned evidence.
- Record results.

Exit condition:
The final wrapper passes against both Meteora fixtures.

Phase 7 — Metrics and reproducibility

- Record compute, transaction size and account metrics.
- Meet required headroom.
- Complete canonical verification script.
- Run it from the development checkout.
- Commit.
- Run it from a clean clone of that exact commit.

Exit condition:
The final commit is independently reproducible with measured headroom.

Phase 8 — CI

- Add one workflow.
- Run it on the final commit.
- Resolve deterministic CI failures.
- Record the final green run.

Exit condition:
GitHub reproduces canonical verification.

Phase 9 — Final adversarial review

- Conduct the isolated review pass.
- Resolve every Critical, High and Medium finding.
- Add regression evidence.
- Rerun the complete script and CI when code changes.

Exit condition:
No unresolved material review finding remains.

Phase 10 — Freeze and handoff

- Complete every ACCEPTANCE.md checkbox.
- Finalize STATUS.md.
- Generate final ELF and IDL hashes.
- Produce the release/canary package.
- Review final Git diff and commit history.
- Identify the frozen release candidate commit.

Exit condition:
No further Meteora contract change is required before a controlled canary.

32. FAILURE HANDLING

For every failed command or test:

1. Record the exact command.
2. Record the exit status.
3. Preserve relevant logs.
4. Classify the failure as:
   - repository implementation;
   - dependency graph;
   - WSOL account handling;
   - base-mint fixture;
   - source Meteora fixture;
   - deployed Meteora fixture;
   - validator/runtime;
   - transaction limits;
   - account validation;
   - test assumption;
   - CI environment.
5. Identify the narrow root cause.
6. Fix that root cause.
7. Run the smallest affected proof.
8. Run the complete verification sequence before completion.
9. Update STATUS.md.

A genuine product blocker exists only when exact canonical WSOL state and the
currently deployed Meteora program cannot support a base-token/WSOL
Compounding pool with the required canonical and atomic guarantees.

Such a conclusion requires:

- exact source or account evidence;
- exact binary/IDL evidence;
- deterministic reproduction;
- clear identification of the unsupported guarantee.

33. FROZEN ACCEPTANCE CATEGORIES

ACCEPTANCE.md must contain explicit checkboxes covering every item below.

33.1 Repository and durable memory

- v3.0 branch created from the exact clean starting commit.
- AGENTS.md is v3.0 and current.
- SPEC.md is v3.0 and current.
- UPSTREAM.md is current.
- ACCEPTANCE.md is complete and counted.
- STATUS.md is current.
- Source hierarchy is recorded.
- Final active artifacts describe base/WSOL.
- Every final claim has evidence.

33.2 Toolchain

- Rust 1.93.0.
- Edition 2021.
- Anchor CLI 1.0.2.
- anchor-lang =1.0.2.
- anchor-spl =1.0.2.
- Agave 3.1.10.
- Cargo.lock committed.
- Exact Meteora source pin.
- Exact matching IDL pin.
- Clean locked build.

33.3 WSOL specialization

- WSOL mint constant exact.
- WSOL token program exact.
- WSOL decimals exact.
- Base differs from WSOL.
- Launch quote fixed to WSOL.
- Pool token A is base.
- Pool token B is WSOL.
- WSOL source ATA canonical.
- WSOL vault canonical.
- WSOL badge sentinel canonical.
- WSOL native-account state validated.
- Unsynchronized lamport surplus handled.
- Wrong quote rejected.
- Wrong orientation rejected.
- IDL updated.

33.4 Secure Config bootstrap

- Executable wrapper account validated.
- ProgramData validated.
- Loader ownership validated.
- Upgrade authority parsed.
- Bootstrap signer matched.
- Operational authority stored.
- Unauthorized signer rejected.
- Wrong ProgramData rejected.
- Immutable-before-init state rejected.
- Duplicate Config initialization rejected.
- Bootstrap support proof passes.

33.5 Protocol authority

- Canonical seeds.
- System-owned.
- Zero-data.
- Non-executable.
- Correct bump.
- Correct source-ATA authority.
- Correct pool creator.
- Correct position owner.
- Correct NFT owner.
- Correct rent payer.
- Correct invoke_signed path.
- Rent maximum enforced.
- Reserve enforced.

33.6 Base-mint validation

- Legacy base supported.
- Actual base token program validated.
- Base decimals validated.
- Raw units used.
- Permissionless Token-2022 profile exact.
- Disabled TransferHook rule exact.
- Badge-required profile exact.
- Missing badge rejected.
- Mismatched badge rejected.
- Spoofed badge rejected.
- Base profile stored and revalidated.

33.7 Pool

- Canonical customizable pool derived.
- Existing-pool collision detected.
- Correct base and WSOL mints.
- Correct orientation.
- Fixed 25-BPS fee.
- Compounding mode 2.
- 10,000 Compounding BPS.
- Dynamic fee disabled.
- Timestamp activation.
- Immediate activation.
- Alpha vault disabled.
- Full-range Compounding values.
- Exact creator.
- Full post-CPI validation.

33.8 Position and permanent locking

- Canonical position-mint PDA.
- Position mint signs.
- Canonical position.
- Canonical NFT account.
- NFT account owned by protocol authority.
- Position belongs to pool.
- One position per base mint.
- Exact dead-liquidity handling.
- Initial lock exact.
- Later lock exact.
- Pool lock totals exact.
- Position lock totals exact.
- Zero unlocked after success.
- Zero vested after success.
- Initial flow atomic.
- Later flow atomic.
- Permanent removal rejected.

33.9 Debits and accounting

- Initial expected base debit.
- Initial expected WSOL debit.
- Transfer-fee-inclusive base handling.
- Initial base maximum.
- Initial WSOL maximum.
- Rent maximum.
- Later native base threshold.
- Later native WSOL threshold.
- Later wrapper base maximum.
- Later wrapper WSOL maximum.
- Checked subtraction.
- Checked cumulative addition.
- Underflow rejected.
- Overflow rejected.
- Actual values stored.
- Caller maxima never stored as actuals.
- Rollback after post-CPI failure.

33.10 Prefunded accounts

- Pool prefunding supported.
- Position prefunding supported.
- NFT-mint prefunding supported.
- NFT-account prefunding supported.
- Base-vault prefunding supported.
- WSOL-vault prefunding supported below, equal to, and above the exact runtime
  native rent reserve.
- Incorrect owner rejected.
- Populated data rejected.
- Executable account rejected.
- Reduced actual rent debit measured.

33.11 Vault and WSOL surplus

- Tracked liabilities include protocol fees.
- Initial base-token surplus is zero and initial WSOL token surplus equals
  `max(P - R, 0)`.
- Positive base token surplus accepted.
- Positive WSOL token surplus accepted.
- Base surplus preserved.
- WSOL surplus preserved.
- Vault deficit rejected.
- WSOL unsynchronized lamport surplus accepted.
- WSOL token accounting excludes unsynchronized lamports.
- Checked overflow/underflow.
- Post-swap behavior coherent.

33.12 Tests

- Exactly seven broad tests.
- Broad Test 1 passes.
- Broad Test 2 passes.
- Broad Test 3 passes.
- Broad Test 4 passes.
- Broad Test 5 passes.
- Broad Test 6 passes.
- Broad Test 7 passes.
- Secure-bootstrap support test passes.
- Unit/support tests pass.
- Fixture integrity passes.
- Source-fixture seven-test suite passes.
- Deployed-fixture seven-test suite passes.
- Tests deterministic.
- One bounded harness.
- Fresh ledger behavior deterministic.

33.13 Metrics

- Permissionless Token-2022 base/WSOL initialization CU recorded.
- Prefunded initialization CU recorded.
- Badge-required initialization CU recorded.
- Normal add CU recorded.
- Surplus add CU recorded.
- Post-swap add CU recorded.
- Bootstrap CU recorded.
- Every required case has at least 10% CU headroom.
- Transaction sizes recorded.
- Every required case has at least 5% size headroom.
- Account counts recorded.
- Signer and writable counts recorded.

33.14 Reproducibility and CI

- Canonical script exists.
- Canonical script exits zero locally.
- Final clean clone exits zero.
- No untracked dependency.
- Fixture regeneration exact.
- Final ELF hash recorded.
- Final IDL hash recorded.
- Single CI workflow exists.
- CI installs exact tools.
- CI runs canonical script.
- CI green on final commit.
- Workflow run ID recorded.

33.15 Final review

- Separate review completed.
- Critical findings resolved.
- High findings resolved.
- Medium findings resolved.
- Resolutions have regression evidence.
- Low/informational findings recorded.
- Full verification rerun after review changes.

33.16 Release readiness

- Final commit identified.
- Final branch or tag identified.
- Source and deployed Meteora hashes recorded.
- WSOL constants recorded.
- Deployment manifest complete.
- Secure Config-bootstrap sequence complete.
- Local canary sequence complete.
- Canary passes against deployed Meteora fixture.
- STATUS.md reports zero incomplete criteria.
- Final diff contains acceptance-mapped changes only.
- Module frozen.

34. DEFINITION OF DONE

Done means all of the following are simultaneously true:

1. The current generic implementation has been advanced through one surgical
   Production Closure v3.0 pass.
2. Every registered base mint is paired only with canonical WSOL.
3. The pool stores base as token A and WSOL as token B.
4. Config can only be bootstrapped by the wrapper’s current deployment
   authority, which selects the operational authority.
5. Arbitrary Config initialization is impossible.
6. Each base mint has one canonical Launch PDA.
7. Each eligible base/WSOL pair creates one canonical DAMM v2 Compounding pool.
8. Each Launch uses one canonical protocol-owned position.
9. Initial liquidity is deposited and permanently locked atomically.
10. Every later liquidity addition is deposited and permanently locked
    atomically.
11. Zero unlocked and zero vested liquidity remain after every successful
    wrapper operation.
12. LP-owned Meteora trading fees compound at 10,000 Compounding BPS.
13. Deterministic-account lamport donations cannot block initialization.
14. Base or WSOL vault token donations cannot block later additions.
15. WSOL lamport donations cannot corrupt raw WSOL accounting.
16. Vault deficits remain rejected.
17. Actual base, WSOL and rent debits remain measured and bounded.
18. All canonical accounts, programs, profiles, badges, PDAs, vaults,
    ownership relations, fee settings and lock transitions are verified.
19. Exactly seven broad tests pass against the reproducible source-built
    Meteora fixture.
20. The same seven tests pass against the fresh pinned deployed-program
    fixture.
21. Focused unit and support tests pass.
22. Fixture generation is deterministic.
23. Required transactions retain the frozen compute and size headroom.
24. The canonical verification script passes.
25. The script passes from a fresh clone of the final commit.
26. The single CI workflow is green on that commit.
27. The final isolated adversarial review has no unresolved Critical, High or
    Medium findings.
28. Every v3.0 acceptance checkbox has implementation, deterministic evidence
    and a STATUS.md record.
29. The release and local-canary package is complete.
30. No further Meteora contract edit is required before a controlled
    deployment canary.

At completion, provide one final report containing:

1. Final verdict.
2. Final commit and branch or tag.
3. Exact files changed.
4. Exact WSOL constants and validation model.
5. Exact base-mint profiles exercised.
6. Exact source-built Meteora fixture provenance and hash.
7. Exact deployed-Meteora fixture slot, ProgramData, authority and hash.
8. Final Config-bootstrap model.
9. Final account and PDA model.
10. Final instruction interfaces.
11. Final pool settings.
12. Final WSOL and vault-surplus invariants.
13. Final debit and permanent-lock invariants.
14. Exact seven broad tests and results against both fixtures.
15. Unit and support-test results.
16. Compute, size and account-count metrics.
17. Clean-clone verification command and result.
18. CI workflow run and result.
19. Security-review findings and resolutions.
20. Final ELF and IDL hashes.
21. Deployment and canary prerequisites.
22. Acceptance count confirming every item is checked.

Continue until this exact definition is satisfied, then freeze the Meteora
module.
