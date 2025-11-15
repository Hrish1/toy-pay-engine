use std::collections::HashMap;
use csv::Writer;
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Decimal {
    pub value: i64,
}

impl Decimal {
    pub fn from_f64(f: f64) -> Self {
        Decimal {
            value: (f * 10000.0).round() as i64,
        }
    }

    pub fn to_f64(self) -> f64 {
        self.value as f64 / 10000.0
    }

    pub fn zero() -> Self {
        Decimal { value: 0 }
    }

    pub fn saturating_add(self, other: Decimal) -> Decimal {
        Decimal {
            value: self.value.saturating_add(other.value),
        }
    }

    pub fn saturating_sub(self, other: Decimal) -> Decimal {
        Decimal {
            value: self.value.saturating_sub(other.value),
        }
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.4}", self.to_f64())
    }
}

#[derive(Debug, Clone, Copy)]
pub enum DisputeStatus {
    None,
    Disputed,
}

#[derive(Debug, Clone)]
pub struct Transaction {
    pub client_id: u16,
    pub amount: Decimal,
    pub dispute_status: DisputeStatus,
}

#[derive(Debug, Clone)]
pub struct ClientAccount {
    pub available: Decimal,
    pub held: Decimal,
    pub locked: bool,
}

impl ClientAccount {
    pub fn new() -> Self {
        ClientAccount {
            available: Decimal::zero(),
            held: Decimal::zero(),
            locked: false,
        }
    }

    pub fn total(&self) -> Decimal {
        self.available.saturating_add(self.held)
    }
}

#[derive(Debug, Deserialize)]
pub struct CsvRecord {
    #[serde(rename = "type")]
    pub kind: String,
    pub client: u16,
    pub tx: u32,
    #[serde(default)]
    pub amount: Option<String>,
}

#[derive(Serialize)]
struct OutputRecord {
    client: u16,
    available: String,
    held: String,
    total: String,
    locked: bool,
}

pub struct ToyPayEngine {
    pub accounts: HashMap<u16, ClientAccount>,
    pub transactions: HashMap<u32, Transaction>,
}

impl ToyPayEngine {
    pub fn new() -> Self {
        ToyPayEngine {
            accounts: HashMap::new(),
            transactions: HashMap::new(),
        }
    }

    fn get_or_create_account(&mut self, client_id: u16) -> &mut ClientAccount {
        self.accounts.entry(client_id).or_insert_with(ClientAccount::new)
    }

    pub fn deposit(&mut self, client_id: u16, tx_id: u32, amount: Decimal) {
        let transaction = Transaction {
            client_id,
            amount,
            dispute_status: DisputeStatus::None,
        };
        self.transactions.insert(tx_id, transaction);

        let account = self.get_or_create_account(client_id);
        account.available = account.available.saturating_add(amount);
    }

    pub fn withdrawal(&mut self, client_id: u16, tx_id: u32, amount: Decimal) {
        let account = self.get_or_create_account(client_id);

        if account.locked {
            return;
        }

        if account.available >= amount {
            account.available = account.available.saturating_sub(amount);

            let transaction = Transaction {
                client_id,
                amount,
                dispute_status: DisputeStatus::None,
            };
            self.transactions.insert(tx_id, transaction);
        }
    }

    pub fn dispute(&mut self, client_id: u16, tx_id: u32) {
        if let Some(account) = self.accounts.get(&client_id) {
            if account.locked {
                return;
            }
        }

        let should_update = if let Some(transaction) = self.transactions.get_mut(&tx_id) {
            if transaction.client_id == client_id {
                match transaction.dispute_status {
                    DisputeStatus::None => {
                        transaction.dispute_status = DisputeStatus::Disputed;
                        Some(transaction.amount)
                    }
                    DisputeStatus::Disputed => None,
                }
            } else {
                None
            }
        } else {
            None
        };

        if let Some(amount) = should_update {
            let account = self.get_or_create_account(client_id);
            account.available = account.available.saturating_sub(amount);
            account.held = account.held.saturating_add(amount);
        }
    }

    pub fn resolve(&mut self, client_id: u16, tx_id: u32) {
        if let Some(account) = self.accounts.get(&client_id) {
            if account.locked {
                return;
            }
        }

        let should_update = if let Some(transaction) = self.transactions.get_mut(&tx_id) {
            if transaction.client_id == client_id {
                match transaction.dispute_status {
                    DisputeStatus::Disputed => {
                        transaction.dispute_status = DisputeStatus::None;
                        Some(transaction.amount)
                    }
                    DisputeStatus::None => None,
                }
            } else {
                None
            }
        } else {
            None
        };

        if let Some(amount) = should_update {
            let account = self.get_or_create_account(client_id);
            account.held = account.held.saturating_sub(amount);
            account.available = account.available.saturating_add(amount);
        }
    }

    pub fn chargeback(&mut self, client_id: u16, tx_id: u32) {
        if let Some(account) = self.accounts.get(&client_id) {
            if account.locked {
                return;
            }
        }

        let should_update = if let Some(transaction) = self.transactions.get_mut(&tx_id) {
            if transaction.client_id == client_id {
                match transaction.dispute_status {
                    DisputeStatus::Disputed => {
                        transaction.dispute_status = DisputeStatus::None;
                        Some(transaction.amount)
                    }
                    DisputeStatus::None => None,
                }
            } else {
                None
            }
        } else {
            None
        };

        if let Some(amount) = should_update {
            let account = self.get_or_create_account(client_id);
            account.held = account.held.saturating_sub(amount);
            account.locked = true;
        }
    }

    pub fn process_record(&mut self, record: CsvRecord) {
        match record.kind.as_str() {
            "deposit" => {
                if let Some(amount_str) = record.amount {
                    if let Ok(amount) = amount_str.trim().parse::<f64>() {
                        self.deposit(record.client, record.tx, Decimal::from_f64(amount));
                    }
                }
            }
            "withdrawal" => {
                if let Some(amount_str) = record.amount {
                    if let Ok(amount) = amount_str.trim().parse::<f64>() {
                        self.withdrawal(record.client, record.tx, Decimal::from_f64(amount));
                    }
                }
            }
            "dispute" => {
                self.dispute(record.client, record.tx);
            }
            "resolve" => {
                self.resolve(record.client, record.tx);
            }
            "chargeback" => {
                self.chargeback(record.client, record.tx);
            }
            _ => {}
        }
    }

    pub fn output(&self) -> io::Result<()> {
        let mut writer = Writer::from_writer(std::io::stdout());

        let mut client_ids: Vec<_> = self.accounts.keys().copied().collect();
        client_ids.sort();

        for client_id in client_ids {
            if let Some(account) = self.accounts.get(&client_id) {
                let record = OutputRecord {
                    client: client_id,
                    available: format!("{:.4}", account.available.to_f64()),
                    held: format!("{:.4}", account.held.to_f64()),
                    total: format!("{:.4}", account.total().to_f64()),
                    locked: account.locked,
                };
                writer.serialize(record)?;
            }
        }

        writer.flush()?;
        Ok(())
    }
}
