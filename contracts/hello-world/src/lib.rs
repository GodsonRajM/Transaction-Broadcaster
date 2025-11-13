#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store transaction data
#[contracttype]
#[derive(Clone)]
pub struct Transaction {
    pub tx_id: u64,
    pub sender: Address,
    pub tx_hash: String,
    pub timestamp: u64,
    pub status: String,
    pub is_broadcasted: bool,
}

// Structure to store broadcasting statistics
#[contracttype]
#[derive(Clone)]
pub struct BroadcastStats {
    pub total_transactions: u64,
    pub successful_broadcasts: u64,
    pub failed_broadcasts: u64,
    pub pending_broadcasts: u64,
}

// Mapping transaction ID to Transaction struct
#[contracttype]
pub enum TransactionBook {
    Transaction(u64)
}

// Counter for generating unique transaction IDs
const TX_COUNTER: Symbol = symbol_short!("TX_COUNT");

// Key for storing broadcast statistics
const BROADCAST_STATS: Symbol = symbol_short!("BC_STATS");

#[contract]
pub struct TransactionBroadcaster;

#[contractimpl]
impl TransactionBroadcaster {
    
    // Function to construct and register a new transaction for broadcasting
    pub fn construct_transaction(env: Env, sender: Address, tx_hash: String) -> u64 {
        sender.require_auth();
        
        let mut tx_counter: u64 = env.storage().instance().get(&TX_COUNTER).unwrap_or(0);
        tx_counter += 1;
        
        let timestamp = env.ledger().timestamp();
        
        // Create new transaction record
        let new_transaction = Transaction {
            tx_id: tx_counter,
            sender: sender.clone(),
            tx_hash: tx_hash.clone(),
            timestamp,
            status: String::from_str(&env, "Pending"),
            is_broadcasted: false,
        };
        
        // Update statistics
        let mut stats = Self::get_broadcast_stats(env.clone());
        stats.total_transactions += 1;
        stats.pending_broadcasts += 1;
        
        // Store transaction and update stats
        env.storage().instance().set(&TransactionBook::Transaction(tx_counter), &new_transaction);
        env.storage().instance().set(&BROADCAST_STATS, &stats);
        env.storage().instance().set(&TX_COUNTER, &tx_counter);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Transaction constructed with ID: {}", tx_counter);
        tx_counter
    }
    
    // Function to broadcast a transaction to the network
    pub fn broadcast_transaction(env: Env, tx_id: u64) {
        let mut transaction = Self::get_transaction(env.clone(), tx_id);
        
        // Verify transaction exists and is not already broadcasted
        if transaction.tx_id == 0 {
            log!(&env, "Transaction not found!");
            panic!("Transaction not found!");
        }
        
        if transaction.is_broadcasted {
            log!(&env, "Transaction already broadcasted!");
            panic!("Transaction already broadcasted!");
        }
        
        // Mark transaction as broadcasted
        transaction.is_broadcasted = true;
        transaction.status = String::from_str(&env, "Broadcasted");
        
        // Update statistics
        let mut stats = Self::get_broadcast_stats(env.clone());
        stats.successful_broadcasts += 1;
        stats.pending_broadcasts -= 1;
        
        // Store updated transaction and stats
        env.storage().instance().set(&TransactionBook::Transaction(tx_id), &transaction);
        env.storage().instance().set(&BROADCAST_STATS, &stats);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Transaction ID: {} successfully broadcasted to Stellar network", tx_id);
    }
    
    // Function to retrieve transaction details by ID
    pub fn get_transaction(env: Env, tx_id: u64) -> Transaction {
        let key = TransactionBook::Transaction(tx_id);
        
        env.storage().instance().get(&key).unwrap_or(Transaction {
            tx_id: 0,
            sender: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            tx_hash: String::from_str(&env, "Not_Found"),
            timestamp: 0,
            status: String::from_str(&env, "Not_Found"),
            is_broadcasted: false,
        })
    }
    
    // Function to get broadcasting statistics
    pub fn get_broadcast_stats(env: Env) -> BroadcastStats {
        env.storage().instance().get(&BROADCAST_STATS).unwrap_or(BroadcastStats {
            total_transactions: 0,
            successful_broadcasts: 0,
            failed_broadcasts: 0,
            pending_broadcasts: 0,
        })
    }
}

mod test;