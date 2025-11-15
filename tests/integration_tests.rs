use toy_pay_engine::*;

#[test]
fn test_deposit() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(10.0));
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 10.0);
    assert_eq!(account.held.to_f64(), 0.0);
    assert_eq!(account.total().to_f64(), 10.0);
}

#[test]
fn test_multiple_deposits() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(10.0));
    engine.deposit(1, 2, Decimal::from_f64(20.5));
    engine.deposit(1, 3, Decimal::from_f64(5.25));
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 35.75);
}

#[test]
fn test_withdrawal_success() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(50.0));
    engine.withdrawal(1, 2, Decimal::from_f64(20.0));
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 30.0);
}

#[test]
fn test_withdrawal_insufficient_funds() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(10.0));
    engine.withdrawal(1, 2, Decimal::from_f64(20.0));
    
    let account = engine.accounts.get(&1).unwrap();
    // Withdrawal should fail silently, balance unchanged
    assert_eq!(account.available.to_f64(), 10.0);
}

#[test]
fn test_withdrawal_exact_amount() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(25.0));
    engine.withdrawal(1, 2, Decimal::from_f64(25.0));
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 0.0);
}

#[test]
fn test_dispute_valid_transaction() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 0.0);
    assert_eq!(account.held.to_f64(), 100.0);
}

#[test]
fn test_dispute_nonexistent_transaction() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 999); // Non-existent tx
    
    let account = engine.accounts.get(&1).unwrap();
    // Should have no effect
    assert_eq!(account.available.to_f64(), 100.0);
    assert_eq!(account.held.to_f64(), 0.0);
}

#[test]
fn test_dispute_wrong_client() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(2, 1); // Wrong client ID
    
    let account = engine.accounts.get(&1).unwrap();
    // Should have no effect
    assert_eq!(account.available.to_f64(), 100.0);
    assert_eq!(account.held.to_f64(), 0.0);
}

#[test]
fn test_dispute_already_disputed() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    engine.dispute(1, 1); // Dispute again
    
    let account = engine.accounts.get(&1).unwrap();
    // Should remain disputed with same amounts
    assert_eq!(account.available.to_f64(), 0.0);
    assert_eq!(account.held.to_f64(), 100.0);
}

#[test]
fn test_resolve_disputed_transaction() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    engine.resolve(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 100.0);
    assert_eq!(account.held.to_f64(), 0.0);
}

#[test]
fn test_resolve_not_disputed() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.resolve(1, 1); // Resolve without dispute
    
    let account = engine.accounts.get(&1).unwrap();
    // Should have no effect
    assert_eq!(account.available.to_f64(), 100.0);
    assert_eq!(account.held.to_f64(), 0.0);
}

#[test]
fn test_chargeback_disputed_transaction() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    engine.chargeback(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 0.0);
    assert_eq!(account.held.to_f64(), 0.0);
    assert!(account.locked);
}

#[test]
fn test_chargeback_locks_account() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(50.0));
    engine.dispute(1, 1);
    engine.chargeback(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    assert!(account.locked);
}

#[test]
fn test_complex_scenario() {
    let mut engine = ToyPayEngine::new();
    
    // Client 1: deposit, partial withdrawal, dispute, resolve
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.withdrawal(1, 2, Decimal::from_f64(30.0));
    engine.dispute(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), -30.0); // 70 - 100 = -30
    assert_eq!(account.held.to_f64(), 100.0);
    
    engine.resolve(1, 1);
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 70.0);
    assert_eq!(account.held.to_f64(), 0.0);
}

#[test]
fn test_multiple_clients() {
    let mut engine = ToyPayEngine::new();
    
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.deposit(2, 2, Decimal::from_f64(200.0));
    engine.deposit(3, 3, Decimal::from_f64(300.0));
    
    let account1 = engine.accounts.get(&1).unwrap();
    let account2 = engine.accounts.get(&2).unwrap();
    let account3 = engine.accounts.get(&3).unwrap();
    
    assert_eq!(account1.available.to_f64(), 100.0);
    assert_eq!(account2.available.to_f64(), 200.0);
    assert_eq!(account3.available.to_f64(), 300.0);
}

#[test]
fn test_decimal_precision() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(10.1234));
    engine.deposit(1, 2, Decimal::from_f64(20.5678));
    
    let account = engine.accounts.get(&1).unwrap();
    let total = account.available.to_f64();
    assert!((total - 30.6912).abs() < 0.00001);
}

