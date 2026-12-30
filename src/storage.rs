use soroban_sdk::{Address, Env};

use crate::types::{Config, DataKey, Loan, LoanRecord, LOAN_RECORD_VERSION};

/// Persistent loan entries live ~30 days between accesses before they can be
/// evicted; each state transition bumps the TTL.
pub const LOAN_BUMP_AMOUNT: u32 = 518_400; // ~30 days of ledgers at 5s
pub const LOAN_LIFETIME_THRESHOLD: u32 = 518_400 - 17_280; // bump when < ~29 days left

pub fn bump_loan_ttl(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, LOAN_LIFETIME_THRESHOLD, LOAN_BUMP_AMOUNT);
}

pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
}

pub fn get_admin(env: &Env) -> Option<Address> {
    env.storage().instance().get(&DataKey::Admin)
}

pub fn has_admin(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Admin)
}

pub fn set_loan_count(env: &Env, count: u64) {
    env.storage().instance().set(&DataKey::LoanCount, &count);
}

pub fn get_loan_count(env: &Env) -> u64 {
    env.storage().instance().get(&DataKey::LoanCount).unwrap_or(0)
}

pub fn next_loan_id(env: &Env) -> u64 {
    get_loan_count(env).saturating_add(1)
}

pub fn set_config(env: &Env, config: &Config) {
    env.storage().instance().set(&DataKey::Config, config);
}

pub fn get_config(env: &Env) -> Option<Config> {
    env.storage().instance().get(&DataKey::Config)
}

pub fn save_loan(env: &Env, loan: &Loan) {
    let key = DataKey::Loan(loan.id);
    let record = LoanRecord {
        version: LOAN_RECORD_VERSION,
        loan: loan.clone(),
    };
    env.storage().persistent().set(&key, &record);
    bump_loan_ttl(env, &key);
}

pub fn load_loan(env: &Env, id: u64) -> Option<Loan> {
    let key = DataKey::Loan(id);
    let record = env.storage().persistent().get::<_, LoanRecord>(&key)?;
    if record.version != LOAN_RECORD_VERSION {
        return None;
    }
    bump_loan_ttl(env, &key);
    Some(record.loan)
}

pub fn has_loan(env: &Env, id: u64) -> bool {
    env.storage().persistent().has(&DataKey::Loan(id))
}
