use soroban_sdk::Env;

use crate::types::DataKey;

/// Persistent loan entries live ~30 days between accesses before they can be
/// evicted; each state transition bumps the TTL.
pub const LOAN_BUMP_AMOUNT: u32 = 518_400; // ~30 days of ledgers at 5s
pub const LOAN_LIFETIME_THRESHOLD: u32 = 518_400 - 17_280; // bump when < ~29 days left

pub fn bump_loan_ttl(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, LOAN_LIFETIME_THRESHOLD, LOAN_BUMP_AMOUNT);
}