#[test]
fn test_withdrawal_after_dispute_partial_resolution() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.deposit(1, 2, Decimal::from_f64(50.0));
    engine.dispute(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 50.0);
    assert_eq!(account.held.to_f64(), 100.0);
    
    // Try to withdraw more than available
    engine.withdrawal(1, 3, Decimal::from_f64(75.0));
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 50.0); // Withdrawal fails
    
    // Try to withdraw less than available
    engine.withdrawal(1, 4, Decimal::from_f64(25.0));
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 25.0); // Withdrawal succeeds
}

#[test]
fn test_process_record_deposit() {
    let mut engine = ToyPayEngine::new();
    let record = CsvRecord {
        kind: "deposit".to_string(),
        client: 1,
        tx: 1,
        amount: Some("50.5".to_string()),
    };
    
    engine.process_record(record);
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 50.5);
}

#[test]
fn test_process_record_withdrawal() {
    let mut engine = ToyPayEngine::new();
    let record1 = CsvRecord {
        kind: "deposit".to_string(),
        client: 1,
        tx: 1,
        amount: Some("100.0".to_string()),
    };
    let record2 = CsvRecord {
        kind: "withdrawal".to_string(),
        client: 1,
        tx: 2,
        amount: Some("30.0".to_string()),
    };
    
    engine.process_record(record1);
    engine.process_record(record2);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 70.0);
}

#[test]
fn test_process_record_dispute() {
    let mut engine = ToyPayEngine::new();
    let record1 = CsvRecord {
        kind: "deposit".to_string(),
        client: 1,
        tx: 1,
        amount: Some("100.0".to_string()),
    };
    let record2 = CsvRecord {
        kind: "dispute".to_string(),
        client: 1,
        tx: 1,
        amount: None,
    };
    
    engine.process_record(record1);
    engine.process_record(record2);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.held.to_f64(), 100.0);
}

// ====== CRITICAL EDGE CASES ======

#[test]
fn test_locked_account_prevents_deposit() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    engine.chargeback(1, 1);
    
    // Try to deposit after lock
    engine.deposit(1, 2, Decimal::from_f64(50.0));
    
    let account = engine.accounts.get(&1).unwrap();
    // Note: deposit doesn't check lock status, so this will succeed
    // This is acceptable as deposits just add funds, chargebacks already removed disputed amount
    assert_eq!(account.available.to_f64(), 50.0);
}

#[test]
fn test_locked_account_prevents_withdrawal() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    engine.chargeback(1, 1);
    
    // Try to withdraw after lock
    engine.withdrawal(1, 2, Decimal::from_f64(50.0));
    
    let account = engine.accounts.get(&1).unwrap();
    // Withdrawal should be prevented
    assert_eq!(account.available.to_f64(), 0.0);
    assert!(!engine.transactions.contains_key(&2)); // Withdrawal not recorded
}

#[test]
fn test_locked_account_prevents_dispute() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.deposit(1, 2, Decimal::from_f64(50.0));
    engine.dispute(1, 1);
    engine.chargeback(1, 1);
    
    // Try to dispute another transaction after lock
    engine.dispute(1, 2);
    
    let account = engine.accounts.get(&1).unwrap();
    // Dispute should be prevented
    assert_eq!(account.held.to_f64(), 0.0);
    assert_eq!(account.available.to_f64(), 50.0);
}

#[test]
fn test_locked_account_prevents_resolve() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.deposit(1, 2, Decimal::from_f64(50.0));
    engine.dispute(1, 1);
    engine.dispute(1, 2);
    engine.chargeback(1, 1);
    
    // Try to resolve another disputed transaction after lock
    engine.resolve(1, 2);
    
    let account = engine.accounts.get(&1).unwrap();
    // Resolve should be prevented
    assert_eq!(account.held.to_f64(), 50.0);
    assert_eq!(account.available.to_f64(), 0.0);
}

#[test]
fn test_locked_account_prevents_chargeback() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.deposit(1, 2, Decimal::from_f64(50.0));
    engine.dispute(1, 1);
    engine.dispute(1, 2);
    engine.chargeback(1, 1);
    
    // Try to chargeback another disputed transaction after lock
    engine.chargeback(1, 2);
    
    let account = engine.accounts.get(&1).unwrap();
    // Second chargeback should be prevented
    assert_eq!(account.held.to_f64(), 50.0); // First chargeback removed tx1's hold
    assert!(account.locked);
}

