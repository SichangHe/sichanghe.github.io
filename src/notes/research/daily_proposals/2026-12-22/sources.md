# Papers collected 2026-12-22: program verification, especially Verus and verified Rust systems
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [ReFlex: Verifying Real-World Distributed Systems in Rust through Refinement](https://arxiv.org/pdf/2612.17672)

Zihao Zhang, Zeyu Yang, Omar Chowdhury, Tianyin Xu, Shuai Mu, arXiv, 2026

- ReFlex uses ghost logs of semantic effects and refinement proofs in Verus to accommodate implementation optimizations such as batching and asynchronous I/O. Its evaluation covers components of six real-world distributed systems, demonstrating that verification can preserve existing performance optimizations.
- leaves open: The verification boundary excludes some unported components and the implementations of actual I/O wrappers, whose correctness is assumed through trusted contracts.
- quote: “During verification, we found 48 bugs (34 new), and the verified systems perform comparably to the originals.”

## [Lion: Modular Verification of Async Runtime Liveness](https://coladog.github.io/assets/lion-sosp26.pdf)

Ti Zhou, Zihao Zhang, Omar Chowdhury, Shuai Mu, SOSP, 2026

- Lion verifies the liveness of a Tokio-compatible Rust asynchronous runtime in Verus by reducing temporal reasoning to first-order reasoning over logical event logs. The verified runtime achieves at least 95% of Tokio's throughput across nine real-world workloads.
- leaves open: The liveness guarantees depend on environmental assumptions and client calling conventions, with portability to new operating-system environments requiring manual validation of those assumptions.
- quote: “For Lion, we establish the required correspondence between abstract log events and concrete runtime actions and prove that Lion satisfies the runtime liveness contract.”

## [Welder: Compositional Liveness Verification of Cluster Control Planes](https://tianyin.github.io/pub/welder.pdf)

Zhizhen Cathy Cai, Nikhil Date, Jiawei Tyler Gu, Cody Rivera, Tej Chajed, Oded Padon, Tianyin Xu, Xudong Sun, SOSP, 2026

- Welder introduces an open specification and compositional proof techniques for verifying interacting Kubernetes controllers using Verus. It demonstrates incremental control-plane verification by implementing and verifying three core Kubernetes controllers and a RabbitMQ controller.
- leaves open: Its CORE specification does not guarantee full behavioral equivalence with reference implementations or correctness of features omitted from the specification.
- quote: “CORE is an open specification that enables compositional verification: if two compatible sets of controllers each implement CORE, so does their composition.”

## [CortenMM: Efficient Memory Management with Strong Correctness Guarantees](https://web.cs.ucla.edu/~tamir/papers/sosp25.pdf)

Junyang Zhang, Xiangcan Xu, Yonghao Zou, Zhe Tang, Xinyi Wan, Kang Hu, Siyuan Wang, Wenbo Xu, Di Wang, Hao Chen, Lin Huang, Shoumeng Yan, Yuval Tamir, Yingwei Luo, Xiaolin Wang, Huashan Yu, Zhenlin Wang, Hongliang Tian, Diyu Zhou, SOSP, 2025

- CortenMM eliminates a redundant software-level memory-mapping abstraction and provides a verified transactional interface directly over hardware page tables. It is an important baseline for research that simultaneously reduces systems complexity, strengthens correctness guarantees and improves performance.
- leaves open: The deductive verification covers core MMU operations and locking protocols rather than the complete behavior of the operating system's memory-management subsystem.
- quote: “Our evaluation shows that the formally verified CortenMM outperforms Linux by 1.2× to 26× on real-world applications.”
