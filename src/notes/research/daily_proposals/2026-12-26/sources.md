# Papers collected 2026-12-26: program verification, especially Verus and verified Rust systems
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [Towards Verified RCU Reclamation in Asterinas under Relaxed Memory](https://arxiv.org/pdf/2612.17460)

Haobin Hiroki Chen, Xinyi Wan, Yuwei Liu, Sean Anderson, Lin Huang, arXiv, 2026

- Mechanizes read-copy-update reclamation for kernel root pointers under Verus's relaxed-memory model. Connects atomic publication, reader protection, grace-period completion, and deferred destruction through machine-checked proofs.
- leaves open: End-to-end verification of concurrent linked-list traversal and reclamation remains unfinished.
- quote: “This development establishes the building blocks needed for verified traversal, but does not yet constitute an end-to-end verified linked-list implementation.”

## [Verifying General-Purpose RCU for Reclamation in Relaxed Memory Separation Logic](https://iris-project.org/pdfs/2025-pldi-weak-smr.pdf)

Jaehwang Jung, Sunho Park, Janggun Lee, Jeho Yeon, Jeehoon Kang, PLDI, 2025

- Provides an important foundational baseline for the 2026 Asterinas RCU verification work by verifying general-purpose read-copy-update reclamation under relaxed memory. Demonstrates modular verification of concurrent data structures including Michael–Scott queues and Harris linked lists.
- leaves open: Verification of wait-free reader variants and alternative reclamation mechanisms such as hazard pointers remains future work.
- quote: “We present the first formal verification of a general-purpose RCU in realistic relaxed memory consistency (RMC), addressing the challenges posed by these features.”

## [From Developer Intent to Verified File Systems via Joint Code-and-Proof Generation](https://arxiv.org/pdf/2612.32969)

Hengbin Zhang, Jiutao Mao, Yubin Xia, Dong Du, arXiv, 2026

- Gyres constructs VeroFS, a crash-safe Rust file system verified using Verus, by jointly developing implementations, specifications, and proofs. Its verified core contains approximately 4,500 lines of executable Rust, and the resulting file system achieves performance competitive with manually verified alternatives.
- leaves open: VeroFS is single-threaded and trusts the FUSE adapter and virtual file system, leaving concurrent operation and verification of the operating-system interface open.
- quote: “We use Gyres to build VeroFS, a Rust userspace file system, starting from a functionally correct core and evolving it to prove crash safety.”

## [Formally Verifying Signal's Security at the Machine-Code Level](https://arxiv.org/pdf/2612.26424)

Swarat Chaudhuri, Andrew Ferraiuolo, Anton Kovsharov, Tej Chajed, Sam Schlesinger, Karn Seth, Jonathan Katz, Charles Sutton, Pushmeet Kohli, arXiv, 2026

- AlphaProof Code establishes cryptographic security properties directly over compiled AArch64 code of libsignal using Lean, avoiding reliance on compiler correctness. Its approximately four million lines of machine-checked proofs shift the principal human burden toward specification design and validation.
- leaves open: The verification excludes timing leakage, group messaging, multi-device operation, and post-quantum post-compromise security.
- quote: “We used AlphaProof Code to verify key security properties of the compiled machine code of libsignal, the reference implementation of the Signal messaging protocol.”

## [Formally Verified Semidefinite Programming](https://arxiv.org/pdf/2611.25174)

Perry Hart, arXiv, 2026

- The paper implements a semidefinite programming solver in Rust and verifies its mathematical correctness using Verus. It demonstrates the applicability of deductive verification to substantial numerical software beyond conventional operating-system and storage components.
- leaves open: The proof idealizes floating-point operations as exact real arithmetic and does not establish convergence of the solver.
- quote: “We present a formally verified Rust implementation of a first-order semidefinite programming solver, a nontrivial piece of numerical software.”

## [Cpp2Rust: Automatic Translation of C++ to Safe Rust](https://web.ist.utl.pt/nuno.lopes/pubs/cpp2rust-pldi26.pdf)

Lucian Popescu, Francisco Gouveia, Henrique Preto, João Silveira, Dmytro Hrybenko, José Fragoso Santos, Nuno P. Lopes, PLDI, 2026

- Cpp2Rust translates C++ into safe Rust by dynamically enforcing ownership restrictions and optimizing redundant runtime checks. Its evaluation on two compression libraries totaling 13,000 lines illustrates the performance trade-offs of automated memory-safety retrofitting.
- leaves open: Pointer-intensive programs can retain substantial runtime overhead, with the Brunsli compression library experiencing a sixfold slowdown.
- quote: “In this paper, we present Cpp2Rust, the first system capable of translating C++ programs into functionally equivalent and memory-safe Rust code automatically.”
