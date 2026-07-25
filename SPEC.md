# Meteora Production Closure v2.0 Specification

Complete and freeze the production-ready Meteora DAMM v2 module for
launched-token / official-PUMP pools.

This document is the durable repository transcription of the frozen v2.0 user
goal. If transcription drift is ever found, the original frozen goal remains
higher priority.

1. MISSION

Take the existing Alignment Liquidity implementation and complete one bounded
production-closure pass for its Meteora DAMM v2 integration.

The final module must provide a stable, reproducible, reviewable on-chain
primitive that, for each launched token:

1. Registers the launched token against the official PUMP mint.
2. Creates exactly one canonical Meteora DAMM v2 customizable Compounding pool
   whose stored token orientation is:
   - token A / base = the launched token;
   - token B / quote = official PUMP.
3. Creates exactly one canonical protocol-owned Meteora position.
4. Deposits the initial liquidity and permanently locks every lockable unit in
   the same atomic wrapper instruction.
5. Accepts later liquidity additions into that same position and permanently
   locks exactly the newly added liquidity in the same atomic wrapper
   instruction.
6. Preserves zero unlocked and zero vested liquidity after every successful
   protocol operation.
7. Enforces the official PUMP quote mint, canonical accounts, actual token
   programs, mint profiles, token badges, debit ceilings, rent limits, pool
   configuration, ownership relationships, and permanent-lock postconditions.
8. Remains operational when deterministic downstream accounts have been
   harmlessly prefunded with lamports.
9. Remains operational when unsolicited token transfers have created a surplus
   in either Meteora vault.
10. Uses a securely bootstrapped Config authority.
11. Is verified against:
    - a reproducible source-built Meteora fixture;
    - a fresh snapshot of the deployed Meteora program;
    - an exact finalized snapshot of the official PUMP mint profile.
12. Builds and passes its complete verification sequence from a fresh clone of
    the final public commit.
13. Has one canonical CI workflow that reproduces the same verification.
14. Records actual compute consumption, transaction size, account count,
    fixture provenance, hashes, and remaining headroom.
15. Completes a separate final adversarial review pass over the frozen commit.
16. Ends as a release candidate that requires no further Meteora contract
    changes before a controlled deployment canary.

This goal supersedes the earlier generic quote-asset product definition. The
official PUMP token is the single fixed quote asset for every production
Launch.

The official PUMP mint is permanently frozen as:

pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn

The Meteora module begins with both required assets already present in the
canonical protocol-authority associated-token accounts. Its successful endpoint
is a canonical Meteora position whose intended liquidity is permanently locked
and whose verified accounting is stored in Launch.

Every implementation activity must map directly to an acceptance criterion in
this goal. Once every criterion has implementation, deterministic evidence, and
a recorded result, freeze the module and stop.

2. STARTING REPOSITORY AND BASELINE

Repository:

https://github.com/gr777dt/alignment-liquidity

Public starting branch:

main

Goal-authored public starting commit:

`16870f34be7ca58e286b0bb6cb62340678907fec`

That root was subsequently deleted and recreated solely to correct Git author
attribution. The active public root is:

`4121271b4ba86f4e915a90da885f06494288a905`

Both commits have the identical source tree:

`bd98f44d03c1b0b095752e634da900b0a824a08f`

Base all v2.0 work and history on current public root `4121271…`; do not
reintroduce the deleted `Statius` commit. Treat `4121271…` as the authoritative
equivalent of the goal-authored baseline.

The older development checkout and the recreated public repository have
unrelated Git histories. Treat the public commit above as the sole Git
baseline. Bring the canonical Markdown documents into the fresh working clone
as durable project context, then revise them for this goal.

The existing implementation is the starting implementation. Preserve its
working architecture and make surgical changes around the exact production
closure requirements below.

The reported baseline is:

- Rust unit tests: 17/17 passed.
- Complete local-validator test binary: 9/9 passed.
- Broad behavioral integration tests: exactly seven.
- Pinned Meteora program-source commit:
  bdd8a1e355f484b3cff131578a662c560b97b72f
- Meteora program ID:
  cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG
- Wrapper program ID:
  EqEyjzqyXPzQDNtj1sJWQKzw1jqy9VyazXqJS8DineBv
- Public source/configuration/test blobs were reported byte-identical to the
  tested development checkout.
- The complete validator suite was rerun from the fresh current-public-root
  workspace during Phase 0 and passed 9/9 in 37.94 seconds after an offline
  `anchor build --ignore-keys`.

Reverify every baseline claim from the fresh clone. Treat recorded historical
results as orientation, not as substitute evidence for the final commit.

3. FROZEN TOOLCHAIN

Keep the following versions exact:

Rust:             1.93.0
Rust edition:     2021
Anchor CLI:       1.0.2
anchor-lang:      =1.0.2
anchor-spl:       =1.0.2
Solana/Agave:     3.1.10
Package manager:  Cargo

Retain a committed Cargo.lock.

Retain compatibility-sensitive versions already resolved by the project,
including the exact Anchor procedural-crate line and the upstream-compatible
ruint selection.

Keep the direct Meteora CPI dependency tied to an exact reviewed upstream
commit. Keep the matching IDL tied to the corresponding reviewed artifact.

Every final build, test, fixture, metric, and review result must identify the
exact commit and dependency graph it covers.

4. CANONICAL DURABLE MEMORY

Before changing production code, restore and revise these five files:

AGENTS.md
SPEC.md
UPSTREAM.md
ACCEPTANCE.md
STATUS.md

Version the revised frozen target as:

Meteora Production Closure v2.0

Use this source-of-truth hierarchy:

1. The frozen v2.0 user goal
2. SPEC.md
3. ACCEPTANCE.md
4. UPSTREAM.md
5. AGENTS.md
6. STATUS.md
7. Current implementation
8. Comments and temporary working notes

4.1 AGENTS.md

AGENTS.md must require every agent to:

- Read SPEC.md, ACCEPTANCE.md, UPSTREAM.md, and STATUS.md before editing code.
- Treat the five canonical documents as durable memory.
- Work only against the frozen v2.0 acceptance criteria.
- Preserve the existing tested implementation as the baseline.
- Update STATUS.md after every meaningful discovery, failure, code milestone,
  fixture change, test result, review finding, or verification result.
- Reuse completed upstream research and recorded evidence.
- Keep shared helpers small, local, and directly connected to a frozen
  invariant.
- Use exactly one broad integration harness.
- Preserve exactly seven broad behavioral integration tests.
- Record exact commands, exit statuses, hashes, slots, addresses, metrics, and
  source locations.
- Check an acceptance item only when production code, passing deterministic
  evidence, and a matching STATUS.md record all exist.
- Continue until all acceptance items pass simultaneously.
- Freeze the module immediately after completion.

4.2 SPEC.md

SPEC.md must encode the complete final technical specification from this goal,
including:

