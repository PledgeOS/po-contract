#![no_std]
//! # PawnLoan â€” collateralized pawn-loan escrow on Stellar
//!
//! PawnLoan is a peer-to-peer lending protocol implemented as a Soroban smart
//! contract. A borrower locks a token as **collateral** and requests a loan of
//! another token. A lender funds the request; the principal is transferred to
//! the borrower and the collateral stays escrowed in the contract. The borrower
//! repays principal + fixed interest before the due time to reclaim the
//! collateral, otherwise the lender may liquidate and seize it.
//!
//! Every value transfer is a real on-chain SEP-41 token movement performed by
//! the contract, so the escrow is trustless: neither party custodies the other's
//! assets at any point.
//!
//! ## Lifecycle
//!
//! ```text
//!  request_loan â”€â–¶ Pending â”€fund_loanâ”€â–¶ Funded â”€repayâ”€â–¶ Repaid
//!                     â”‚                    â”‚
//!                  cancel             liquidate (after due_time)
//!                     â–¼                    â–¼
//!                 Cancelled            Defaulted
//! ```

mod error;
mod metadata;
mod storage;
mod types;
mod token_client;

#[cfg(test)]
mod test;

pub use error::Error;
pub use metadata::{CONTRACT_NAME, CONTRACT_VERSION};
pub use types::{AcceptedLoanTermsSnapshot, CollateralRef, Config, DataKey, Loan, LoanPartyRole, LoanStatus, LoanTerms};
pub use token_client::{AssetTokenClient, is_supported_asset, set_supported_asset};

use soroban_sdk::{contract, contractimpl, token, Address, BytesN, Env, Vec};

/// Interest rates above 100% (10 000 bps) are rejected as almost certainly a
/// mistake. This is a sanity bound, not a usury policy.
const MAX_INTEREST_BPS: u32 = 10_000;

#[contract]
pub struct PawnLoanContract;

#[contractimpl]
impl PawnLoanContract {
    /// Contract name (for off-chain indexers/UIs).
    pub fn contract_name(env: Env) -> soroban_sdk::String {
        soroban_sdk::String::from_str(&env, CONTRACT_NAME)
    }

    /// Contract version (monotonic; bump on breaking storage/ABI changes).
    pub fn contract_version(_env: Env) -> u32 {
        CONTRACT_VERSION
    }

