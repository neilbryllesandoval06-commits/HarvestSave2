#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Bytes, Env,
};

// Helper: deploy a native/SAC token and mint some to `to`
fn setup_token(env: &Env, admin: &Address, to: &Address, amount: i128) -> Address {
    let token_id = env.register_stellar_asset_contract(admin.clone());
    let sac = StellarAssetClient::new(env, &token_id);
    sac.mint(to, &amount);
    token_id
}

// ── Test 1: Happy path ──────────────────────────────────────────────────────
// A farmer creates a vault, an NGO pays them, and they withdraw successfully.
#[test]
fn test_happy_path_deposit_and_withdraw() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let farmer = Address::generate(&env);
    let ngo = Address::generate(&env);

    // Give NGO 1000 tokens to pay with
    let token_id = setup_token(&env, &admin, &ngo, 1_000);

    let contract_id = env.register_contract(None, HarvestSaveContract);
    let client = HarvestSaveContractClient::new(&env, &contract_id);

    client.initialize(&admin);

    // Farmer creates a vault with goal = 500, no lock
    client.create_vault(&farmer, &token_id, &500, &0);

    // NGO pays farmer 600 (exceeds goal)
    client.pay_farmer(&ngo, &farmer, &600, &Bytes::from_slice(&env, b"RICE-LOT-42"));

    // Goal should be reached
    assert!(client.goal_reached(&farmer));

    // Farmer withdraws — balance should reset to 0
    client.withdraw(&farmer);
    let vault = client.get_vault(&farmer);
    assert_eq!(vault.balance, 0);
}

// ── Test 2: Edge case — withdraw while vault is locked ─────────────────────
// Farmer sets a lock of 100 ledgers. Withdraw before unlock should panic.
#[test]
#[should_panic(expected = "vault is still locked")]
fn test_withdraw_while_locked_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let farmer = Address::generate(&env);

    let token_id = setup_token(&env, &admin, &farmer, 500);

    let contract_id = env.register_contract(None, HarvestSaveContract);
    let client = HarvestSaveContractClient::new(&env, &contract_id);

    client.initialize(&admin);

    // Vault locked for 100 ledgers
    client.create_vault(&farmer, &token_id, &300, &100);
    client.deposit(&farmer, &200);

    // Try to withdraw immediately — should fail because lock is still active
    client.withdraw(&farmer);
}

// ── Test 3: State verification — balance updates correctly after deposit ────
#[test]
fn test_state_after_multiple_deposits() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let student = Address::generate(&env);

    // Student has 1000 tokens
    let token_id = setup_token(&env, &admin, &student, 1_000);

    let contract_id = env.register_contract(None, HarvestSaveContract);
    let client = HarvestSaveContractClient::new(&env, &contract_id);

    client.initialize(&admin);
    client.create_vault(&student, &token_id, &800, &0);

    // Deposit in two installments
    client.deposit(&student, &300);
    client.deposit(&student, &250);

    let vault = client.get_vault(&student);
    // Balance must be exactly 550
    assert_eq!(vault.balance, 550);
    // Goal not yet reached
    assert!(!client.goal_reached(&student));
}

// ── Test 4: pay_farmer appends to payment log correctly ────────────────────
#[test]
fn test_payment_log_recorded() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let farmer = Address::generate(&env);
    let buyer = Address::generate(&env);

    let token_id = setup_token(&env, &admin, &buyer, 2_000);

    let contract_id = env.register_contract(None, HarvestSaveContract);
    let client = HarvestSaveContractClient::new(&env, &contract_id);

    client.initialize(&admin);
    client.create_vault(&farmer, &token_id, &1_000, &0);

    // Two separate micropayments from buyer to farmer
    client.pay_farmer(&buyer, &farmer, &400, &Bytes::from_slice(&env, b"LOT-A"));
    client.pay_farmer(&buyer, &farmer, &350, &Bytes::from_slice(&env, b"LOT-B"));

    let log = client.get_payments(&farmer);
    // Both payments should be recorded
    assert_eq!(log.len(), 2);
    assert_eq!(log.get(0).unwrap().amount, 400);
    assert_eq!(log.get(1).unwrap().amount, 350);
}

// ── Test 5: Re-initialization is prevented ─────────────────────────────────
#[test]
#[should_panic(expected = "already initialized")]
fn test_double_initialize_panics() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    let contract_id = env.register_contract(None, HarvestSaveContract);
    let client = HarvestSaveContractClient::new(&env, &contract_id);

    client.initialize(&admin);
    // Second initialize call must panic
    client.initialize(&admin);
}