- official PUMP mint and its role;
- fixed token orientation;
- Config bootstrap model;
- protocol-authority model;
- Launch model;
- source ATA model;
- pool configuration;
- position model;
- PUMP mint-profile handling;
- general launched-token mint handling;
- canonical Meteora derivations;
- initialization interface;
- later add-and-lock interface;
- prefunded-account behavior;
- vault-surplus behavior;
- debit and rent accounting;
- state transitions;
- atomicity;
- tests;
- compute and transaction headroom;
- fixture provenance;
- deployed-program compatibility;
- final review;
- definition of done.

4.3 UPSTREAM.md

UPSTREAM.md must record exact, independently reproducible facts for:

Meteora:
- repository;
- source commit;
- source tree;
- release;
- CPI crate source;
- matching IDL source;
- program ID;
- ProgramData address;
- finalized deployment slot used for the live snapshot;
- observed upgrade authority;
- source-built binary path, size, and SHA-256;
- live-deployed binary path, size, and SHA-256;
- IDL path, size, and SHA-256;
- relevant instructions and discriminators;
- exact account layouts;
- exact PDA seeds;
- dead-liquidity behavior;
- compounding behavior;
- mint and badge validation;
- add-liquidity thresholds;
- permanent-lock behavior;
- removal behavior;
- program upgradeability trust boundary.

Official PUMP:
- exact mint;
- finalized RPC endpoint class used for capture;
- finalized context slot;
- account owner program;
- executable flag;
- account data length;
- account data SHA-256;
- decimals;
- supply;
- mint authority state;
- freeze authority state;
- complete Token-2022 extension list, when applicable;
- decoded state of every extension;
- TransferHook authority and program-ID state, when present;
- MetadataPointer state, when present;
- TokenMetadata state, when present;
- canonical Meteora TokenBadge PDA;
- whether that badge account existed at the capture slot;
- badge owner, discriminator, embedded mint, length, and SHA-256 when present;
- exact production compatibility conclusion.

Every claim must be tied to a command, source location, RPC response, or hash.

4.4 ACCEPTANCE.md

Create the v2.0 checklist before implementation.

The checklist is fixed by this goal.

Every box requires all three forms of evidence:

1. Production implementation.
2. Passing automated test or deterministic validation command.
3. Exact command and result recorded in STATUS.md.

Maintain a counted total. The final report must state:

- total acceptance criteria;
- completed criteria;
- unchecked criteria;
- exact seven-test count;
- unit/support-test count;
- verification commit.

4.5 STATUS.md

Use this exact structure:

# Current Status

## Target version

## Starting public commit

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

## PUMP snapshot

## Meteora source fixture

## Meteora deployed fixture

## Compute and transaction metrics

## Security review findings

## Open implementation risks

## Exact next action

STATUS.md must remain concise, current, and factual.

The first update must reopen the project from the historical “Complete” status
and identify Production Closure v2.0 as the active phase.

5. FROZEN PRODUCT AND ACCOUNT MODEL

5.1 Official PUMP quote

Add one canonical program constant equivalent to:

pub const PUMP_MINT: Pubkey =
    pubkey!("pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn");

The only accepted production quote mint is PUMP_MINT.

For every Launch:

base_mint  = launched token
quote_mint = PUMP_MINT

The stored Meteora pool orientation must be:

token_a_mint = base_mint
token_b_mint = PUMP_MINT

The customizable pool PDA remains Meteora’s canonical unordered-pair PDA, but
the pool’s stored A/B identity must match the orientation above.

Preserve the existing compact `quote_*` state fields where doing so retains the
tested layout and minimizes the diff. Their frozen production meaning is
official PUMP.

5.2 Config PDA

Seeds:

[b"config"]

Config stores at least:

- version;
- operational authority;
- minimum protocol-authority reserve;
- config bump;
- protocol-authority bump.

Config initialization must use the secure bootstrap process in section 8.

5.3 Protocol-authority PDA

Seeds:

[
    b"protocol_authority",
    config.key().as_ref(),
]

The protocol authority remains:

- System Program-owned;
- zero-data;
- non-executable;
- funded with SOL;
- the owner of canonical source ATAs;
- the Meteora pool creator;
- the Meteora position owner;
- the owner of the position-NFT token account;
- the payer for recoverable Meteora rent;
- an invoke_signed signer.

Validate its exact address, bump, owner, data length, and executable state
before every relevant CPI.

5.4 Launch PDA

Seeds:

[
    b"launch",
    base_mint.key().as_ref(),
]

Launch represents one launched token paired with official PUMP.

Launch stores:

- version;
- Uninitialized or Active status;
- Config;
- base mint;
- quote mint, which must equal PUMP_MINT;
- base token program;
- PUMP token program;
- base decimals;
- PUMP decimals;
- base mint profile;
- PUMP mint profile;
- Meteora pool;
- Meteora position;
- position-NFT mint;
- position-NFT token account;
- cumulative actual base deposited;
- cumulative actual PUMP deposited;
- cumulative permanently locked liquidity;
- canonical bumps.

Launch becomes Active only after the complete initialization, permanent lock,
reload, debit verification, and final postconditions succeed.

5.5 Canonical source ATAs

Before either liquidity flow, the relevant assets are in canonical ATAs for:

owner = protocol_authority

Base source:
- mint = launched token;
- token program = actual base-mint token program.

PUMP source:
- mint = PUMP_MINT;
- token program = actual PUMP mint token program.

Validate for each source:

- canonical ATA address using the correct token program;
- account owner program;
- mint;
- token authority;
- initialized usable state;
- raw balance.

All arithmetic and cumulative accounting use raw token units.

5.6 Position mint and downstream accounts

Wrapper position-NFT mint seeds:

[
    b"meteora_position_nft",
    launch.key().as_ref(),
]

Use the wrapper PDA as the required position-mint signer through
invoke_signed.

Derive and validate from the exact Meteora source:

- customizable pool;
- position;
- position-NFT token account;
- base vault;
- PUMP vault;
- base badge;
- PUMP badge;
- pool authority;
- event authority.

There is exactly one canonical protocol position for each Launch.

Every later addition uses that same position.

6. FROZEN POOL CONFIGURATION

Create the pool with exactly:

Meteora product:       DAMM v2 customizable pool
Liquidity mode:        full-range Compounding
Token A:               launched token
Token B:               official PUMP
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

The pool must be loaded and revalidated after initialization and before every
later addition.

The wrapper must verify all frozen immutable identity and configuration fields
without comparing legitimate mutable price, reserve, fee, or liquidity fields
to initialization-time values.

7. FINAL PROGRAM INTERFACES

The program retains these lifecycle operations:

1. Secure Config initialization.
2. Launch registration.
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

`max_quote_debit` is the maximum raw PUMP debit.

The generated IDL must express the final account and argument interfaces
exactly.