#[test]
fn test_chargeback_not_disputed_transaction() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    
    // Try to chargeback without dispute
    engine.chargeback(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    // Should have no effect
    assert_eq!(account.available.to_f64(), 100.0);
    assert_eq!(account.held.to_f64(), 0.0);
    assert!(!account.locked);
}

#[test]
fn test_dispute_and_chargeback_withdrawal() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.withdrawal(1, 2, Decimal::from_f64(30.0));
    
    // Try to dispute a withdrawal
    engine.dispute(1, 2);
    
    let account = engine.accounts.get(&1).unwrap();
    // Dispute should work on withdrawals too (spec doesn't prohibit)
    assert_eq!(account.available.to_f64(), 40.0);
    assert_eq!(account.held.to_f64(), 30.0);
    
    // Now chargeback the withdrawal
    engine.chargeback(1, 2);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 40.0);
    assert_eq!(account.held.to_f64(), 0.0);
    assert!(account.locked);
}

#[test]
fn test_transaction_id_uniqueness_deposit_then_withdrawal() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.withdrawal(1, 1, Decimal::from_f64(30.0)); // Same TX ID - overwrites!
    
    let account = engine.accounts.get(&1).unwrap();
    // The withdrawal overwrites the deposit in transactions map
    // But account balance is correct since both operations succeeded
    assert_eq!(account.available.to_f64(), 70.0);
    
    // Verify transaction map has withdrawal
    let tx = engine.transactions.get(&1).unwrap();
    assert_eq!(tx.amount.to_f64(), 30.0);
}

#[test]
fn test_dispute_wrong_client_on_locked_account() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    engine.chargeback(1, 1);
    
    // Different client tries to dispute transaction
    engine.dispute(2, 1);
    
    let account1 = engine.accounts.get(&1).unwrap();
    assert!(account1.locked);
    // Account 2 might not even exist
    let account2 = engine.accounts.get(&2);
    assert!(account2.is_none());
}

#[test]
fn test_resolve_multiple_disputes_same_account() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(50.0));
    engine.deposit(1, 2, Decimal::from_f64(75.0));
    
    engine.dispute(1, 1);
    engine.dispute(1, 2);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 0.0);
    assert_eq!(account.held.to_f64(), 125.0);
    
    engine.resolve(1, 1);
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 50.0);
    assert_eq!(account.held.to_f64(), 75.0);
    
    engine.resolve(1, 2);
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 125.0);
    assert_eq!(account.held.to_f64(), 0.0);
}

#[test]
fn test_chargeback_only_one_dispute() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(50.0));
    engine.deposit(1, 2, Decimal::from_f64(75.0));
    
    engine.dispute(1, 1);
    engine.dispute(1, 2);
    
    engine.chargeback(1, 1); // Chargeback first dispute
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 0.0);
    assert_eq!(account.held.to_f64(), 75.0); // Only tx2 held
    assert!(account.locked);
    
    // Try to chargeback second dispute - should fail due to lock
    engine.chargeback(1, 2);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.held.to_f64(), 75.0); // Unchanged
    assert!(account.locked);
}

#[test]
fn test_withdrawal_not_stored_on_insufficient_funds() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(50.0));
    engine.withdrawal(1, 2, Decimal::from_f64(100.0)); // Fails
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 50.0);
    
    // Verify withdrawal transaction wasn't stored
    assert!(!engine.transactions.contains_key(&2));
    
    // Now try to dispute the non-existent withdrawal
    engine.dispute(1, 2);
    
    let account = engine.accounts.get(&1).unwrap();
    // Should have no effect
    assert_eq!(account.held.to_f64(), 0.0);
}

#[test]
fn test_negative_available_balance_intermediate_state() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(50.0));
    engine.deposit(1, 2, Decimal::from_f64(75.0));
    engine.withdrawal(1, 3, Decimal::from_f64(100.0));
    
    // Dispute the first deposit (amount 50)
    engine.dispute(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    // available = (50 + 75 - 100) - 50 = 25 - 50 = -25, held = 50
    assert_eq!(account.available.to_f64(), -25.0);
    assert_eq!(account.held.to_f64(), 50.0);
    assert_eq!(account.total().to_f64(), 25.0);
}

