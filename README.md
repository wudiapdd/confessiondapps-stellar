# 🤫 KampusSecrets: The Decentralized University Whisper Wall

Welcome to **KampusSecrets**, a secure, immutable, and 100% anonymous confession platform for university students. Built on the **Stellar blockchain** using **Soroban SDK**, we ensure your voices are heard without ever compromising your identity.

> "What is whispered in the dark, stays on the blockchain forever."

---

## 🔗 Project Identity

- **Stellar Testnet Contract ID**: `CCNFJBVGCZPXZSTQBOQMXU5S27U5NYC46YRKTOGUYFOWVA7LHNHTKWKJ`

![Wall Preview](screenshot.png)

---

## 🌌 Why KampusSecrets?

Traditional "confession" accounts on social media are moderated by humans who can track your IP or delete your posts. **KampusSecrets** removes the middleman:
- **Absolute Anonymity**: No accounts, no logs, just pure data on-chain.
- **Unstoppable Voice**: Once a "whisper" is broadcasted, it lives in the decentralized ledger.
- **Transparency**: Anyone can verify the authenticity of a post via the block explorer.

---

## 🛠 Features Breakdown

We've designed the smart contract functions to be distinct and robust for campus life:

### 1. **Broadcast Secret** (`broadcast_secret`)
Share your thoughts, crushes, or rants. Each post requires:
- `content`: Your anonymous message.
- `tag`: A category like `#Study`, `#Crush`, or `#Rant`.

### 2. **Fetch Wall** (`fetch_all_secrets`)
Retrieve the entire history of the campus wall directly from the blockchain instance storage.

### 3. **Erase Whisper** (`erase_secret`)
Self-moderation! If a post is no longer needed or was a mistake, it can be purged by its unique Post ID.

---

## ⚙️ Technical Architecture

- **Persistent Ledger Logic**: Uses `env.ledger().timestamp()` for verifiable time-stamping.
- **Dynamic Tagging**: Implements `Symbol` types for efficient category filtering.
- **PRNG Protection**: Uses Soroban's Pseudo-Random Number Generator for unique, non-guessable Post IDs.

---

## 🚀 How to Whisper

Interact with the wall using the **Soroban CLI**:

```bash
# Post a secret rant about exams
soroban contract invoke --id [CONTRACT_ID] -- source [YOUR_IDENTITY] -- broadcast_secret --content "Exams are killing me!" --tag "EXAMS"

# See what others are saying
soroban contract invoke --id [CONTRACT_ID] -- source [YOUR_IDENTITY] -- fetch_all_secrets

# Clear a whisper using its ID
soroban contract invoke --id [CONTRACT_ID] -- source [YOUR_IDENTITY] -- erase_secret --post_id 987654321
```

---
*KampusSecrets: Authenticity through Anonymity.*