8. SECURE CONFIG BOOTSTRAP

The final program must prevent an arbitrary wallet from becoming Config
authority immediately after program deployment.

Implement a secure one-time bootstrap tied to the deployed wrapper program’s
canonical upgrade authority.

Use an interface semantically equivalent to:

initialize_config(
    min_authority_reserve_lamports: u64,
    operational_authority: Pubkey,
)

Required bootstrap accounts include:

- canonical Config PDA;
- canonical protocol-authority PDA;
- bootstrap-authority signer;
- wrapper executable program account;
- wrapper ProgramData account;
- System Program.

Validate:

1. The executable program account equals the wrapper program ID.
2. The executable program account is owned by the expected upgradeable loader.
3. The ProgramData PDA/address is canonically linked to the wrapper program.
4. ProgramData is owned by the expected loader.
5. ProgramData deserializes as the correct loader state.
6. ProgramData’s current upgrade authority equals bootstrap_authority.
7. bootstrap_authority signed.
8. operational_authority is non-default.
9. Config is uninitialized.
10. The protocol-authority PDA has the frozen shape.

On success, store operational_authority in Config.

All later privileged wrapper operations use that stored operational authority.

This permits the deployment authority to bootstrap Config while selecting the
final operational wallet, multisig, or parent-program PDA.

The deployment documentation must state that Config is initialized before any
upgrade authority is revoked.

Required deterministic tests:

- correct upgrade authority successfully initializes Config;
- unrelated signer is rejected;
- wrong ProgramData account is rejected;
- ProgramData for another program is rejected;
- an immutable ProgramData state without an upgrade authority is rejected
  before Config exists;
- Config cannot be initialized twice;
- stored operational authority is the explicit supplied value.

Use the smallest focused validator-backed or program-test proof that exercises
the real bootstrap path. This is a narrow support test and does not increase
the seven broad Meteora test count.

9. OFFICIAL PUMP PRODUCTION SNAPSHOT AND FIXTURE

9.1 Finalized capture

Fetch the official PUMP mint through a finalized mainnet RPC read.

Record the exact context slot and complete raw response.

Decode the account using the exact SPL Token or Token-2022 libraries pinned by
the workspace.

Record every field listed in UPSTREAM.md.

Derive the canonical Meteora PUMP TokenBadge PDA and fetch it at the same
finalized commitment.

Conclude explicitly whether the exact PUMP profile:

- is permissionlessly supported by the pinned Meteora mint-validation rules; or
- requires the canonical Meteora badge.

Where a TransferHook extension exists, decode both authority and program ID and
prove whether it is fully disabled under the exact pinned Meteora rules.

9.2 Deterministic fixture

Add a deterministic official-PUMP fixture usable by the local validator.

The fixture must preserve:

- the exact official PUMP mint address;
- the captured owner program;
- the complete captured mint data bytes;
- the captured data length;
- the exact extension profile;
- the exact mint account SHA-256.

Create a canonical synthetic protocol-authority PUMP ATA fixture with:

- the exact canonical ATA address;
- the actual PUMP token program;
- mint = official PUMP;
- owner/authority = protocol-authority PDA;
- initialized state;
- sufficient raw balance for all bounded tests;
- any token-account extensions required by the PUMP mint.

The fixture generator must deterministically recreate every synthetic account
byte-for-byte.

When the PUMP badge exists or is required, include its exact captured account
as a pinned fixture and validate it at runtime.

When the badge is not required and did not exist at the capture slot, record
that fact and continue supplying the canonical uninitialized badge PDA address
to Meteora in the required A/B remaining-account order.

9.3 Fixture integrity proof

The final verification must:

- regenerate synthetic PUMP fixture accounts in a fresh temporary directory;
- compare them byte-for-byte with committed fixture files;
- verify official mint raw-data SHA-256;
- verify token program;
- verify decoded decimals;
- verify complete extension list;
- verify disabled-hook state where present;
- verify canonical source ATA;
- verify canonical badge PDA;
- verify badge contents when present.

10. ON-CHAIN PUMP SPECIALIZATION

Apply the official-PUMP constraint at every relevant boundary.

10.1 Launch registration

`initialize_launch` must require:

- quote mint equals PUMP_MINT;
- base mint differs from PUMP_MINT;
- supplied PUMP token program owns PUMP_MINT;
- base and PUMP source identity can later be derived canonically;
- Launch stores PUMP_MINT as quote mint.

10.2 Pool initialization

`initialize_meteora_compounding_pool` must independently reassert:

- Launch quote mint equals PUMP_MINT;
- supplied quote mint equals PUMP_MINT;
- PUMP_MINT occupies token B;
- actual PUMP token program is correct;
- current PUMP decimals/profile match the accepted Launch profile;
- canonical PUMP badge address is supplied;
- badge contents are valid when required;
- PUMP source ATA is canonical.

10.3 Later additions

`add_and_lock_meteora_liquidity` must independently reassert the same PUMP
identity, program, mint-profile, badge, source-ATA, pool-token-B, and vault
relationships.

10.4 Postconditions

After pool initialization and every later addition, verify:

- pool token A is Launch base;
- pool token B is PUMP_MINT;
- Launch quote mint remains PUMP_MINT;
- PUMP vault uses the correct token program;
- cumulative quote deposits represent measured raw PUMP debits.

Add specific, stable program errors for official-PUMP identity or orientation
violations.

11. MINT, TOKEN-PROGRAM, EXTENSION, AND BADGE VALIDATION

Retain the generic launched-token support already provided by the wrapper.

For both the launched token and official PUMP:

1. Inspect the mint account.
2. Validate account owner.
3. Determine the actual token program.
4. Decode decimals.
5. Decode the complete Token-2022 extension list when applicable.
6. Apply validation at least as strict as the exact pinned Meteora source.
7. Derive the canonical badge PDA.
8. Validate badge data when the profile requires it.
9. Store the accepted profile in Launch.
10. Revalidate the stored profile before every later addition and immediately
    before sensitive lock CPIs.

Legacy SPL Token mints remain directly supported.

For Token-2022, permissionless acceptance remains exactly the pinned profile:

- TransferFeeConfig;
- MetadataPointer;
- TokenMetadata;
- TransferHook only when both its authority and program ID are unset.

Every other extension profile follows the canonical badge path.

All transfers and accounting use raw amounts.

Transfer-fee-inclusive debits use the exact pinned Meteora/SPL calculation.

12. PREFUNDED DETERMINISTIC-ACCOUNT LIVENESS

A canonical future Meteora account may already contain donated lamports while
remaining a System-owned, zero-data, non-executable account.

Treat that account as valid for initialization.

Refactor the current “fresh account” validation so that a canonical creation
target is accepted when:

- its address is canonical;
- its owner is the System Program;
- its data length is zero;
- it is non-executable.

Its existing lamport balance may be zero or positive.

