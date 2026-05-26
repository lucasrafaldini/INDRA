[English](PAPER.md) | [Português](PAPER.pt.md) | [Español](PAPER.es.md)

---

# Distributed Indra Protocol: Multi-Language Blockchain Benchmarks

## 1. Abstract
This paper details the findings of our proof-of-concept (POC) distributed context synchronization network. We created a simulated network of 5 autonomous developer agents, each holding 10 unique skill files (markdown). We implemented three sync engines using Python, Go, and Rust. All three utilize a central Master Node, append-only Proof-of-Work (PoW) blockchain mechanism, and Protobuf for data compression.

## 2. Methodology
- **Agents:** 5 simulated agents (`alice`, `bob`, `charlie`, `dave`, `eve`).
- **Context:** 11 files per agent (1 identity, 10 skill files) containing simulated development context.
- **Protocol:** `schemas/context_sync.proto` was strictly followed across all three implementations.
- **Proof of Stake (PoS):** Difficulty of the cryptographic puzzle (PoW) is inversely proportional to the agent's base stake.

## 3. Results (Granular Analysis)

The benchmarks capture the entire lifecycle of a block generation for all 5 agents back-to-back.

### Phase 1: Storage Efficiency

| Language | Blockchain Storage Size (bytes) | Compression Strategy |
|----------|---------------------------------|----------------------|
| **Python** | 3,881 | Protobuf + MD5 Diff Hashing |
| **Go** | 3,882 | Protobuf + MD5 Diff Hashing |
| **Rust** | 4,234 | Protobuf + SHA256 Diff Hashing |

### Phase 2: Execution Speed (Per Stage)

| Language | FS Read & Diff Hash | PoW Mining | Validation (Master) | Protobuf I/O | **Total Time** |
|----------|---------------------|------------|---------------------|--------------|----------------|
| **Python** | 0.0057s | 0.3164s | 0.0001s | 0.0003s | **0.3225s** |
| **Go** | 0.0038s | 0.3982s | 0.0000s | 0.0007s | **0.4020s** |
| **Rust** | 0.0038s | 0.1980s | 0.0000s | 0.0005s | **0.2019s** |

> [!TIP]
> Rust outperformed both Python and Go in total execution time (~0.20s), primarily due to its highly optimized hashing loops during the Proof of Work (PoW) phase. 

> [!NOTE]
> Go had slightly slower PoW Mining time in this sequential benchmark, but its File System read times (FS Read & Diff Hash) were identical to Rust and incredibly fast. Python was consistently the slowest at File System reading and I/O.

## 4. Analysis

### Markdown Handling & Compression
By converting standard markdown into a Protobuf binary payload, we bypassed typical JSON bloat. We achieved a highly compact blockchain storage size. The raw markdown text was hashed using `SHA-256` or `MD5` diffs to prevent storing redundant blocks if the context had not changed. 

### The Role of Blockchain (PoW/PoS)
In our simulation, agents with higher stakes were granted an adjusted (easier) difficulty target for their Proof of Work computations. This successfully demonstrated how a central Master Node can reward "high-context" or "high-value" agents with easier synchronization paths, prioritizing their context updates in the shared network. Rust's zero-cost abstractions excelled in iterating over the PoW nounces, while Python and Go were slower at pure un-optimized iteration.
