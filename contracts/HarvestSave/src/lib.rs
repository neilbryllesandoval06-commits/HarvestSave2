#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    token, Address, Env, Symbol, Vec,
};

// ── Storage key namespaces ──────────────────────────────────────────────────

const VAULT: Symbol = symbol_short!("VAULT");
const GOAL: Symbol = symbol_short!("GOAL");
const LOCKED: Symbol = symbol_short!("LOCKED");
const ADMIN: Symbol = symbol_short!("ADMIN");
const HARVEST: Symbol = symbol_short!("HARVEST");

// ── Data types ──────────────────────────────────────────────────────────────

/// A savings vault entry for one user (student or farmer).
#[contracttype]
#[derive(Clone)]
pub struct Vault {
    /// Owner of this vault
    pub owner: Address,
    /// Underlying token (e.g. USDC on Stellar)
    pub token: Address,
    /// Total amount deposited (in stroops/smallest unit)
    pub balance: i128,
    /// Goal amount the user is saving toward
    pub goal: i128,
    /// Whether funds are in a time-locked harvest cycle
    pub locked: bool,
    /// Unlock timestamp (ledger sequence number used as proxy)
    pub unlock_at: u32,
}

/// Micropayment record streamed to a farmer by a buyer/NGO.
#[contracttype]
#[derive(Clone)]
pub struct HarvestPayment {
    pub from: Address,
    pub to: Address,
    pub amount: i128,
    pub memo: soroban_sdk::Bytes,
}

// ── Contract ────────────────────────────────────────────────────────────────

#[contract]
pub struct HarvestSaveContract;

#[contractimpl]
impl HarvestSaveContract {
    // ── Admin ──────────────────────────────────────────────────────────────

    /// Initialize the contract with an admin address.
    /// Must be called once before any other function.
    pub fn initialize(env: Env, admin: Address) {
        // Prevent re-initialization
        if env.storage().instance().has(&ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&ADMIN, &admin);
    }

    // ── Vault management ───────────────────────────────────────────────────

    /// Create or reset a savings vault for the caller.
    /// `goal` is the target amount in token's smallest unit.
    /// `lock_duration` is how many ledgers to lock during a harvest cycle (0 = no lock).
    pub fn create_vault(
        env: Env,
        owner: Address,
        token: Address,
        goal: i128,
        lock_duration: u32,
    ) {
        // Only the owner can create their own vault (auth check)
        owner.require_auth();

        let unlock_at = if lock_duration > 0 {
            env.ledger().sequence() + lock_duration
        } else {
            0
        };

        let vault = Vault {
            owner: owner.clone(),
            token,
            balance: 0,
            goal,
            locked: lock_duration > 0,
            unlock_at,
        };

        // Store vault keyed by owner address
        env.storage().persistent().set(&(VAULT, owner), &vault);
    }

    /// Deposit tokens into the caller's vault.
    /// Transfers `amount` from caller → contract, then updates balance.
    pub fn deposit(env: Env, owner: Address, amount: i128) {
        owner.require_auth();
        assert!(amount > 0, "amount must be positive");

        let mut vault: Vault = env
            .storage()
            .persistent()
            .get(&(VAULT, owner.clone()))
            .expect("vault not found");

        // Pull tokens from the owner into this contract
        let token_client = token::Client::new(&env, &vault.token);
        token_client.transfer(&owner, &env.current_contract_address(), &amount);

        vault.balance += amount;
        env.storage().persistent().set(&(VAULT, owner), &vault);
    }

    /// Withdraw all savings once the goal is met (or lock period has passed).
    /// Transfers full balance back to owner.
    pub fn withdraw(env: Env, owner: Address) {
        owner.require_auth();

        let mut vault: Vault = env
            .storage()
            .persistent()
            .get(&(VAULT, owner.clone()))
            .expect("vault not found");

        // Enforce lock: must wait until unlock_at ledger sequence
        if vault.locked && env.ledger().sequence() < vault.unlock_at {
            panic!("vault is still locked");
        }

        assert!(vault.balance > 0, "nothing to withdraw");

        let token_client = token::Client::new(&env, &vault.token);
        token_client.transfer(&env.current_contract_address(), &owner, &vault.balance);

        // Reset balance after withdrawal
        vault.balance = 0;
        env.storage().persistent().set(&(VAULT, owner), &vault);
    }

    /// Read a vault's current state (balance, goal, locked status).
    pub fn get_vault(env: Env, owner: Address) -> Vault {
        env.storage()
            .persistent()
            .get(&(VAULT, owner))
            .expect("vault not found")
    }

    // ── Micropayments to farmers ───────────────────────────────────────────

    /// Send a micropayment directly from buyer/NGO to a farmer's vault.
    /// `memo` carries harvest batch info (e.g. "RICE-LOT-42").
    /// This uses Stellar's fast finality — payment lands in ~5 seconds.
    pub fn pay_farmer(
        env: Env,
        from: Address,
        farmer: Address,
        amount: i128,
        memo: soroban_sdk::Bytes,
    ) {
        from.require_auth();
        assert!(amount > 0, "amount must be positive");

        // Farmer must have a vault; we credit their savings directly
        let mut vault: Vault = env
            .storage()
            .persistent()
            .get(&(VAULT, farmer.clone()))
            .expect("farmer vault not found");

        // Pull payment from sender into contract, then credit farmer vault
        let token_client = token::Client::new(&env, &vault.token);
        token_client.transfer(&from, &env.current_contract_address(), &amount);

        vault.balance += amount;
        env.storage().persistent().set(&(VAULT, farmer.clone()), &vault);

        // Record the payment for auditability
        let payment = HarvestPayment {
            from: from.clone(),
            to: farmer.clone(),
            amount,
            memo,
        };

        // Append to payment log (keyed by farmer)
        let mut log: Vec<HarvestPayment> = env
            .storage()
            .persistent()
            .get(&(HARVEST, farmer.clone()))
            .unwrap_or(Vec::new(&env));

        log.push_back(payment);
        env.storage().persistent().set(&(HARVEST, farmer), &log);
    }

    /// Retrieve payment history for a farmer.
    pub fn get_payments(env: Env, farmer: Address) -> Vec<HarvestPayment> {
        env.storage()
            .persistent()
            .get(&(HARVEST, farmer))
            .unwrap_or(Vec::new(&env))
    }

    /// Check whether a vault has reached its savings goal.
    pub fn goal_reached(env: Env, owner: Address) -> bool {
        let vault: Vault = env
            .storage()
            .persistent()
            .get(&(VAULT, owner))
            .expect("vault not found");
        vault.balance >= vault.goal
    }
}