Apply this behavior consistently to:

- customizable pool;
- position;
- position-NFT mint;
- position-NFT token account;
- base vault;
- PUMP vault;
- every equivalent deterministic downstream account initialized by the pinned
  Meteora instruction.

Let the exact Anchor/Meteora initialization path top up, allocate, and assign
a valid prefunded System account.

Continue measuring the actual protocol-authority rent debit through before and
after lamport balances. Existing donations reduce the measured protocol debit;
they never increase the caller-approved debit.

Required test behavior:

1. Derive every future downstream creation address.
2. Transfer one lamport to each address before initialization.
3. Confirm each remains System-owned, zero-data, and non-executable.
4. Execute the normal launched-token/PUMP pool initialization.
5. Confirm every account is created with the correct final owner and data.
6. Confirm the position is fully locked.
7. Confirm Launch is Active.
8. Confirm the actual protocol-authority rent debit reflects the prefunding.
9. Confirm the configured reserve remains.
10. Confirm a populated-data, executable, or incorrectly owned account is still
    rejected.

Fold the successful prefunding scenario into Broad Test 1.

Add small unit tests for the account-eligibility helper.

13. UNSOLICITED METEORA-VAULT SURPLUS LIVENESS

For an existing pool, distinguish Meteora’s tracked liabilities from physical
vault balances.

For each side, calculate with checked arithmetic:

tracked_amount =
    pool token reserve
    + separately tracked protocol fee

surplus =
    physical vault balance
    - tracked_amount

A physical vault balance below the tracked amount is a deficit and must fail.

A physical vault balance above the tracked amount is an unsolicited surplus and
must remain compatible with later add-and-lock operations.

For `add_and_lock_meteora_liquidity`:

Before CPI:

base_surplus_before =
    base_vault_before
        .checked_sub(base_tracked_before)?;

pump_surplus_before =
    pump_vault_before
        .checked_sub(pump_tracked_before)?;

After add and permanent lock:

base_surplus_after =
    base_vault_after
        .checked_sub(base_tracked_after)?;

pump_surplus_after =
    pump_vault_after
        .checked_sub(pump_tracked_after)?;

Enforce:

base_surplus_after == base_surplus_before
pump_surplus_after == pump_surplus_before

This proves the wrapper neither consumes nor creates unexplained surplus.

For freshly initialized vaults, retain the stronger exact-zero-surplus
postcondition because the vaults were created inside the same atomic operation.

Required test behavior:

1. Initialize a normal launched-token/PUMP pool.
2. Create unrelated donor token accounts.
3. Transfer a deterministic raw amount directly into the base Meteora vault.
4. Transfer a deterministic raw PUMP amount directly into the PUMP Meteora
   vault.
5. Record the resulting pre-operation surplus on each side.
6. Execute `add_and_lock_meteora_liquidity`.
7. Confirm the same canonical position is used.
8. Confirm the full liquidity delta is permanently locked.
9. Confirm unlocked and vested liquidity are zero.
10. Confirm each surplus is unchanged after the operation.
11. Confirm a synthetic or deterministic vault deficit is rejected.
12. Confirm post-swap protocol-fee accounting remains correct.

Fold the successful donation scenario into Broad Test 3.

Add focused unit tests for:

- exact tracked balance;
- positive surplus;
- deficit rejection;
- checked overflow;
- unchanged-surplus transition.

14. INITIALIZATION FLOW

Retain the existing semantic interface and atomic structure.

Before CPI, validate:

- canonical Config;
- operational authority;
- canonical Launch;
- Uninitialized status;
- official PUMP quote;
- canonical protocol authority;
- protocol-authority shape;
- sufficient rent allowance plus reserve;
- base mint;
- PUMP mint;
- actual token programs;
- current decimals and mint profiles;
- canonical badges;
- canonical source ATAs;
- exact Meteora program ID;
- canonical pool authority;
- canonical event authority;
- canonical customizable pool;
- canonical position-NFT mint;
- canonical position;
- canonical NFT account;
- canonical base and PUMP vaults;
- frozen fee configuration;
- initial sqrt-price bounds;
- initial liquidity above dead liquidity;
- expected transfer-fee-inclusive source requirements;
- caller token maxima;
- caller rent maximum.

Take snapshots of:

- protocol-authority lamports;
- base source raw balance;
- PUMP source raw balance.

Within one wrapper instruction:

1. Initialize the canonical customizable Compounding pool.
2. Create the initial position and position NFT.
3. Deposit initial liquidity.
4. Reload the position.
5. Read the actual initial unlocked liquidity.
6. Verify it matches the pinned dead-liquidity behavior.
7. Revalidate sensitive identities.
8. Permanently lock all actual initial unlocked liquidity.
9. Reload pool, position, NFT, sources, vaults, and authority.
10. Measure actual base, PUMP, and rent debits.
11. Enforce maxima and reserve.
12. Verify exact frozen configuration.
13. Verify initial vault coherence.
14. Verify position and pool lock totals.
15. Store profiles, addresses, actual deposits, and actual locked liquidity.
16. Mark Launch Active.
17. Emit the initialization event.

Every failure must revert the complete transaction.

15. LATER ADD-AND-LOCK FLOW

Before CPI, validate:

- canonical Config and operational authority;
- canonical Active Launch;
- official PUMP quote;
- canonical protocol authority;
- stored/current base profile;
- stored/current PUMP profile;
- canonical badges;
- canonical source ATAs;
- exact stored pool;
- exact stored position;
- exact position-NFT mint and account;
- NFT ownership;
- exact base and PUMP vaults;
- frozen pool identity/configuration;
- zero unlocked position liquidity;
- zero vested position liquidity;
- positive liquidity delta;
- raw base and PUMP maxima;
- tracked vault balances and existing surplus.

Snapshot:

- source raw balances;
- pool liquidity;
- pool permanent-lock liquidity;
- position unlocked liquidity;
- position vested liquidity;
- position permanent-lock liquidity;
- tracked vault values;
- vault surplus values.

Within one wrapper instruction:

1. CPI into Meteora `add_liquidity`.
2. Use native maximum base and PUMP thresholds.
3. Reload position and pool.
4. Prove pool liquidity increased by exactly liquidity_delta.
5. Prove the position received exactly liquidity_delta as unlocked liquidity.
6. Revalidate sensitive identities.
7. CPI into `permanent_lock_position` for exactly liquidity_delta.
8. Reload every affected account.
9. Measure actual base and PUMP source debits.
10. Enforce wrapper maxima.
11. Prove position permanent lock increased by exactly liquidity_delta.
12. Prove pool permanent lock increased by exactly liquidity_delta.
13. Prove unlocked and vested position liquidity are zero.
14. Prove pre-existing vault surplus is unchanged.
15. Checked-add actual debits and locked delta to Launch.
16. Emit the later-liquidity event.

Every failure must revert the complete transaction.

