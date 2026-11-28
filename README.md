# Performance Evaluation of Hash Collision Resolution Techniques Under Different Workloads

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24303961.svg)](https://zenodo.org/records/24303961)

**Author:** Aditya Kumar Harishankar Prasad  
**Language & Toolchain:** Rust (rustc 1.100.0, edition 2021)  
**Host Hardware:** Intel Core i7-12700F (12 cores / 20 threads), 32 GB RAM, Linux x86_64  
**Research Paper:** IEEE Two-Column Format, 21 pages ([paper/main.pdf](paper/main.pdf))  
**Permanent Archive & Dataset (Zenodo):** [https://zenodo.org/records/24303961](https://zenodo.org/records/24303961) (DOI: `10.5281/zenodo.24303961`)

---

## 1. Executive Summary

This repository contains a complete, academically rigorous, and fully reproducible empirical computer science research study comparing four fundamental hash collision resolution strategies:
1. **Separate Chaining (SC):** Vector-of-vectors (`Vec<Vec<(i64, i64)>>`) closed addressing.
2. **Linear Probing (LP):** Contiguous flat array with tombstone-based lazy deletion.
3. **Quadratic Probing (QP):** Prime-capacity triangular quadratic offsets ($h(k, i) = (h(k) + i^2) \pmod M$) guaranteeing complete cycle coverage.
4. **Robin Hood Hashing (RH):** Contiguous open addressing with probe sequence length (PSL) displacement tracking, "rich-from-poor" element swapping, backward-shift deletion without tombstones, and early-termination search.

All implementations operate on 64-bit signed integer key-value pairs (`(i64, i64)`), share a deterministic 64-bit FNV-1a hash function with an explicit seed, and do **not** rely on standard library hash tables for collision resolution.

The research includes:
- **70 automated correctness tests** verifying identical semantics against standard `BTreeMap`.
- **3,920 raw benchmark executions** across 5 scales ($10^3$ to $10^6$), 7 synthetic key distributions, 4 operations (insert, lookup hit, lookup miss, delete), and 7 independent repetitions.
- **560 aggregated statistical summary rows** (medians, interquartile ranges, means, extrema, probe counts, collision counts, load factors, memory footprints).
- **21-page IEEE two-column research paper** published in [paper/main.pdf](paper/main.pdf).

---

## 2. Repository Structure

```
├── Cargo.toml                    # Cargo package configuration
├── Cargo.lock                    # Pinned dependency lockfile
├── LICENSE                       # MIT License
├── README.md                     # Documentation
│
├── src/                          # Rust collision resolution implementations
│   ├── lib.rs                    # Common library exports
│   ├── main.rs                   # Demonstration binary
│   ├── hasher.rs                 # Deterministic FNV-1a hasher
│   ├── separate_chaining.rs      # Separate Chaining
│   ├── linear_probing.rs         # Linear Probing with tombstones
│   ├── quadratic_probing.rs      # Quadratic Probing with prime cycle guarantees
│   ├── robin_hood.rs             # Robin Hood Hashing with backward-shift deletion
│   └── bin/
│       ├── experiment.rs         # Benchmark runner (3,920 runs)
│       └── stats_analysis.rs     # Statistical analysis engine
│
├── tests/
│   └── correctness.rs            # 61 integration tests (+ 9 unit tests) against BTreeMap
│
├── benches/
│   └── benchmarks.rs             # Criterion microbenchmarks
│
├── results/                      # Empirical benchmark data
│   ├── raw_experiments.csv       # 3,920 raw benchmark trial records
│   └── summary_stats.csv         # 560 aggregated statistical records
│
└── paper/                        # Final research publication
    ├── main.pdf                  # Final 21-page IEEE two-column research paper
    └── references.bib            # Academic BibTeX citations
```

---

## 3. Build & Correctness Verification

### Prerequisites
- Rust stable toolchain (`rustc >= 1.80.0`)
- Cargo

### Compile the Library and Binaries
```bash
cargo build --release
```

### Run Correctness Tests
```bash
cargo test
```
**Result:** 70 passed tests (9 unit tests in `src/` + 61 comprehensive tests in `tests/correctness.rs`). Zero failures.

---

## 4. Reproducing the Benchmarks

To re-run the benchmark battery and re-generate the measurement CSV files:

```bash
# 1. Execute the 3,920 benchmark trials across all scales, distributions, and operations
cargo run --release --bin experiment

# 2. Compute median, IQR, probe metrics, and summary tables
cargo run --release --bin stats_analysis

# 3. Optional: Run Criterion microbenchmarks
cargo bench
```

Raw measurements are saved in `results/raw_experiments.csv`, and statistical summaries in `results/summary_stats.csv`.

---

## 5. Key Empirical Findings

1. **Hardware Cache Locality Dominance:**  
   At scales fitting within L3 cache ($N \le 10^5$), **Linear Probing** achieves the lowest lookup latency (12.29 ns), directly benefiting from CPU spatial hardware prefetchers scanning contiguous array slots.
2. **Primary Clustering in Linear Probing:**  
   Despite superior mean latency, Linear Probing suffers severe primary clustering, with maximum probe sequence lengths expanding up to 47–51 slots under clustered and random workloads.
3. **Variance Compression in Robin Hood Hashing:**  
   Robin Hood hashing restricts the maximum probe length to $\le 12$ across all scales and workloads, providing deterministic worst-case query times. However, this comes at an insertion latency penalty ($64.59$ ns at $N=10^5$) due to element displacement store traffic.
4. **Pointer Chasing Penalty in Separate Chaining:**  
   Separate Chaining degrades significantly once memory usage exceeds CPU cache sizes ($102.44$ ns insertion at $N=10^6$), requiring $1.39\times$ more memory than open addressing due to heap allocation metadata.
5. **Quadratic Probing as an Optimal Compromise:**  
   Quadratic Probing completely eliminates primary clustering while maintaining the lowest physical memory footprint across all tested scales ($4.58$ MiB at $N=10^5$).

---

## 6. Citation

```bibtex
@article{prasad2026hashperformance,
  author    = {Aditya Kumar Harishankar Prasad},
  title     = {Performance Evaluation of Hash Collision Resolution Techniques Under Different Workloads},
  year      = {2026},
  publisher = {Zenodo},
  doi       = {10.5281/zenodo.24303961},
  url       = {https://zenodo.org/records/24303961}
}
```

---

## 7. License

This project is licensed under the [MIT License](LICENSE).
