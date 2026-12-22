# PledgeOS

> **Open-source collateral-backed lending infrastructure built on Stellar.**

PledgeOS is an open-source platform for managing pawn operations and collateral-backed loans with transparent, programmable agreements. It connects customers and pawn operators through collateral appraisal, custody, loan offers, funding, repayment, settlement, and collateral release.

The project combines familiar pawn-business operations with Stellar and Soroban smart contracts. Sensitive customer information, physical collateral, custody records, and appraisal evidence remain in controlled off-chain systems. Stellar is used for agreed loan state, payment settlement, maturity-related transitions, and an auditable contract-event history.

## The Goal

Make collateral-backed lending easier to operate, easier to audit, and more transparent for customers and pawn operators—without putting private customer data or physical-collateral records on a public blockchain.

## What is PledgeOS?

Traditional pawn transactions can rely on paper agreements, manual status tracking, and fragmented payment records. PledgeOS aims to provide a consistent digital workflow.

```text
Customer                         Pawn Operator
   |                                    |
   |---- presents collateral ---------->|
   |                                    |
   |<--- appraisal and loan offer ------|
   |                                    |
   |---- accepts agreement ------------>|
   |                                    |
   |<====== loan funding/payment =======|
   |                                    |
   |---- repays according to terms ---->|
   |                                    |
   |<--- collateral release ------------|
```

PledgeOS separates operational records from blockchain-enforced financial state:

```text
                 PledgeOS Application
                          |
          +---------------+---------------+
          |                               |
     Off-chain systems                Stellar network
          |                               |
  Customer/KYC records              Soroban contracts
  Appraisal and evidence             Loan lifecycle state
  Physical custody records           Payment settlement
  Operator workflows                 Contract events
  Private documents                  Public audit trail
```

## Core Features

- Customer onboarding and configurable identity-verification workflows.
- Off-chain collateral records, descriptions, condition reports, photos, appraisals, and custody status.
- Loan offers with principal, fees, repayment terms, maturity, and offer expiry.
- Programmable agreements represented by Soroban contract state.
- Stellar asset funding and repayment.
- Repayment schedules, outstanding balances, due dates, and settlement tracking.
- Maturity, grace-period, and default workflows based on explicit agreed terms.
- Collateral release coordination after confirmed settlement and operational checks.
- Customer and operator dashboards with role-based access.
- Traceable on-chain events linked to off-chain operational records.

## Architecture

```text
pledgeos/
├── frontend/       # Next.js customer and operator application
├── backend/        # NestJS API and business workflows
├── contracts/      # Rust / Soroban smart contracts
├── docs/           # Architecture, API, and operations documentation
├── .github/        # CI workflows and contribution templates
├── docker-compose.yml
└── README.md
```

### Frontend
Next.js, React, TypeScript, Tailwind CSS, and Stellar wallet integration.

### Backend
NestJS, TypeScript, PostgreSQL, Prisma, Stellar SDK, and Stellar RPC.

### Smart Contracts
Rust, Soroban SDK, Stellar network, contract tests, and testnet deployment tooling.

## Loan Lifecycle

```text
Customer onboarding
        |
Collateral registered and appraised
        |
Operator creates loan offer
        |
Customer reviews and accepts terms
        |
Loan agreement is recorded
        |
Loan is funded
        |
Repayments are made and tracked
        |
   +----+----------------------+
   |                           |
Fully repaid                 Maturity passed
   |                           |
Settlement confirmed       Default workflow
   |                           |
Collateral released        Contractual resolution
   |                           |
   +------------+--------------+
                |
           Audit history
```

The legal and operational meaning of default, fees, grace periods, redemption windows, and collateral disposition must be defined by the deployment's jurisdiction and business rules. Smart contracts should enforce only reviewed, explicitly agreed rules.

## Privacy and Trust Boundaries

- Physical collateral is not placed on-chain.
- Identity documents, KYC data, personal information, appraisal photos, and private evidence remain off-chain.
- On-chain records use opaque identifiers, not personal data.
- The contract is authoritative for the state transitions and payments it controls; the backend coordinates workflows but cannot bypass contract authorization.
- Wallet signatures and contract authorization are required for relevant financial actions.
- No server-side component should collect or store wallet secret keys.
- Compliance checks and physical custody remain operational responsibilities; a smart contract cannot verify an item's physical presence or appraisal.
- Disputes and exceptions require documented human procedures. Automated systems must not silently decide ownership or seize collateral.