16. CURRENT DEPLOYED METEORA COMPATIBILITY

Maintain two separately identified Meteora program fixtures:

A. Reproducible source fixture

Build from the exact selected source commit with the reviewed production feature
set.

Record:

- exact source commit;
- build command;
- toolchain;
- size;
- SHA-256;
- IDL SHA-256.

B. Live deployed fixture

At the time of final closure:

1. Query the canonical Meteora program account at finalized commitment.
2. Derive and fetch its ProgramData account.
3. Record finalized slot.
4. Record ProgramData address.
5. Record upgrade authority.
6. Dump the deployed ELF bytes.
7. Record size and SHA-256.
8. Compare the live hash with the source-built fixture.
9. Preserve the live dump as an explicitly named pinned test fixture.
10. Record the relationship between the live interface and the pinned source/IDL.

Run the same seven broad tests against both fixtures using the same test source
and assertions.

The fixture switch must be a small deterministic test configuration mechanism,
such as two minimal Anchor configurations or one narrow verification script.

A difference in binary hash is acceptable only when:

- both fixture identities are recorded;
- exact deployed metadata is recorded;
- the complete behavioral suite passes against both;
- the instruction and account interface used by the wrapper remains verified.

Resolve any deployed-interface difference through exact source, IDL, binary, or
runtime evidence.

17. EXACTLY SEVEN BROAD BEHAVIORAL TESTS

Maintain exactly seven broad integration-test functions.

Each broad test may contain compact table-driven subcases. Keep one shared
resource-bounded harness.

Run the same seven against both the source-built and live-deployed Meteora
fixtures.

17.1 Broad Test 1 — official-PUMP initialization, prefunded accounts, and
permanent lock

Arrange:

- secure Config;
- operational authority;
- funded System-owned protocol authority;
- launched-token base mint;
- exact official-PUMP mint fixture as quote;
- canonical source ATAs;
- sufficient raw balances;
- canonical Meteora accounts;
- one-lamport prefunding of every deterministic downstream creation account.

Use a Token-2022 transfer-fee launched-token base where compatible so the case
also exercises:

- Token-2022 on both sides when PUMP is Token-2022;
- transfer-fee-inclusive base debit;
- exact PUMP quote-side profile.

Execute initialization.

Assert:

- official PUMP is token B;
- exact PUMP mint/profile is stored;
- canonical prefunded accounts initialize successfully;
- pool and position identities are exact;
- pool configuration is exact;
- actual base, PUMP, and rent debits are exact and within maxima;
- prefunding reduces actual rent debit appropriately;
- authority reserve remains;
- dead liquidity is handled correctly;
- every lockable unit is permanently locked;
- unlocked and vested liquidity are zero;
- one position exists;
- NFT identity and ownership are exact;
- Launch is Active;
- cumulative accounting is exact.

17.2 Broad Test 2 — PUMP identity, duplicate initialization, and canonical-pool
collision

Use compact subcases to prove:

- Launch registration accepts the official PUMP quote.
- A different quote mint is rejected.
- PUMP cannot occupy the launched-token/base role for a production Launch.
- Repeating pool initialization on an Active Launch fails with no mutation.
- A separately pre-existing canonical customizable pool for another
  launched-token/PUMP pair causes the wrapper initialization to fail with the
  specific collision result.
- The colliding Launch remains Uninitialized.
- All canonical snapshots remain unchanged after each failure.

Retain the pure unordered-PDA unit test.

17.3 Broad Test 3 — later add-and-lock with unsolicited vault surplus

Initialize a launched-token/PUMP pool.

Donate deterministic base and raw PUMP amounts directly into the two Meteora
vaults from unrelated token accounts.

Execute later add-and-lock.

Assert:

- same Launch, pool, position, NFT mint, and NFT account;
- exact source debits;
- pool liquidity delta exact;
- pool permanent-lock delta exact;
- position permanent-lock delta exact;
- zero unlocked liquidity;
- zero vested liquidity;
- one position;
- cumulative accounting exact;
- base surplus unchanged;
- PUMP surplus unchanged;
- vault deficit rejection is covered by a focused helper test.

17.4 Broad Test 4 — canonical substitution and badge-required launched token

Use:

- a badge-required Token-2022 launched-token base fixture;
- exact official PUMP as quote.

Table-drive representative substitutions:

- pool;
- position;
- position-NFT mint;
- position-NFT account;
- base source ATA;
- PUMP source ATA;
- base token program;
- PUMP token program;
- base vault;
- PUMP vault;
- required base badge;
- canonical PUMP badge address;
- PUMP quote mint;
- pool authority;
- event authority;
- Meteora program account where account constraints permit deterministic
  execution.

For each case:

- require failure;
- require meaningful logs;
- prove no successful canonical mutation;
- prove Launch remains Uninitialized;
- prove the canonical pool remains absent where expected.

Then execute the valid badge-required-base/PUMP initialization and prove
success with a fully locked position.

17.5 Broad Test 5 — atomic rollback

Cover both flows compactly.

Initialization rollback:

- use valid launched-token/PUMP accounts;
- allow the nested Meteora creation work to begin;
- force a deterministic post-CPI rent or final-postcondition failure;
- prove Launch, pool, position, NFT, sources, vaults, and authority return to
  their exact previous states.

Later-add rollback:

- initialize normally;
- request a valid liquidity delta with an insufficient native base or PUMP
  threshold;
- prove all Launch, pool, position, source, and vault state is unchanged;
- prove the original permanent lock remains exact.

17.6 Broad Test 6 — frozen Compounding behavior, real swap, and post-swap
add-and-lock

Initialize a launched-token/PUMP pool.

Read and assert:

- fixed 25-BPS fee;
- Compounding mode 2;
- 10,000 Compounding BPS;
- disabled dynamic fee;
- timestamp activation;
- no alpha vault;
- no ordinary pending LP-fee path.

Execute the smallest deterministic real Meteora swap supported by the fixture.

Calculate expected output and fee fields from the exact pinned semantics.

Assert:

- payer balance changes;
- vault balance changes;
- LP fee metric changes;
- protocol fee changes;
- pending position fees remain consistent with 100% compounding;
- vault tracked liabilities remain coherent;
- position remains fully locked.

Then execute a later add-and-lock after reserves, price, and protocol-fee fields
have changed.

Assert the exact new liquidity and permanent-lock deltas.

17.7 Broad Test 7 — permanently locked liquidity cannot be removed

Initialize a fully locked launched-token/PUMP position.

Construct the exact pinned Meteora removal path.

Reach the downstream authorized liquidity check through the smallest safe local
simulation mechanism.

Assert:

- removal of one locked liquidity unit fails under pinned semantics;
- pool is unchanged;
- position is unchanged;
- Launch is unchanged;
- sources are unchanged;
- vaults are unchanged;
- unlocked liquidity remains zero;
- permanent locked liquidity remains exact.

