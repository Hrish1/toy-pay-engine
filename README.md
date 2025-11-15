# Toy Payments Engine

A simple payment processing engine that reads transactions from CSV, updates client accounts, handles disputes and chargebacks, and outputs the final account state.

## Build Instructions

### Prerequisites

- **Rust**: Version 1.70 or later
  - Install from [https://rustup.rs/](https://rustup.rs/)
  - Verify installation: `rustc --version` and `cargo --version`

### Building

#### Development Build
```bash
cargo build
```
This creates a debug binary at `target/debug/toy-pay-engine` with debug symbols for development and testing.

#### Release Build
```bash
cargo build --release
```
This creates an optimized release binary at `target/release/toy-pay-engine` for production use.

#### Running Directly
```bash
# With debug build
cargo run -- transactions.csv > accounts.csv

# With release build
cargo run --release -- transactions.csv > accounts.csv
```

### Dependencies

The project uses the following Rust crates (specified in `Cargo.toml`):
- `csv`: For robust CSV serialization/deserialization
- `serde`: For data serialization framework

Run `cargo build` to automatically download and compile all dependencies.

## Usage

```bash
cargo run -- transactions.csv > accounts.csv
```

The input CSV should have columns: `type`, `client`, `tx`, `amount`

The output CSV will contain: `client`, `available`, `held`, `total`, `locked`

## Design & Implementation

### Architecture

The implementation is organized around the `ToyPayEngine` struct which maintains:
- **`accounts`**: HashMap of client accounts tracking available, held, and locked status
- **`transactions`**: HashMap of all transactions with their dispute status

This design allows O(1) lookup for transaction and account operations.

### Precision Handling

Financial calculations use a custom `Decimal` type that stores values as `i64` in units of 0.0001 (10,000 per dollar). This provides:
- Exact precision up to 4 decimal places (as specified)
- No floating-point rounding errors
- Safe overflow handling via `saturating_add` and `saturating_sub`

Example: $1.5 is stored as 15000 (15000 / 10000 = 1.5)

### Transaction Processing

1. **Deposit**: Increases client's available funds and total
2. **Withdrawal**: Decreases available and total (only if sufficient funds exist)
3. **Dispute**: 
   - Holds the full disputed transaction amount
   - Moves funds from available to held
   - Note: Available can go negative if held amount exceeds available (edge case handling)
4. **Resolve**: Releases held funds back to available (only if transaction is disputed)
5. **Chargeback**: 
   - Removes held funds from total
   - Permanently locks the account

### Error Handling & Edge Cases

1. **Missing Transactions**: Disputes/resolves/chargebacks on non-existent transaction IDs are silently ignored
2. **Wrong Client**: Operations by wrong client ID are ignored
3. **Already Disputed**: Duplicate disputes on same transaction are ignored
4. **Not Disputed**: Resolves/chargebacks on non-disputed transactions are ignored
5. **Insufficient Funds**: Failed withdrawals are silently ignored
6. **Invalid Amounts**: Records with unparseable amounts are skipped
7. **Locked Accounts**: Currently, operations on locked accounts succeed (spec doesn't prohibit this after lock)

### Correctness & Safety

**Type System**:
- Uses Rust's type system to prevent unsafe operations
- Borrow checker prevents race conditions and double-borrows
- Enum `DisputeStatus` ensures valid state transitions

**Testing**:
- `test_transactions.csv`: Basic deposit/withdrawal scenario
- `test_disputes.csv`: Full lifecycle with dispute/resolve/chargeback

Run tests:
```bash
cargo run -- test_transactions.csv
cargo run -- test_disputes.csv
```

### Efficiency

**Memory**: O(C + T) where C = number of clients, T = number of transactions
- Suitable for large datasets (u32 transaction IDs can support 4 billion transactions)

**Time**: O(T + C log C) where T = transaction processing time, C log C = sorting clients
- Single pass through CSV
- Streaming CSV reading (not loading entire file into memory)
- Sorting clients only for output (deterministic ordering)

**Scalability**:
- Can handle concurrent TCP streams by instantiating separate `ToyPayEngine` per stream
- Minimal memory footprint per engine
- No global state to manage

### CSV Handling

- Uses `csv` crate for robust CSV parsing
- Handles whitespace correctly (trim on amounts)
- Deserializer handles optional amount field for disputes/resolves/chargebacks
- Output precision: 4 decimal places as specified

## Assumptions Made

1. **Transaction Chronology**: Transactions in file are chronologically ordered
2. **Client/Transaction IDs**: Valid u16 for clients, u32 for transactions
3. **Precision**: Up to 4 decimal places, no more
4. **Locked Accounts**: No transactions post-chargeback attempted (spec doesn't define this)
5. **Silent Failures**: Invalid operations silently fail rather than error (per spec "ignore it")

## Dependencies

- `csv`: For CSV serialization/deserialization
- `serde`: For data serialization framework