## Getting Started

### Prerequisites
- Node.js LTS and pnpm
- Rust and Cargo
- Stellar CLI and a Stellar testnet wallet
- PostgreSQL
- Docker and Docker Compose

### Clone and install

```bash
git clone https://github.com/<your-org>/pledgeos.git
cd pledgeos
pnpm install
docker compose up -d
pnpm dev
```

### Build and test contracts

```bash
cd contracts
stellar contract build
cargo test
```

Use each package's `.env.example` to configure local services. Never commit real credentials, wallet secret keys, production API keys, or private customer data.

## Development Principles

1. Keep personal and collateral information off-chain.
2. Make loan terms explicit before customer acceptance.
3. Keep contract authorization independent of backend trust.
4. Design for recoverable failures and idempotent payment workflows.
5. Emit clear contract events for indexing and auditability.
6. Test repayment, maturity, default, settlement, and release edge cases.
7. Treat compliance and physical custody as first-class operational workflows.

## Project Status

**Early Development — Testnet-first.** Production use requires security, legal, compliance, and operational custody reviews, plus jurisdiction-specific configuration.

## Roadmap

- [ ] Foundation: monorepo, development environment, database, authentication, and contract scaffolding.
- [ ] Pawn workflow MVP: customer/operator profiles, collateral records, appraisal, and loan offers.
- [ ] On-chain lifecycle: agreement acceptance, funding, repayment, maturity, and settlement.
- [ ] Operations and compliance: KYC workflow integration, custody tracking, role controls, and audit reports.
- [ ] Hardening: contract security review, integration tests, monitoring, and testnet pilot.
- [ ] Expansion: multi-operator support, configurable policies, and additional Stellar assets.

## Contributing

Contributions are welcome. Open an issue before large changes, include tests for behavior changes, and document changes to loan lifecycle or contract authorization rules.

## Disclaimer

PledgeOS is software infrastructure, not legal, financial, lending, custody, or compliance advice. Pawn and collateral-backed lending are regulated differently across jurisdictions. Operators are responsible for determining applicable requirements and obtaining appropriate reviews before use.

## License

To be determined.


## Package Scope

Implement the on-chain loan agreement and payment state machine: authorization, accepted terms, funding, partial and full repayment, maturity, grace periods, default status, settlement, and carefully constrained refund or pause paths. Contracts cannot inspect physical collateral, verify custody, or store KYC and private evidence; those remain off-chain.

## Technology

**Rust, Soroban SDK, Stellar CLI, Stellar testnet, token interfaces, contract tests, and optimized Wasm builds.**

## Prerequisites

- Git
- Node.js LTS and pnpm (for application packages)
- Rust and Cargo (for Soroban contracts)
- Stellar CLI and access to Stellar testnet
- PostgreSQL and Docker for local application development
- A testnet wallet and test assets

## Local Development

1. Clone the PledgeOS monorepo.
2. Install workspace dependencies with `pnpm install`.
3. Start local services with `docker compose up -d`.
4. Copy the relevant `.env.example` and configure local-only values.
5. Run the package development command.
6. Use Stellar testnet for wallet and contract integration.
7. Never use production credentials or real customer data in local development.

## Development Rules

- Keep KYC data, identity documents, collateral images, appraisal evidence, and physical custody details off-chain.
- Do not store wallet secret keys in the frontend, backend, logs, or database.
- Contract authorization must remain independent of backend trust.
- The backend coordinates workflows and indexes events; it must not fabricate confirmed chain state.
- Define fees, grace periods, default, redemption, and collateral-disposition rules explicitly and obtain jurisdiction-specific review.
- Physical custody and collateral condition must be verified operationally, not assumed by a smart contract.
- Use idempotency, audit logs, and tests for every financial workflow.

## Definition of Done

- All tasks are completed or explicitly deferred with a documented reason.
- Linting, type-checking, unit tests, and integration tests pass.
- Financial and lifecycle edge cases have automated coverage.
- No sensitive customer or collateral information is written on-chain.
- Stellar testnet end-to-end flow has been exercised.
- Setup, configuration, security boundaries, and operational procedures are documented.