Document precisely that this is a downstream permanent-lock state proof.

18. FOCUSED UNIT AND SUPPORT TESTS

Add only focused tests for small deterministic invariants required by this
goal.

Required coverage includes:

- PUMP_MINT constant.
- Launch rejects a non-PUMP quote.
- Secure ProgramData/bootstrap-authority parsing.
- Config stores the explicit operational authority.
- Prefunded System-account eligibility.
- Populated, executable, and incorrectly owned account rejection.
- Vault tracked-liability calculation.
- Positive-surplus calculation.
- Vault deficit rejection.
- Surplus preservation.
- Checked surplus overflow/underflow.
- PUMP fixture decoding and integrity.
- PUMP token-program/profile classification.
- PUMP canonical badge derivation.
- Existing PDA, layout, fee, arithmetic, badge, authority, and state-transition
  unit coverage.

Keep broad behavioral coverage in the seven tests above.

19. COMPUTE, TRANSACTION SIZE, AND ACCOUNT HEADROOM

Measure rather than infer production headroom.

For each of these successful production-representative transactions, record:

- compute-unit limit requested;
- actual units consumed;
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

1. Production-profile official-PUMP initialization.
2. Prefunded-account official-PUMP initialization.
3. Badge-required launched-token/PUMP initialization.
4. Normal launched-token/PUMP add-and-lock.
5. Vault-surplus add-and-lock.
6. Post-swap add-and-lock.

Use the current explicit 1,400,000-unit request as the ceiling unless the pinned
runtime proves a different effective value.

Acceptance requires at least:

- 10% compute headroom for every required successful wrapper transaction;
- 5% serialized-size headroom under the effective pinned-runtime ceiling.

Where a scenario falls below either margin, optimize the narrow instruction,
account list, serialization, or validation path and rerun all affected tests.

Record exact metrics in STATUS.md and the final report.

20. REPRODUCIBLE VERIFICATION SCRIPT

Create one canonical verification entry point, for example:

scripts/verify-meteora.sh

It must:

1. Print exact tool versions.
2. Confirm the expected Git commit or print the current one.
3. Run formatting.
4. Run locked metadata resolution.
5. Run locked workspace check.
6. Run locked workspace build.
7. Run strict Clippy.
8. Run program unit tests.
9. Regenerate all deterministic synthetic fixtures.
10. Compare fixture bytes.
11. Verify official PUMP captured-data hash.
12. Verify exactly seven broad test functions.
13. Verify the v2.0 acceptance count.
14. Scan production/test source for behavior-affecting placeholders.
15. Run SBF build.
16. Run the focused secure-bootstrap proof.
17. Run the seven broad tests against the source-built Meteora fixture.
18. Reset the ledger/environment.
19. Run the same seven broad tests against the live-deployed Meteora fixture.
20. Generate compute and transaction metrics.
21. Verify every required headroom assertion.
22. Run Git diff checks.
23. Exit nonzero on any failed gate.

The script must work from a fresh clone after the exact pinned tools and
dependencies are installed.

Persistent logs may be written under one ignored log directory.

21. CLEAN-CLONE REPRODUCTION

After implementation is complete:

1. Commit all intended code, tests, fixtures, IDL, scripts, workflow, lockfile,
   and canonical documents.
2. Create a brand-new temporary clone from that exact commit.
3. Confirm no untracked file from the development checkout is present.
4. Install/select the frozen tools.
5. Run the canonical verification script.
6. Require exit status zero.
7. Record the temporary clone path, commit, commands, and summarized results.
8. Compare generated wrapper ELF and IDL hashes with the development checkout.
9. Confirm byte-identical artifacts for the same platform/toolchain.
10. Record any platform-specific deterministic difference with exact evidence.

The final passing commit must be the same commit referenced by all final
verification evidence.

22. MINIMAL CI

Add one GitHub Actions workflow dedicated to this module.

Use:

- one operating-system target;
- one frozen toolchain;
- one dependency graph;
- one canonical verification script;
- deterministic fixture files;
- one source-built fixture run;
- one pinned live-deployed fixture run.

The workflow must:

- start from a clean hosted runner;
- install/select Rust 1.93.0;
- install/select Anchor CLI 1.0.2;
- install/select Agave 3.1.10;
- verify downloaded tool checksums where official archives are used;
- run the canonical verification script;
- retain useful logs when a gate fails;
- report one unambiguous required status.

Cache downloads and Cargo artifacts only where cache restoration cannot
substitute for verification.

The final handoff must identify the workflow file, run ID, commit SHA, and green
result.

23. FINAL ADVERSARIAL REVIEW

After all implementation and tests pass, perform one separate review pass from
a clean checkout of the final commit.

The reviewer must begin from:

- this goal;
- SPEC.md;
- ACCEPTANCE.md;
- UPSTREAM.md;
- the complete final diff;
- the exact pinned Meteora source paths;
- the official PUMP snapshot.

The review must inspect, at minimum:

- Config initialization front-running;
- ProgramData and upgrade-authority validation;
- operational-authority storage;
- official PUMP constant enforcement;
- token A/token B orientation;
- Launch seed uniqueness;
- protocol-authority signer construction;
- position-mint signer construction;
- canonical source ATA validation;
- Meteora program validation;
- pool, position, NFT, vault, badge, authority, and event PDA derivation;
- prefunded-account behavior;
- account owner/data/executable checks;
- PUMP mint profile;
- Token-2022 extension parsing;
- disabled TransferHook handling;
- badge owner/discriminator/mint validation;
- transfer-fee-inclusive calculations;
- initial expected debit calculation;
- post-CPI actual debit calculation;
- rent debit and reserve protection;
- pool configuration encoding;
- dead-liquidity handling;
- initial lock transition;
- later add-and-lock transition;
- vault protocol-fee accounting;
- unsolicited vault surplus;
- vault deficit behavior;
- checked arithmetic;
- rollback;
- duplicate initialization;
- existing-pool collision behavior;
- state mutation ordering;
- event contents;
- account substitution;
- live Meteora upgradeability risk;
- client/deployment assumptions.

Record each finding with:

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
- every resolved finding tied to a test or deterministic proof;
- Low/informational findings recorded with their operational consequence.

Update STATUS.md after the review and rerun the complete verification script
after every review-driven code change.

24. DEPLOYMENT AND CANARY PACKAGE

Produce a precise release package that can be used for a controlled canary
without further contract edits.

Record:

- final wrapper program ID;
- final ELF hash;
- final IDL hash;
- exact PUMP mint constant;
- Config PDA;
- protocol-authority PDA;
- secure Config initialization accounts and arguments;
- requirement that bootstrap signer equal current program upgrade authority;
- intended operational authority;
- minimum authority reserve;
- required protocol-authority SOL funding;
- Launch PDA derivation;
- position-mint derivation;
- every Meteora PDA derivation;
- source ATA derivations;
- pool initialization arguments;
- later add-and-lock arguments;
- expected events;
- expected success postconditions;
- expected failure diagnostics;
- compute budget recommendation;
- transaction-size result;
- live Meteora snapshot slot and hash;
- official PUMP snapshot slot and hash.

