use soroban_sdk::{contracttype, Address, BytesN};

/// Lifecycle state of a pawn loan.
///
/// ```text
///  Pending ──fund──▶ Funded ──repay────▶ Repaid
///     │                 │
///   cancel          liquidate (after due)
///     ▼                 ▼
///  Cancelled        Defaulted
/// ```
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoanStatus {
    /// Collateral is escrowed and the loan is waiting for a lender.
    Pending,
    /// A lender has funded the loan; principal was sent to the borrower.
    Funded,
    /// The borrower repaid principal + interest and reclaimed collateral.
    Repaid,
    /// The loan passed its due time unpaid; the lender seized collateral.
    Defaulted,
    /// The borrower cancelled the request before it was funded.
    Cancelled,
}

impl LoanStatus {
    /// Returns true when `next` is an allowed transition from `self`.
    pub fn can_transition_to(self, next: LoanStatus) -> bool {
        matches!(
            (self, next),
            (LoanStatus::Pending, LoanStatus::Funded)
                | (LoanStatus::Pending, LoanStatus::Cancelled)
                | (LoanStatus::Funded, LoanStatus::Repaid)
                | (LoanStatus::Funded, LoanStatus::Defaulted)
        )
    }

    /// Returns true when the loan is no longer mutable.
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            LoanStatus::Repaid | LoanStatus::Defaulted | LoanStatus::Cancelled
        )
    }
}

/// Opaque off-chain collateral reference (e.g. hash/identifier).
/// No private collateral data is stored on-chain.
pub type CollateralRef = BytesN<32>;

/// Explicit on-chain loan terms agreed at request time.
/// Monetary fields use the smallest unit of the referenced token.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanTerms {
    /// Principal amount to lend/repay base (token smallest unit).
    pub principal: i128,
    /// Loan asset token contract (SEP-41).
    pub loan_token: Address,
    /// Fixed interest in basis points (1% = 100 bps).
    pub interest_rate_bps: u32,
    /// Fixed fee amount in loan token units (0 when none).
    pub fee_amount: i128,
    /// Loan duration in seconds from funding time.
    pub duration: u64,
    /// Grace period in seconds after maturity before liquidation is allowed.
    pub grace_period: u64,
    /// Maturity timestamp (set at funding; 0 while pending).
    pub maturity_time: u64,
}

/// Immutable snapshot of the loan terms captured at acceptance (funding).
/// Once written it is never mutated, providing an auditable record of the
/// exact terms both parties agreed to on-chain.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AcceptedLoanTermsSnapshot {
    /// Loan identifier this snapshot belongs to.
    pub loan_id: u64,
    /// Borrower who accepted the terms.
    pub borrower: Address,
    /// Lender who funded/accepted the terms.
    pub lender: Address,
    /// Collateral token escrowed.
    pub collateral_token: Address,
    /// Collateral amount escrowed.
    pub collateral_amount: i128,
    /// Opaque off-chain collateral reference.
    pub collateral_ref: CollateralRef,
    /// Loan asset token.
    pub loan_token: Address,
    /// Principal amount.
    pub principal: i128,
    /// Fixed interest in basis points (1% = 100 bps).
    pub interest_rate_bps: u32,
    /// Fixed fee amount in loan token units.
    pub fee_amount: i128,
    /// Loan duration in seconds from acceptance.
    pub duration: u64,
    /// Grace period in seconds after maturity before liquidation.
    pub grace_period: u64,
    /// Ledger timestamp when terms were accepted.
    pub accepted_at: u64,
    /// Maturity timestamp derived from accepted terms.
    pub maturity_time: u64,
    /// Due timestamp (maturity + grace) derived from accepted terms.
    pub due_time: u64,
}

/// Role of an address in relation to a specific loan.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoanPartyRole {
    /// The pawn operator/lender who funds the loan.
    Operator,
    /// The customer/borrower who pledges collateral.
    Customer,
    /// Address is not a party to the loan.
    None,
}

/// Global contract configuration stored in instance storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    /// Protocol fee in basis points (optional operational setting).
    pub protocol_fee_bps: u32,
    /// Maximum allowed loan duration in seconds.
    pub max_duration: u64,
    /// Whether operator allowlist enforcement is enabled.
    pub operator_allowlist_enabled: bool,
}

/// A single pawn loan. Collateral is held by the contract while the loan is
/// `Pending` or `Funded`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Loan {
    /// Monotonic loan identifier.
    pub id: u64,
    /// Account that pledged collateral and receives the principal.
    pub borrower: Address,
    /// Account that funded the principal. `None` until funded.
    pub lender: Option<Address>,
    /// Token (SEP-41) used as collateral.
    pub collateral_token: Address,
    /// Amount of collateral held in escrow.
    pub collateral_amount: i128,
    /// Opaque reference to off-chain collateral record (no PII/custody details).
    pub collateral_ref: CollateralRef,
    /// Token (SEP-41) the loan is denominated in.
    pub loan_token: Address,
    /// Principal owed to the lender.
    pub principal: i128,
    /// Fixed interest rate in basis points (1% = 100 bps).
    pub interest_rate_bps: u32,
    /// Fixed fee amount in loan token units.
    pub fee_amount: i128,
    /// Loan term in seconds, applied from the funding time.
    pub duration: u64,
    /// Grace period in seconds after maturity before liquidation.
    pub grace_period: u64,
    /// Ledger timestamp when the loan was funded (0 while pending).
    pub start_time: u64,
    /// Ledger timestamp after which the loan may be liquidated (0 while pending).
    pub due_time: u64,
    /// Current lifecycle state.
    pub status: LoanStatus,
}

/// Storage schema version for persisted loan records.
pub const LOAN_RECORD_VERSION: u32 = 1;

/// Versioned persisted loan record for safe forward-compatible decoding.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanRecord {
    pub version: u32,
    pub loan: Loan,
}


/// Keys for contract storage.
///
/// # Storage layout
/// - `Admin` (`instance`): contract administrator address. Set once by `initialize`.
/// - `LoanCount` (`instance`): monotonically increasing counter; also the latest loan id.
/// - `Loan(id)` (`persistent`): `Loan` record for loan `id`; TTL is bumped on read/write.
/// - `Config` (`instance`): protocol configuration.
/// - `SupportedAsset(address)` (`instance`): supported-asset flag.
/// - `Operator(address)` (`instance`): operator allowlist flag.
/// - `AcceptedTerms(loan_id)` (`persistent`): immutable accepted-terms snapshot for loan `id`.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Administrator address (instance storage).
    Admin,
    /// Running loan counter (instance storage).
    LoanCount,
    /// A loan keyed by id (persistent storage).
    Loan(u64),
    /// Global contract configuration (instance storage).
    Config,
    /// Supported-asset flag keyed by token address (instance storage).
    SupportedAsset(Address),
    /// Operator allowlist flag keyed by operator address (instance storage).
    Operator(Address),
    /// Immutable accepted-terms snapshot keyed by loan id (persistent storage).
    AcceptedTerms(u64),
}