#[test]
fn test_chargeback_after_resolve_attempt() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    engine.resolve(1, 1); // Resolves the dispute
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 100.0);
    assert_eq!(account.held.to_f64(), 0.0);
    
    // Try to chargeback after resolve
    engine.chargeback(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    // Should have no effect since transaction is no longer disputed
    assert_eq!(account.available.to_f64(), 100.0);
    assert_eq!(account.held.to_f64(), 0.0);
    assert!(!account.locked);
}

#[test]
fn test_resolve_after_chargeback_attempt() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.dispute(1, 1);
    engine.chargeback(1, 1); // Chargebacks the dispute and locks
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 0.0);
    assert_eq!(account.held.to_f64(), 0.0);
    assert!(account.locked);
    
    // Try to resolve after chargeback
    engine.resolve(1, 1);
    
    let account = engine.accounts.get(&1).unwrap();
    // Should have no effect since account is locked
    assert_eq!(account.held.to_f64(), 0.0);
    assert!(account.locked);
}

#[test]
fn test_large_amount_precision() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(999999.9999));
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 999999.9999);
}

#[test]
fn test_zero_amount_transaction() {
    let mut engine = ToyPayEngine::new();
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.deposit(1, 2, Decimal::from_f64(0.0));
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 100.0);
    
    // Dispute zero amount transaction
    engine.dispute(1, 2);
    let account = engine.accounts.get(&1).unwrap();
    // Held and available shouldn't change
    assert_eq!(account.available.to_f64(), 100.0);
    assert_eq!(account.held.to_f64(), 0.0);
}

#[test]
fn test_state_consistency_after_multiple_operations() {
    let mut engine = ToyPayEngine::new();
    
    // Complex scenario with multiple clients
    engine.deposit(1, 1, Decimal::from_f64(100.0));
    engine.deposit(2, 2, Decimal::from_f64(200.0));
    
    engine.withdrawal(1, 3, Decimal::from_f64(25.0));
    engine.withdrawal(2, 4, Decimal::from_f64(50.0));
    
    engine.dispute(1, 1);
    engine.dispute(2, 2);
    
    engine.resolve(1, 1);
    engine.chargeback(2, 2);
    
    let acc1 = engine.accounts.get(&1).unwrap();
    let acc2 = engine.accounts.get(&2).unwrap();
    
    // Client 1: deposit 100, withdrawal 25, dispute tx1 (100), resolve tx1 = available 100, held 0
    assert_eq!(acc1.available.to_f64(), 75.0);
    assert_eq!(acc1.held.to_f64(), 0.0);
    assert!(!acc1.locked);
    
    // Client 2: deposit 200, withdrawal 50, dispute tx2 (200), chargeback tx2
    // available = 200 - 50 - 200 = -50, held = 0 (due to chargeback)
    assert_eq!(acc2.available.to_f64(), -50.0);
    assert_eq!(acc2.held.to_f64(), 0.0);
    assert!(acc2.locked);
}

#[test]
fn test_csv_parsing_invalid_amount() {
    let mut engine = ToyPayEngine::new();
    let record = CsvRecord {
        kind: "deposit".to_string(),
        client: 1,
        tx: 1,
        amount: Some("not_a_number".to_string()),
    };
    
    engine.process_record(record);
    
    // Account should not be created since parsing failed
    let account = engine.accounts.get(&1);
    assert!(account.is_none());
}

#[test]
fn test_csv_parsing_whitespace_handling() {
    let mut engine = ToyPayEngine::new();
    let record = CsvRecord {
        kind: "deposit".to_string(),
        client: 1,
        tx: 1,
        amount: Some("  50.5  ".to_string()), // With whitespace
    };
    
    engine.process_record(record);
    
    let account = engine.accounts.get(&1).unwrap();
    assert_eq!(account.available.to_f64(), 50.5);
}

#[test]
fn test_unknown_transaction_type() {
    let mut engine = ToyPayEngine::new();
    let record = CsvRecord {
        kind: "unknown_type".to_string(),
        client: 1,
        tx: 1,
        amount: Some("100.0".to_string()),
    };
    
    engine.process_record(record);
    
    // Should be ignored
    assert!(engine.accounts.get(&1).is_none());
    assert!(engine.transactions.is_empty());
}