Provide an exact canary sequence using:

- the final deployed wrapper;
- one disposable launched-token base mint;
- official PUMP as quote;
- trivial bounded token amounts;
- the final operational authority;
- the canonical protocol-authority source ATAs;
- the normal initialization instruction;
- one later add-and-lock instruction;
- state verification after each.

Validate this sequence completely on local Agave using:

- the live-deployed Meteora fixture;
- the exact PUMP fixture;
- the final wrapper ELF.

The package must be executable on a public cluster once a funded deployment
wallet, final operational authority, disposable base mint, and trivial PUMP
inventory are supplied.

25. FIXED WORK PHASES

Execute in this exact order.

Phase 0 — Fresh-clone inventory

- Create the fresh working repository from current public root
  `4121271b4ba86f4e915a90da885f06494288a905`, whose tree is byte-identical to
  the goal-authored but deleted `16870f…` root.
- Confirm branch, HEAD, status, tracked files, and remote.
- Import the five canonical documents as working context.
- Record the starting state.
- Reproduce the existing locked host checks.
- Update STATUS.md.

Exit condition:
The exact public baseline is understood and reproducible.

Phase 1 — Freeze v2.0 documents

- Update product definition to launched token / official PUMP.
- Add secure bootstrap, PUMP fixture, liveness, dual-binary, CI, metrics, review,
  and release criteria.
- Create the complete v2.0 acceptance checklist.
- Count and freeze the checklist.
- Reopen STATUS.md.

Exit condition:
Every required final behavior is defined before code changes.

Phase 2 — Capture production dependencies

- Capture finalized official PUMP mint and badge state.
- Capture finalized live Meteora program and ProgramData.
- Build/reconfirm source-built Meteora fixture.
- Record slots, sources, paths, sizes, hashes, authorities, and decoded state.
- Generate deterministic PUMP fixture material.

Exit condition:
Every production dependency used by the module has exact evidence.

Phase 3 — Secure bootstrap and PUMP specialization

- Implement ProgramData/upgrade-authority Config bootstrap.
- Store explicit operational authority.
- Add PUMP_MINT.
- Enforce PUMP at Launch, initialization, and later-add boundaries.
- Add focused unit/support tests.
- Update IDL and documents.

Exit condition:
Only a securely bootstrapped Config can authorize launched-token/PUMP
operations.

Phase 4 — Liveness hardening

- Implement prefunded deterministic-account support.
- Implement tracked-liability and preserved-surplus vault accounting.
- Add focused unit tests.
- Integrate the scenarios into Broad Tests 1 and 3.

Exit condition:
Lamport donations and token-vault donations cannot disable valid wrapper flows.

Phase 5 — Production-profile integration tests

- Revise all seven broad tests around official PUMP.
- Preserve badge-required launched-token coverage.
- Preserve transfer-fee coverage.
- Preserve rollback, real swap, post-swap add, and permanent-removal coverage.
- Add secure-bootstrap support test.
- Pass against source-built fixture.

Exit condition:
All final behaviors pass using the reproducible source fixture.

Phase 6 — Deployed-binary compatibility

- Switch to the live-deployed Meteora fixture.
- Reset the validator state.
- Run the same seven broad tests.
- Resolve exact interface or runtime differences using pinned evidence.
- Record results.

Exit condition:
The final wrapper behavior passes against both Meteora fixtures.

Phase 7 — Metrics and reproducibility

- Record CU and transaction-size metrics.
- Meet required headroom.
- Create canonical verification script.
- Run from the development checkout.
- Commit.
- Run from a fresh clone of that exact commit.

Exit condition:
The final commit is independently reproducible with measured production
headroom.

Phase 8 — CI

- Add the single workflow.
- Push the focused branch/commit.
- Run the workflow.
- Resolve deterministic CI failures.
- Record the final green run.

Exit condition:
GitHub reproduces the canonical verification for the final commit.

Phase 9 — Final adversarial review

- Conduct one isolated review pass.
- Resolve every Critical, High, and Medium finding.
- Add regression evidence.
- Rerun the entire script and CI when code changes.

Exit condition:
No unresolved material review finding remains.

Phase 10 — Freeze and release handoff

- Complete every ACCEPTANCE.md checkbox.
- Finalize STATUS.md.
- Generate final ELF and IDL hashes.
- Produce the deployment/canary package.
- Review the final Git diff and commit history.
- Tag or otherwise identify the frozen release candidate.

Exit condition:
The Meteora module requires no further contract changes before a controlled
deployment canary.

26. FAILURE HANDLING

For every failed command or test:

1. Record the exact command.
2. Record the exit status.
3. Preserve the relevant logs.
4. Classify the failure as:
   - repository implementation;
   - frozen dependency graph;
   - PUMP fixture;
   - source Meteora fixture;
   - live Meteora fixture;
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

When the exact PUMP account or live Meteora deployment disproves an assumption,
update UPSTREAM.md with the evidence and implement the smallest behavior that
preserves the frozen product requirements.

A genuine product blocker exists only when exact finalized PUMP state and the
currently deployed Meteora program cannot support a launched-token/PUMP
Compounding pool under the required canonical and atomic guarantees. Such a
conclusion requires:

- exact RPC evidence;
- exact binary/source/IDL evidence;
- a deterministic reproduction;
- a clear explanation of the unsupported condition.

27. FROZEN ACCEPTANCE CATEGORIES

ACCEPTANCE.md must contain explicit checkboxes for every item below.

27.1 Repository and durable memory

- Fresh clone uses public starting commit.
- Git history is based on the public root.
- AGENTS.md is v2.0 and current.
- SPEC.md is v2.0 and current.
- UPSTREAM.md is current.
- ACCEPTANCE.md is complete and counted.
- STATUS.md is current.
- Source hierarchy is recorded.
- Every final claim has evidence.

27.2 Toolchain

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

27.3 Official PUMP

- PUMP_MINT constant exact.
- Finalized mint capture recorded.
- Context slot recorded.
- Token program recorded.
- Raw data hash recorded.
- Decimals recorded.
- Authorities recorded.
- Extensions recorded.
- TransferHook state recorded where present.
- Canonical badge PDA recorded.
- Badge existence and contents recorded.
- Deterministic mint fixture passes integrity checks.
- Canonical PUMP source ATA fixture passes integrity checks.

27.4 Secure Config bootstrap

