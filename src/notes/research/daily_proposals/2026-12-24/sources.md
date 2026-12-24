# Papers collected 2026-12-24: program verification, especially Verus and verified Rust systems
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [Modular Responsiveness Verification of Rust Async Runtimes](https://arxiv.org/pdf/2610.09198)

Yanze Li, Ivan Beschastnikh, Alexander J. Summers, arXiv, 2026

- Introduces Jackdaw, a modular static verification technique for eventual progress in asynchronous runtimes. Evaluates components from Tokio, smol, and futures with sub-millisecond analysis times.
- leaves open: The approach does not formally handle weak-memory behavior, cancellation, or the correctness of trusted annotations connecting abstract events to actual memory updates.
- quote: “We present a lightweight and modular proof technique for verifying eventual progression guarantees for Rust async runtimes.”

## [Effectively Propositional Higher-Order Functional Programming](https://gowthamk.github.io/docs/oopsla26.pdf)

Nicholas V. Lewchenko, Kunha Kim, Bor-Yuh Evan Chang, Gowtham Kaki, OOPSLA, 2026

- Introduces a higher-order functional language supporting quantified specifications with decidable verification conditions through relational abstraction. Implements the approach in Ravencheck for Rust and evaluates inductive data structures, heap reachability, and distributed algorithms.
- leaves open: Relational abstraction sacrifices completeness to obtain decidability, potentially producing spurious counterexamples.
- quote: “We demonstrate that our prototype implementation can ergonomically replicate EPR-based program verification benchmarks and verify recursive programs on inductive datatypes.”

## [Towards Practical, End-to-End Formally Verified X.509 Certificate Validators with Verdict](https://www.usenix.org/system/files/usenixsecurity25-lin-zhengyao.pdf)

Zhengyao Lin, Michael McLoughlin, Pratap Singh, Rory Brennan-Jones, Paul Hitchcox, Joshua Gancher, Bryan Parno, USENIX Security, 2025

- Provides a strong baseline for verified security-policy enforcement in Rust by separating declarative certificate policies from parsing and validation mechanisms. Evaluates policies corresponding to Chrome, Firefox, and OpenSSL on more than ten million certificates while achieving competitive performance.
- leaves open: Complex certificate revocation mechanisms remain outside the modeled policies, and several low-level utility functions remain unverified.
- quote: “In this work, we present Verdict, the first end-to-end formally verified X.509 certificate validator with customizable validation policies.”
