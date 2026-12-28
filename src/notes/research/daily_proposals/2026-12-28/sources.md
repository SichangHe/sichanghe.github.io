# Papers collected 2026-12-28: program verification, especially Verus and verified Rust systems
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [Timelock Drive: Isolated Time-Based Defense for Storage Systems](https://www.usenix.org/system/files/osdi26-rosenblum.pdf)

Jonah Rosenblum, Juechu Dong, Peter M. Chen, Satish Narayanasamy, OSDI, 2026

- Protects storage blocks against unauthorized modification using a formally verified checker of approximately 400 lines of executable code. The checker is verified in Dafny and translated into Rust, demonstrating how a small trusted component can secure a substantially larger untrusted storage system.
- leaves open: Communication with the physical storage device relies on an unverified Rust function and assumptions about persistent storage behavior.
- quote: “Only a small, isolated checker remains in the TCB, and we formally verify it.”

## [Verified Implementation of the Next-gen Borrow Checking Algorithm for Rust via Abstract Interpretation](https://arxiv.org/pdf/2611.06319)

Jinhua Wu, Yuting Wang, Zhemin Chen, arXiv, 2026

- Formalizes Polonius as a forward abstract interpretation over pointer-aliasing relationships and proves its memory-safety guarantees. Implements and verifies the algorithm within CompCert's abstract interpretation framework.
- leaves open: The verification covers a core subset of Rust rather than the complete production compiler.
- quote: “We prove its correctness by showing that any program accepted by Polonius does not access invalid references at runtime.”

## [Verifying RustCrypto's Fixsliced AES-128 in ACL2: An Aeneas Backend and an Executable MIR Semantics](https://arxiv.org/pdf/2612.05755)

Eric McCarthy, ACL2 Workshop, 2026

- Proves functional correctness of the extracted encryption and decryption implementations of RustCrypto's fixsliced AES-128 for every key and block. An independently executable MIR semantics provides additional validation of the extraction pipeline through differential testing.
- leaves open: The extraction pipeline remains unverified, and the proofs do not establish timing security or correctness of the compiled binary.
- quote: “The theorems are functional correctness only: nothing is claimed about timing or the compiled binary.”

## [Verifying a high-performance distributed transaction system using permissioned state machines](https://yunshengtw.github.io/papers/tulip-sosp26.pdf)

Yun-Sheng Chang, Joseph Tassarotti, M. Frans Kaashoek, Nickolai Zeldovich, SOSP, 2026

- Introduces permissioned state machines to decompose complex distributed-system verification into modules with explicitly controlled dependencies. Although implemented in Go and verified in Rocq, its verified transactional storage system provides a strong methodological baseline for modular distributed-system verification in Verus.
- leaves open: The system does not establish transaction liveness or support reconfiguration, and its approximately 4,000 lines of implementation require approximately 42,000 lines of proof.
- quote: “PSM makes all dependencies between modules explicit using permissions, which limits the ways these modules can interact, and thereby reduces proof effort.”

## [VerusWeave: A Benchmark for Proof Repair in Concurrent Verus Programs](https://arxiv.org/pdf/2611.00287)

Pedro Ribeiro, Martim Afonso, André Vasconcelos, João F. Ferreira, arXiv, 2026

- Collects 75 focused verification tasks and 17 module-level variants involving atomic operations and tokenized state machines from four Verus projects. Evaluated agents achieve 75–85% success on isolated tasks but only 29–47% on module-level variants, suggesting that compositional proof complexity remains a significant obstacle.
- leaves open: The benchmark preserves existing implementations and specifications, samples only four projects, and does not yet cover weak-memory reasoning.
- quote: “These baselines suggest that coordinating multiple repairs within a module is harder than completing isolated proof gaps.”