- Canonical executable program account validated.
- Canonical ProgramData validated.
- Loader ownership validated.
- Upgrade authority parsed.
- Bootstrap signer matched.
- Explicit operational authority stored.
- Unauthorized signer rejected.
- Wrong ProgramData rejected.
- Immutable-before-init state rejected.
- Duplicate Config initialization rejected.
- Successful bootstrap validator proof passes.

27.5 PUMP specialization

- Launch quote is fixed to PUMP.
- Base differs from PUMP.
- Pool token A is launched token.
- Pool token B is PUMP.
- PUMP token program validated.
- PUMP profile stored.
- PUMP profile revalidated.
- PUMP badge address validated.
- PUMP source ATA canonical.
- PUMP vault canonical.
- Wrong quote rejected.
- Wrong orientation rejected.
- IDL updated.

27.6 Protocol authority

- Canonical seeds.
- System-owned.
- Zero-data.
- Non-executable.
- Correct bump.
- Correct source-ATA authority.
- Correct pool creator.
- Correct NFT owner.
- Correct rent payer.
- Correct invoke_signed path.
- Rent maximum enforced.
- Reserve enforced.

27.7 Pool

- Canonical customizable PDA.
- Pre-existing pool collision detected.
- Correct mints.
- Correct A/B orientation.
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

27.8 Position and locking

- Canonical position-mint PDA.
- Position mint signs.
- Canonical position.
- Canonical NFT account.
- NFT account owned by protocol authority.
- Position belongs to pool.
- One position only.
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

27.9 Debits and accounting

- Initial expected base debit.
- Initial expected PUMP debit.
- Transfer-fee-inclusive handling.
- Initial base maximum.
- Initial PUMP maximum.
- Rent maximum.
- Later native base threshold.
- Later native PUMP threshold.
- Later wrapper base maximum.
- Later wrapper PUMP maximum.
- Checked subtraction.
- Checked cumulative addition.
- Underflow rejected.
- Overflow rejected.
- Actual values stored.
- Caller maxima never stored as actual values.
- Rollback after post-CPI failure.

27.10 Prefunded accounts

- Pool prefunding supported.
- Position prefunding supported.
- NFT-mint prefunding supported.
- NFT-account prefunding supported.
- Base-vault prefunding supported.
- PUMP-vault prefunding supported.
- Incorrect owner rejected.
- Populated data rejected.
- Executable account rejected.
- Actual reduced rent debit measured.

27.11 Vault surplus

- Tracked liabilities include protocol fees.
- Exact zero-surplus initialization.
- Positive base surplus accepted.
- Positive PUMP surplus accepted.
- Base surplus preserved.
- PUMP surplus preserved.
- Deficit rejected.
- Overflow/underflow rejected.
- Post-swap behavior remains coherent.

27.12 Tests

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
- PUMP fixture integrity passes.
- Source-fixture seven-test suite passes.
- Live-fixture seven-test suite passes.
- Tests are deterministic.
- One bounded harness.
- Fresh ledger handling is deterministic.

27.13 Metrics

- PUMP initialization CU recorded.
- Prefunded initialization CU recorded.
- Badge initialization CU recorded.
- Normal add CU recorded.
- Surplus add CU recorded.
- Post-swap add CU recorded.
- Every case has at least 10% CU headroom.
- Transaction sizes recorded.
- Every case has at least 5% size headroom.
- Account counts recorded.
- Signer/writable counts recorded.

27.14 Reproducibility and CI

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

27.15 Final review

- Separate review completed.
- Critical findings resolved.
- High findings resolved.
- Medium findings resolved.
- Resolutions have regression evidence.
- Low/informational findings recorded.
- Full verification rerun after review changes.

27.16 Release readiness

- Final commit identified.
- Final branch/tag identified.
- Final source/live Meteora hashes recorded.
- Final PUMP snapshot recorded.
- Deployment manifest complete.
- Secure Config bootstrap sequence complete.
- Canary sequence complete.
- Canary sequence passes locally against live Meteora fixture.
- STATUS.md reports zero incomplete criteria.
- Final diff contains only acceptance-mapped changes.
- Module is frozen.

28. DEFINITION OF DONE

Done means all of the following are simultaneously true:

1. The current public implementation has been advanced through one surgical
   Production Closure v2.0 pass.
2. The official PUMP mint is hard-enforced as token B for every Launch.
3. Its exact finalized mint profile and badge state are captured, decoded,
   hashed, documented, and exercised locally.
4. Config can only be bootstrapped by the wrapper program’s current upgrade
   authority, which explicitly selects the stored operational authority.
5. Arbitrary Config initialization is impossible.
6. One launched token creates one canonical launched-token/PUMP Meteora
   Compounding pool.
7. One canonical protocol-owned position is used.
8. Initial liquidity is deposited and permanently locked atomically.
9. Every later liquidity addition is deposited and permanently locked
   atomically.
10. Zero unlocked and zero vested position liquidity remain after every
    successful operation.
11. Deterministic account lamport donations cannot block initialization.
12. Meteora-vault token donations cannot block later liquidity additions.
13. Vault deficits remain rejected.
14. Actual source and rent debits remain bounded and measured.
15. All canonical identities, programs, profiles, badges, PDAs, vaults,
    ownership relations, fee settings, and lock transitions are verified.
16. The exact seven broad tests pass against the reproducible source-built
    Meteora fixture.
17. The same seven broad tests pass against a fresh pinned snapshot of the
    deployed Meteora program.
18. Focused unit/support tests pass.
19. PUMP and synthetic fixture regeneration is byte-exact.
20. Every required transaction retains the frozen compute and size headroom.
21. The canonical verification script passes.
22. The same script passes in a fresh clone of the final commit.
23. The single CI workflow is green on that commit.
24. The final isolated adversarial review has no unresolved Critical, High, or
    Medium findings.
25. Every v2.0 acceptance checkbox is supported by implementation, deterministic
    evidence, and a STATUS.md entry.
26. The final deployment and canary package is complete.
27. The final module requires no further Meteora contract edits before a
    controlled public-cluster canary.

At completion, provide one final report containing:

1. Final verdict.
2. Final commit and branch/tag.
3. Exact files changed.
4. Exact official PUMP mint profile.
5. Exact PUMP snapshot slot and hashes.
6. Exact source-built Meteora fixture provenance and hash.
7. Exact live-deployed Meteora fixture slot, ProgramData, authority, and hash.
8. Final Config bootstrap model.
9. Final account and PDA model.
10. Final instruction interfaces.
11. Final pool settings.
12. Final liveness invariants.
13. Final debit and permanent-lock invariants.
14. Exact seven broad tests and their results against both fixtures.
15. Unit/support-test results.
16. Compute, size, and account-count metrics.
17. Clean-clone verification command and result.
18. CI workflow run and result.
19. Security-review findings and resolutions.
20. Final ELF and IDL hashes.
21. Deployment and canary prerequisites.
22. Acceptance count confirming every item is checked.

Continue until this exact definition is satisfied, then freeze the Meteora
module.