    /// Initialize the contract with an administrator. Callable exactly once.
    ///
    /// The supplied `admin` must authorize this call so initialization cannot be
    /// front-run by an arbitrary account.
    pub fn initialize(env: Env, admin: Address) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(Error::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::LoanCount, &0u64);
        Ok(())
    }

    /// Rotate the administrator. Only the current admin may authorize this.
    pub fn set_admin(env: Env, current_admin: Address, new_admin: Address) -> Result<(), Error> {
        let stored: Address = env
    fn require_admin(env: &Env, caller: &Address) -> Result<(), Error> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NotInitialized)?;
        caller.require_auth();
        if admin != *caller {
            return Err(Error::Unauthorized);
        }
        Ok(())
    }

    /// Add or remove an operator from the allowlist.
    /// Only the admin may call this.
    pub fn set_operator(env: Env, admin: Address, operator: Address, allowed: bool) -> Result<(), Error> {
        Self::require_admin(&env, &admin)?;
        let key = DataKey::Operator(operator.clone());
        if allowed {
            env.storage().instance().set(&key, &true);
        } else {
            env.storage().instance().remove(&key);
        }
        env.events().publish((soroban_sdk::symbol_short!("operator"), operator), allowed);
        Ok(())
    }

    /// Returns whether an address is currently allowlisted as an operator.
    pub fn is_operator(env: Env, operator: Address) -> bool {
        env.storage().instance().get(&DataKey::Operator(operator)).unwrap_or(false)
    /// Returns the current administrator if the contract is initialized.
    pub fn admin(env: Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Admin)
    }

    /// Create a loan request. The borrower must authorize the call and have
    /// approved the contract to move `collateral_amount` of `collateral_token`,
    /// which is escrowed immediately.
    ///
    /// Returns the new loan id.
    // Each parameter is a distinct on-chain loan term; grouping them into a
    // struct would only obscure the contract ABI the frontend calls against.
    #[allow(clippy::too_many_arguments)]
    pub fn request_loan(
        env: Env,
        borrower: Address,
        collateral_token: Address,
        collateral_amount: i128,
        loan_token: Address,
        principal: i128,
        interest_rate_bps: u32,
        duration: u64,
    ) -> Result<u64, Error> {
        let collateral_ref = BytesN::from_array(&env, &[0u8; 32]);
        Self::request_loan_with_collateral_ref(
        Self::request_loan_with_terms(
            env,
            borrower,
            collateral_token,
            collateral_amount,
            collateral_ref,
            loan_token,
            principal,
            interest_rate_bps,
            duration,
        )
    }

    /// Create a loan request with an opaque off-chain collateral reference.
    /// The reference must not contain PII or custody details.
    #[allow(clippy::too_many_arguments)]
    pub fn request_loan_with_collateral_ref(
            loan_token,
            principal,
            interest_rate_bps,
            0,
            duration,
            0,
        )
    }

    /// Create a loan request with explicit terms including fee and grace period.
    /// Returns the new loan id.
    #[allow(clippy::too_many_arguments)]
    pub fn request_loan_with_terms(
        env: Env,
        borrower: Address,
        collateral_token: Address,
        collateral_amount: i128,
        collateral_ref: CollateralRef,
        loan_token: Address,
        principal: i128,
        interest_rate_bps: u32,
        duration: u64,
        loan_token: Address,
        principal: i128,
        interest_rate_bps: u32,
        fee_amount: i128,
        duration: u64,
        grace_period: u64,
    ) -> Result<u64, Error> {
        borrower.require_auth();

        if collateral_amount <= 0 || principal <= 0 {
            return Err(Error::InvalidAmount);
        }
        if fee_amount < 0 || fee_amount > principal {
            return Err(Error::InvalidAmount);
        }
        if duration == 0 {
            return Err(Error::InvalidDuration);
        }
        if duration > 365 * 24 * 60 * 60 {
            return Err(Error::InvalidDuration);
        }
        if grace_period > 30 * 24 * 60 * 60 {
            return Err(Error::InvalidDuration);
        }
        if interest_rate_bps > MAX_INTEREST_BPS {
            return Err(Error::InvalidInterestRate);
        }

        if env.storage().instance().get::<_, Address>(&DataKey::Admin).is_none() {
            return Err(Error::NotInitialized);
        }

        // Explicit authorization/creation rules for loan agreement creation.
        // Borrower is the only party allowed to create the request and must
        // authorize it (enforced above). The contract also rejects ambiguous
        // agreements where collateral and loan asset are the same token.
        if collateral_token == loan_token {
            return Err(Error::InvalidAmount);
        }
        if duration > 365 * 24 * 60 * 60 {
            return Err(Error::InvalidDuration);
        if !storage::has_admin(&env) {
            return Err(Error::NotInitialized);
        }

        // Strict asset validation: both assets must be explicitly supported.
        Self::require_supported_asset(&env, &collateral_token)?;
        Self::require_supported_asset(&env, &loan_token)?;
        if collateral_token == loan_token {
            return Err(Error::UnsupportedAsset);
        }

        // Escrow the collateral into the contract.
        let collateral = token::Client::new(&env, &collateral_token);
        collateral.transfer(
            &borrower,
            &env.current_contract_address(),
            &collateral_amount,
        );

        let id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::LoanCount)
            .unwrap_or(0);
        let next = id.checked_add(1).ok_or(Error::InvalidAmount)?;
        if env.storage().persistent().has(&DataKey::Loan(next)) {
            return Err(Error::InvalidState);
        }
        let next = storage::next_loan_id(&env);

        let loan = Loan {
            id: next,
            borrower: borrower.clone(),
            lender: None,
            collateral_token,
            collateral_amount,
            collateral_ref,
            loan_token,
            principal,
            interest_rate_bps,
            fee_amount,
            duration,
            grace_period,
            start_time: 0,
            due_time: 0,
            status: LoanStatus::Pending,
        };

        storage::save_loan(&env, &loan);
        storage::set_loan_count(&env, next);

        env.events().publish(
            (soroban_sdk::symbol_short!("requested"), next),
            (borrower, principal),
        );
        Ok(next)
    }

    /// Fund a pending loan. The lender authorizes the call and must have
    /// approved the contract to move `principal` of the loan token, which is
    /// transferred straight to the borrower. The loan becomes `Funded` and the
    /// repayment clock starts.
    pub fn fund_loan(env: Env, lender: Address, loan_id: u64) -> Result<(), Error> {
        lender.require_auth();

        let mut loan = Self::load_loan(&env, loan_id)?;
        if !loan.status.can_transition_to(LoanStatus::Funded) {
            return Err(Error::LoanNotPending);
        }
        if loan.borrower == lender {
            return Err(Error::SelfFunding);
        }

        // Principal flows lender -> borrower.
        let loan_token = token::Client::new(&env, &loan.loan_token);
        loan_token.transfer(&lender, &loan.borrower, &loan.principal);

        let now = env.ledger().timestamp();
        loan.lender = Some(lender.clone());
        loan.start_time = now;
        loan.due_time = now + loan.duration + loan.grace_period;
        loan.status = LoanStatus::Funded;

        // Capture an immutable snapshot of the accepted terms at funding.
        // Funding is the on-chain acceptance point (lender commits principal).
        let snapshot = AcceptedLoanTermsSnapshot {
            loan_id,
            borrower: loan.borrower.clone(),
            lender: lender.clone(),
            collateral_token: loan.collateral_token.clone(),
            collateral_amount: loan.collateral_amount,
            collateral_ref: loan.collateral_ref.clone(),
            loan_token: loan.loan_token.clone(),
            principal: loan.principal,
            interest_rate_bps: loan.interest_rate_bps,
            fee_amount: loan.fee_amount,
            duration: loan.duration,
            grace_period: loan.grace_period,
            accepted_at: now,
            maturity_time: now + loan.duration,
            due_time: loan.due_time,
        };
        if !storage::save_accepted_terms_snapshot(&env, &snapshot) {
            return Err(Error::InvalidState);
        }

        Self::save_loan(&env, &loan);

        env.events().publish(
            (soroban_sdk::symbol_short!("terms"), loan_id),
            (snapshot.accepted_at, snapshot.due_time),
        );
        env.events().publish(
            (soroban_sdk::symbol_short!("funded"), loan_id),
            (lender, loan.due_time),
        );
        Ok(())
    }

    /// Repay a funded loan. The borrower authorizes the call and must have
    /// approved the contract to move principal + interest of the loan token,
    /// which is sent to the lender. The escrowed collateral is returned to the
    /// borrower and the loan becomes `Repaid`.
    ///
    /// Repayment is allowed even slightly after the due time as long as the
    /// lender has not already liquidated â€” this favors the borrower on honest
    /// timing races.
    pub fn repay(env: Env, loan_id: u64) -> Result<(), Error> {
        let mut loan = Self::load_loan(&env, loan_id)?;
        if !loan.status.can_transition_to(LoanStatus::Repaid) {
            return Err(Error::LoanNotFunded);
        }
        loan.borrower.require_auth();

        let lender = loan.lender.clone().ok_or(Error::LoanNotFunded)?;
        let total_due = Self::amount_due(&loan);

        // Borrower repays principal + interest to the lender.
        let loan_token = token::Client::new(&env, &loan.loan_token);
        loan_token.transfer(&loan.borrower, &lender, &total_due);

        // Contract releases collateral back to the borrower.
        let collateral = token::Client::new(&env, &loan.collateral_token);
        collateral.transfer(
            &env.current_contract_address(),
            &loan.borrower,
            &loan.collateral_amount,
        );

        loan.status = LoanStatus::Repaid;
        Self::save_loan(&env, &loan);

        env.events().publish(
            (soroban_sdk::symbol_short!("repaid"), loan_id),
            (loan.borrower.clone(), total_due),
        );
        Ok(())
    }

    /// Liquidate a funded loan whose due time has passed. The lender authorizes
    /// the call and receives the escrowed collateral. The loan becomes
    /// `Defaulted`.
    pub fn liquidate(env: Env, loan_id: u64) -> Result<(), Error> {
        let mut loan = Self::load_loan(&env, loan_id)?;
        if !loan.status.can_transition_to(LoanStatus::Defaulted) {
            return Err(Error::LoanNotFunded);
        }
        let lender = loan.lender.clone().ok_or(Error::LoanNotFunded)?;
        lender.require_auth();

        if env.ledger().timestamp() < loan.due_time {
            return Err(Error::NotDueYet);
        }

        // Defaulted collateral flows to the lender.
        let collateral = token::Client::new(&env, &loan.collateral_token);
        collateral.transfer(
            &env.current_contract_address(),
            &lender,
            &loan.collateral_amount,
        );

        loan.status = LoanStatus::Defaulted;
        Self::save_loan(&env, &loan);

        env.events().publish(
            (soroban_sdk::symbol_short!("liquidatd"), loan_id),
            (lender, loan.collateral_amount),
        );
        Ok(())
    }

    /// Cancel a pending (unfunded) loan request. Only the borrower may cancel,
    /// and the escrowed collateral is returned. The loan becomes `Cancelled`.
    pub fn cancel(env: Env, loan_id: u64) -> Result<(), Error> {
        let mut loan = Self::load_loan(&env, loan_id)?;
        if !loan.status.can_transition_to(LoanStatus::Cancelled) {
            return Err(Error::LoanNotPending);
        }
        loan.borrower.require_auth();

        let collateral = token::Client::new(&env, &loan.collateral_token);
        collateral.transfer(
            &env.current_contract_address(),
            &loan.borrower,
            &loan.collateral_amount,
        );

        loan.status = LoanStatus::Cancelled;
        Self::save_loan(&env, &loan);

        env.events().publish(
            (soroban_sdk::symbol_short!("cancelled"), loan_id),
            loan.borrower.clone(),
        );
        Ok(())
    }

    // ----- asset configuration -----

    /// Configure whether a token is supported for lending/collateral.
    /// Admin-only. Rejects zero/invalid-like addresses by requiring auth and
    /// explicit boolean; address validity is enforced by the Soroban host type.
    pub fn set_supported_asset(
        env: Env,
        admin: Address,
        token: Address,
        supported: bool,
    ) -> Result<(), Error> {
        admin.require_auth();
        let stored_admin = storage::get_admin(&env).ok_or(Error::NotInitialized)?;
        if stored_admin != admin {
            return Err(Error::Unauthorized);
        }
        let key = crate::types::DataKey::SupportedAsset(token.clone());
        env.storage().instance().set(&key, &supported);
        env.events().publish(
            (soroban_sdk::symbol_short!("assetcfg"), token),
            supported,
        );
        Ok(())
    }

    /// Returns whether a token is supported. Defaults to false when unset.
    pub fn is_supported_asset(env: Env, token: Address) -> bool {
        let key = crate::types::DataKey::SupportedAsset(token);
        env.storage().instance().get(&key).unwrap_or(false)
    }

    fn require_supported_asset(env: &Env, token: &Address) -> Result<(), Error> {
        if !Self::is_supported_asset(env.clone(), token.clone()) {
            return Err(Error::InvalidAmount);
        }
        Ok(())
    }

    // ----- asset configuration -----

    /// Configure whether a token is supported for lending/collateral.
    /// Admin-only.
    pub fn set_supported_asset(
        env: Env,
        admin: Address,
        token: Address,
        supported: bool,
    ) -> Result<(), Error> {
        Self::require_admin(&env, &admin)?;
        crate::token_client::set_supported_asset(&env, &token, supported);
        env.events().publish(
            (soroban_sdk::symbol_short!("assetcfg"), token),
            supported,
        );
        Ok(())
    }

    /// Returns whether a token is supported. Defaults to false when unset.
    pub fn is_supported_asset(env: Env, token: Address) -> bool {
        crate::token_client::is_supported_asset(&env, &token)
    }

    fn require_supported_asset(env: &Env, token: &Address) -> Result<(), Error> {
        if !crate::token_client::is_supported_asset(env, token) {
            return Err(Error::UnsupportedAsset);
        }
        Ok(())
    }

    // ----- read-only views -----

    /// Fetch a single loan by id.
    pub fn get_loan(env: Env, loan_id: u64) -> Result<Loan, Error> {
        Self::load_loan(&env, loan_id)
    }

    /// Total number of loans ever created (also the highest loan id).
    pub fn loan_count(env: Env) -> u64 {
        storage::get_loan_count(&env)
    }

    /// Total amount currently owed on a funded loan (principal + interest).
    /// Returns `InvalidAmount`-free view of the fixed repayment.
    pub fn amount_owed(env: Env, loan_id: u64) -> Result<i128, Error> {
        let loan = Self::load_loan(&env, loan_id)?;
        Ok(Self::amount_due(&loan))
    }

    /// Return every loan belonging to `borrower`.
    pub fn loans_of_borrower(env: Env, borrower: Address) -> Vec<Loan> {
        let count = Self::loan_count(env.clone());
        let mut out = Vec::new(&env);
        for id in 1..=count {
            if let Ok(loan) = Self::load_loan(&env, id) {
                if loan.borrower == borrower {
                    out.push_back(loan);
                }
            }
        }
        out
    }

    /// Return the opaque collateral reference for a loan.
    pub fn collateral_ref(env: Env, loan_id: u64) -> Result<CollateralRef, Error> {
        Ok(Self::load_loan(&env, loan_id)?.collateral_ref)
    }

    /// The contract administrator.
    pub fn admin(env: Env) -> Result<Address, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NotInitialized)
    }

    /// Return the role of `address` for the given loan.
    pub fn role_of(env: Env, loan_id: u64, address: Address) -> Result<LoanPartyRole, Error> {
        let loan = Self::load_loan(&env, loan_id)?;
        if loan.borrower == address {
            return Ok(LoanPartyRole::Customer);
        }
        if let Some(lender) = loan.lender {
            if lender == address {
                return Ok(LoanPartyRole::Operator);
            }
        }
        Ok(LoanPartyRole::None)
    }

    /// Customer (borrower) address for a loan.
    pub fn customer_of(env: Env, loan_id: u64) -> Result<Address, Error> {
        Ok(Self::load_loan(&env, loan_id)?.borrower)
    }

    /// Operator (lender) address for a loan, if funded.
    pub fn operator_of(env: Env, loan_id: u64) -> Result<Option<Address>, Error> {
        Ok(Self::load_loan(&env, loan_id)?.lender)
    }

    // ----- internal helpers -----

    /// Fixed interest is `principal * rate_bps / 10_000`, computed with i128 to
    /// avoid overflow on realistic amounts. Fees are added explicitly.
    fn amount_due(loan: &Loan) -> i128 {
        let interest = loan
            .principal
            .saturating_mul(loan.interest_rate_bps as i128)
            / 10_000;
        loan.principal + interest + loan.fee_amount
    }

    /// Return the explicit terms recorded for a loan.
    pub fn loan_terms(env: Env, loan_id: u64) -> Result<LoanTerms, Error> {
        let loan = Self::load_loan(&env, loan_id)?;
        Ok(LoanTerms {
            principal: loan.principal,
            loan_token: loan.loan_token,
            interest_rate_bps: loan.interest_rate_bps,
            fee_amount: loan.fee_amount,
            duration: loan.duration,
            grace_period: loan.grace_period,
            maturity_time: if loan.start_time == 0 { 0 } else { loan.start_time + loan.duration },
        })
    }

    /// Return the immutable accepted-terms snapshot for a loan, if funded.
    /// This snapshot is written once at acceptance (funding) and never mutated.
    pub fn accepted_terms(env: Env, loan_id: u64) -> Result<AcceptedLoanTermsSnapshot, Error> {
        Self::load_loan(&env, loan_id)?; // ensure loan exists
        storage::load_accepted_terms_snapshot(&env, loan_id).ok_or(Error::LoanNotFunded)
    }

    fn save_loan(env: &Env, loan: &Loan) {
        storage::save_loan(env, loan);
    }

    fn load_loan(env: &Env, loan_id: u64) -> Result<Loan, Error> {
        storage::load_loan(env, loan_id).ok_or(Error::LoanNotFound)
    }
}
