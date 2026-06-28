#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Symbol, Vec};

/// On-chain record for a single tournament prize pool.
///
/// The contract keeps one `PoolData` per `pool_id`. The organizer seeds the
/// pool with an initial `total_prize`, sponsors may add to it, and once the
/// organizer declares the winners and their tier splits, each winner can
/// claim their share exactly once.
#[contracttype]
pub struct PoolData {
    /// Address that opened the pool and is allowed to declare winners.
    pub organizer: Address,
    /// Current total prize amount (organizer seed + sponsor contributions).
    pub total_prize: u64,
    /// True while the pool still accepts sponsor contributions.
    pub open: bool,
    /// True once the organizer has declared the winners and tier splits.
    pub declared: bool,
    /// Ordered list of winner addresses. `winners[i]` gets `tier_bps[i]` bps.
    pub winners: Vec<Address>,
    /// Tier split per winner, in basis points. Must sum to exactly 10000.
    pub tier_bps: Vec<u64>,
    /// Per-winner flag tracking whether they have already claimed.
    pub claimed: Map<Address, bool>,
    /// Number of sponsor contributions received so far.
    pub sponsor_count: u32,
}

/// `prize_payout` — a tournament prize pool manager for the gaming domain.
///
/// Workflow:
/// 1. An organizer calls `open_pool` to seed a prize pool.
/// 2. Anyone may call `add_sponsor` to top up the pool until winners are set.
/// 3. The organizer calls `declare_winners` with the list of winners and a
///    basis-point split per winner (must total 10000 bps = 100%).
/// 4. Each winner calls `claim_prize` once to receive their share.
///
/// This contract is distinct from a dividend pool: rewards here go to
/// competition winners, not equity holders.
#[contract]
pub struct PrizePayout;

#[contractimpl]
impl PrizePayout {
    /// Open a new prize pool identified by `pool_id`.
    ///
    /// `organizer` is recorded as the pool owner and the only address that
    /// can later declare winners. `total_prize` is the organizer's seed
    /// contribution. Reverts if a pool with the same id already exists.
    pub fn open_pool(env: Env, organizer: Address, pool_id: Symbol, total_prize: u64) {
        organizer.require_auth();

        if env.storage().instance().has(&pool_id) {
            panic!("prize_payout: pool already exists");
        }

        let pool = PoolData {
            organizer: organizer.clone(),
            total_prize,
            open: true,
            declared: false,
            winners: Vec::new(&env),
            tier_bps: Vec::new(&env),
            claimed: Map::new(&env),
            sponsor_count: 0,
        };
        env.storage().instance().set(&pool_id, &pool);
    }

    /// Add `amount` to the prize pool on behalf of `sponsor`.
    ///
    /// Sponsors must authorize the call themselves. The pool must be open
    /// and winners must not yet be declared. `amount` must be strictly
    /// positive. Each successful call increments the sponsor counter.
    pub fn add_sponsor(env: Env, sponsor: Address, pool_id: Symbol, amount: u64) {
        sponsor.require_auth();

        if amount == 0 {
            panic!("prize_payout: sponsor amount must be positive");
        }

        let mut pool: PoolData = env
            .storage()
            .instance()
            .get(&pool_id)
            .expect("prize_payout: pool not found");

        if !pool.open {
            panic!("prize_payout: pool is closed");
        }
        if pool.declared {
            panic!("prize_payout: winners already declared");
        }

        pool.total_prize = pool.total_prize.checked_add(amount).expect("prize_payout: overflow");
        pool.sponsor_count = pool
            .sponsor_count
            .checked_add(1)
            .expect("prize_payout: sponsor count overflow");
        env.storage().instance().set(&pool_id, &pool);
    }

    /// Declare the winners and the basis-point split for the prize pool.
    ///
    /// Only the organizer may call this. The lengths of `winners` and
    /// `tier_bps` must match and the basis points must sum to exactly
    /// 10000 (i.e. 100.00%). Declaring winners closes the pool to further
    /// sponsor contributions and locks the tier table.
    pub fn declare_winners(
        env: Env,
        organizer: Address,
        pool_id: Symbol,
        winners: Vec<Address>,
        tier_bps: Vec<u64>,
    ) {
        organizer.require_auth();

        if winners.is_empty() {
            panic!("prize_payout: winners list cannot be empty");
        }
        if winners.len() != tier_bps.len() {
            panic!("prize_payout: winners and tier_bps length mismatch");
        }

        let mut total_bps: u64 = 0;
        let len = tier_bps.len();
        let mut i: u32 = 0;
        while i < len {
            let bps = tier_bps.get(i).unwrap();
            if bps == 0 {
                panic!("prize_payout: tier bps must be greater than zero");
            }
            total_bps = total_bps.checked_add(bps).expect("prize_payout: bps overflow");
            i = i.checked_add(1).unwrap();
        }
        if total_bps != 10000 {
            panic!("prize_payout: tier_bps must sum to 10000");
        }

        let mut pool: PoolData = env
            .storage()
            .instance()
            .get(&pool_id)
            .expect("prize_payout: pool not found");

        if pool.organizer != organizer {
            panic!("prize_payout: only the organizer can declare winners");
        }
        if pool.declared {
            panic!("prize_payout: winners already declared");
        }

        pool.winners = winners;
        pool.tier_bps = tier_bps;
        pool.declared = true;
        pool.open = false;
        env.storage().instance().set(&pool_id, &pool);
    }

    /// Claim the caller's share of the prize pool.
    ///
    /// The caller must authorize the call. They must be a declared winner
    /// of the pool and must not have claimed already. The share is
    /// `total_prize * tier_bps[i] / 10000`. Returns the amount claimed.
    pub fn claim_prize(env: Env, winner: Address, pool_id: Symbol) -> u64 {
        winner.require_auth();

        let mut pool: PoolData = env
            .storage()
            .instance()
            .get(&pool_id)
            .expect("prize_payout: pool not found");

        if !pool.declared {
            panic!("prize_payout: winners have not been declared");
        }
        if pool.claimed.get(winner.clone()).unwrap_or(false) {
            panic!("prize_payout: already claimed");
        }

        let len = pool.winners.len();
        let mut share: u64 = 0;
        let mut found = false;
        let mut i: u32 = 0;
        while i < len {
            if pool.winners.get(i).unwrap() == winner {
                let bps = pool.tier_bps.get(i).unwrap();
                share = (pool.total_prize * bps) / 10000;
                found = true;
                break;
            }
            i = i.checked_add(1).unwrap();
        }
        if !found {
            panic!("prize_payout: address is not a winner");
        }

        pool.claimed.set(winner.clone(), true);
        env.storage().instance().set(&pool_id, &pool);
        share
    }

    /// Return the current total prize amount for the given pool.
    ///
    /// View-only helper. Reverts if the pool does not exist.
    pub fn pool_size(env: Env, pool_id: Symbol) -> u64 {
        let pool: PoolData = env
            .storage()
            .instance()
            .get(&pool_id)
            .expect("prize_payout: pool not found");
        pool.total_prize
    }

    /// Return whether a given address has already claimed their prize.
    pub fn has_claimed(env: Env, winner: Address, pool_id: Symbol) -> bool {
        let pool: PoolData = env
            .storage()
            .instance()
            .get(&pool_id)
            .expect("prize_payout: pool not found");
        pool.claimed.get(winner).unwrap_or(false)
    }
}
