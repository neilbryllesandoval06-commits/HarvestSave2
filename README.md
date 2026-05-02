# 🌾 HarvestSave

# HarvestSave Smart Contract

> Micropayment savings vaults for students and farmers — powered by Stellar & Soroban.

---

## Problem

A rice farmer in rural Indonesia sells her crop to a cooperative in small weekly batches, but receives payment only in cash through a middleman who deducts fees and delays settlement by days — eroding up to 20% of her income and leaving her with no verifiable savings history for agricultural loans.

## Solution

HarvestSave lets buyers and NGOs send USDC micropayments directly into a farmer's on-chain savings vault via a Soroban smart contract; the vault accumulates balance toward a user-defined goal, optionally locks funds through a harvest cycle, and releases them instantly when the goal or unlock period is met — all settled on Stellar in ~5 seconds for a fraction of a cent.

---

## 🚀 Deployed Contract

* **Contract Name:** HarvestSave
* **Network:** Stellar Testnet
* **Contract ID:** CCJQ4V42NMDDZBHITWHDYZ7GLYWHK7YFY5XMRUDOUOEHQNZ6KINPVRZR

🔗 **Explorer Link:**
https://stellar.expert/explorer/testnet/contract/CCJQ4V42NMDDZBHITWHDYZ7GLYWHK7YFY5XMRUDOUOEHQNZ6KINPVRZR

---

## 📸 Contract Preview

![HarvestSave Contract](contract.png)

---

## Stellar Features Used

| Feature                     | Why                                          |
| --------------------------- | -------------------------------------------- |
| **USDC / XLM transfers**    | Stable-value payments that settle in seconds |
| **Soroban smart contracts** | Enforces savings goals & time-locks on-chain |
| **Trustlines**              | User opts into USDC before receiving funds   |
| **Built-in DEX**            | Optional: swap harvest proceeds XLM ↔ USDC   |

---

## Target Users

| Segment           | Detail                                                                                                    |
| ----------------- | --------------------------------------------------------------------------------------------------------- |
| **Farmers**       | Smallholder farmers (Indonesia, Philippines, Kenya, India) receiving crop payments in small installments  |
| **Students**      | University students saving toward tuition deadlines, receiving scholarship disbursements in micropayments |
| **Buyers / NGOs** | Cooperatives, fair-trade buyers, and development orgs paying farmers directly                             |

---

## Core MVP Feature (Demo in < 2 minutes)

```
Buyer/NGO calls pay_farmer(from, farmer_address, 500_USDC, "RICE-LOT-42")
    → Contract transfers USDC from buyer to contract escrow
    → Farmer vault balance += 500
    → Payment log entry appended (auditable)
    → goal_reached() returns true if balance ≥ goal
    → Farmer calls withdraw() → USDC transferred to farmer wallet instantly
```

---

## Why This Wins

HarvestSave hits Stellar's core thesis — real money movement for underserved users — by cutting out cash middlemen for the world's 500M+ smallholder farmers while simultaneously giving students a programmable savings layer. The dual user group, composable vault design, and sub-cent Stellar fees make it a compelling, demo-ready project.

---

## Optional Edge: AI Integration

An AI assistant (Claude) analyzes a farmer's payment history to auto-suggest a realistic savings goal for the next harvest cycle and sends a reminder via SMS when they're 80% of the way there.

---

## Vision & Purpose

Most agricultural fintech stops at payments. HarvestSave treats each payment as a savings event — building a verifiable on-chain financial identity that farmers can use to access microloans, crop insurance, and cooperative equity. Students get the same rails for tuition savings and scholarship flows.

---

## Prerequisites

* **Rust** ≥ 1.74 with `wasm32-unknown-unknown` target

  ```bash
  rustup target add wasm32-unknown-unknown
  ```
* **Soroban CLI** ≥ 0.9.4

  ```bash
  cargo install --locked soroban-cli
  ```
* A funded Stellar **testnet** keypair
  👉 https://laboratory.stellar.org

---

## Build

```bash
soroban contract build
```

Output:

```
target/wasm32-unknown-unknown/release/harvest_save.wasm
```

---

## Test

```bash
cargo test --features testutils
```

---

## Deploy to Testnet

```bash
soroban network add testnet \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"

soroban keys generate deployer --network testnet
soroban keys fund deployer --network testnet

soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/harvest_save.wasm \
  --source deployer \
  --network testnet
```

---

## License

MIT © 2025 HarvestSave Contributors
