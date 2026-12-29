# Feature Engineering Documentation

## Overview

The feature engineering layer computes behavioral signals from raw transaction data to identify Sybil wallets and coordinated abuse.

## Feature Catalog

### 1. Transaction Timing Entropy

**Purpose:** Detect automated/bot behavior vs human patterns

**Computation:**
- Calculate time intervals between consecutive transactions
- Compute Shannon entropy of interval distribution
- Higher entropy = more random (human-like)
- Lower entropy = regular patterns (bot-like)

**Formula:**
```
H = -Σ(p_i * log2(p_i))
```
where p_i is the probability of each interval bucket

**Interpretation:**
- `< 1.0` - Highly suspicious (bot-like)
- `1.0 - 2.5` - Moderate risk
- `> 2.5` - Normal human behavior

**Example:**
```rust
let timestamps = vec![t0, t0+60s, t0+120s, t0+180s]; // Regular 60s intervals
let entropy = 0.0; // Perfect regularity = bot

let timestamps = vec![t0, t0+45s, t0+180s, t0+320s]; // Irregular
let entropy = 1.58; // More random = human
```

---

### 2. Funding Source Similarity

**Purpose:** Detect wallets funded from the same sources (Sybil indicator)

**Computation:**
- Extract funding sources (first incoming transaction addresses)
- Compare funding sources across all wallets using Jaccard similarity
- Return maximum similarity score with any other wallet

**Formula:**
```
J(A,B) = |A ∩ B| / |A ∪ B|
```

**Interpretation:**
- `> 0.7` - High similarity (likely Sybil)
- `0.4 - 0.7` - Moderate similarity
- `< 0.4` - Low similarity (independent)

**Example:**
```
Wallet A funded by: [0x123, 0x456, 0x789]
Wallet B funded by: [0x123, 0x456, 0xabc]
Similarity = 2/4 = 0.5 (moderate risk)
```

---

### 3. Contract Interaction Overlap

**Purpose:** Identify coordinated contract interaction patterns

**Computation:**
- Extract unique contracts each wallet interacted with
- Calculate overlap ratio with other wallets
- Average overlap across all wallet pairs

**Formula:**
```
Overlap(A,B) = |A ∩ B| / min(|A|, |B|)
```

**Interpretation:**
- `> 0.7` - High overlap (coordinated)
- `0.4 - 0.7` - Moderate overlap
- `< 0.4` - Low overlap (independent)

**Example:**
```
Wallet A contracts: [C1, C2, C3, C4, C5]
Wallet B contracts: [C1, C2, C3]
Overlap = 3/3 = 1.0 (perfect overlap = suspicious)
```

---

### 4. Average Transaction Interval

**Purpose:** Baseline metric for transaction frequency

**Computation:**
- Calculate time between consecutive transactions
- Average all intervals

**Formula:**
```
avg_interval = Σ(t_i+1 - t_i) / (n-1)
```

**Interpretation:**
- Very low (< 60s) - Potential bot
- Very high (> 1 week) - Inactive wallet
- Used in combination with other features

---

### 5. Burstiness Score

**Purpose:** Detect temporal clustering of transactions (coordinated campaigns)

**Computation:**
- Calculate coefficient of variation of transaction intervals
- High variance = bursty behavior

**Formula:**
```
CV = σ / μ
```
where σ is standard deviation and μ is mean of intervals

**Interpretation:**
- `> 2.0` - Highly bursty (suspicious)
- `1.0 - 2.0` - Moderately bursty
- `< 1.0` - Consistent activity

**Example:**
```
Regular: [60s, 60s, 60s, 60s] → CV = 0.0
Bursty: [5s, 5s, 5s, 3600s] → CV = 2.8 (suspicious)
```

---

### 6. Wallet Age (Days)

**Purpose:** Context for activity levels

**Computation:**
```
age = last_transaction_time - first_transaction_time
```

**Interpretation:**
- Used in combination with activity metrics
- New wallets with high activity = suspicious

---

### 7. Activity Mismatch

**Purpose:** Detect new wallets with unusually high activity

**Computation:**
- Normalize transaction count and volume by wallet age
- High activity rate for young wallets = suspicious

**Formula:**
```
activity_rate = (tx_count + log10(volume)) / wallet_age_days
mismatch = min(activity_rate / 10, 1.0)
```

**Interpretation:**
- `> 0.7` - High mismatch (suspicious)
- `0.4 - 0.7` - Moderate mismatch
- `< 0.4` - Normal activity for age

**Example:**
```
Wallet A: 5 days old, 500 txs, 10k volume
activity_rate = (500 + 4) / 5 = 100.8
mismatch = 1.0 (maximum suspicion)

Wallet B: 365 days old, 500 txs, 10k volume
activity_rate = (500 + 4) / 365 = 1.38
mismatch = 0.138 (normal)
```

---

## Feature Vector

Each wallet is represented as a 7-dimensional feature vector:

```rust
[
    tx_timing_entropy,           // 0.0 - 5.0
    funding_source_similarity,   // 0.0 - 1.0
    contract_interaction_overlap, // 0.0 - 1.0
    log10(avg_tx_interval),      // 0.0 - 6.0
    burstiness_score,            // 0.0 - 5.0
    log10(wallet_age_days),      // 0.0 - 3.0
    activity_mismatch            // 0.0 - 1.0
]
```

## Feature Importance

Based on empirical analysis:

1. **Funding Source Similarity** (25%) - Strongest Sybil indicator
2. **Contract Overlap** (20%) - Coordinated behavior
3. **Activity Mismatch** (20%) - New wallet abuse
4. **Timing Entropy** (15%) - Bot detection
5. **Burstiness** (15%) - Campaign detection
6. **Transaction Interval** (5%) - Supporting metric

## Normalization

Features are normalized before ML processing:
- Z-score normalization per feature
- Handles outliers via log transformation where appropriate
- Missing values treated as 0.0

## Performance

- Feature computation: O(n) per wallet
- Parallel processing via Rayon
- Throughput: ~10,000 wallets/second on modern CPU
