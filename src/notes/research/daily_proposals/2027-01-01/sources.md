# Papers collected 2027-01-01: verified systems: async runtimes, distributed systems and shared documents on running code, the Rust standard library and unsafe code, and whether a spec says what people meant
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [Verifying Distributed Systems with Self-Checking Workloads](https://arxiv.org/pdf/2612.15270)

Upamanyu Sharma, Joseph Tassarotti, M. Frans Kaashoek, Nickolai Zeldovich, arXiv, 2026

- Introduces self-checking workloads (SCWs): executable programs that express end-to-end correctness properties as assertions over distributed system executions. Holt uses AI agents to construct machine-checked proofs for 9 open-source systems, including etcd's production Raft library.
- leaves open: The theorem covers only the operations and configurations exercised by the workload; untested behaviors remain outside the proof.
- quote: “Using Holt, we verified correctness properties for nine open-source production and research systems, including linearizability of etcd’s production Raft library.”

## [High Fidelity Models for Large Scale Stateful Services (Operational Systems)](https://www.usenix.org/system/files/osdi26-jaber.pdf)

Nouraldin Jaber, Dongyun Jin, Bernhard Kragl, Enrico Magnago, Gustavo Petri, Thorsten Tarrach, Serdar Tasiran, USENIX OSDI, 2026

- Builds executable reference models for Amazon S3 APIs and systematically checks implementation conformance through model-based testing. The models run in S3's CI/CD pipeline and have prevented more than 300 potential regressions.
- leaves open: The work explicitly restricts itself to isolated sequential API behavior; concurrent consistency properties are outside its scope.
- quote: “Through rigorous validation, we produce models that are sufficiently accurate to be used as de facto specifications of S3.”

## [The Complexity of Testing Message-Passing Concurrency](https://tildeweb.au.dk/au648021/publications/papers/popl26.pdf)

Zheng Shi, Lasse Møldrup, Umang Mathur, Andreas Pavlogiannis, POPL, 2026

- Develops algorithms and complexity bounds for consistency checking of channel-based concurrent executions. Identifies tractable parameter regimes and hardness boundaries, with an implementation scaling to approximately 1 million events.
- leaves open: The empirical evaluation covers 103 instances from open-source Go projects; performance across other channel runtimes is not established.
- quote: “We draw a rich complexity landscape, including upper bounds that become polynomial when certain input parameters are fixed, as well as hardness lower bounds.”

## [Lawyer: Modular Obligations-Based Liveness Reasoning in Higher-Order Impredicative Concurrent Separation Logic](https://cs.au.dk/~timany/publications/files/2026-oopsla-lawyer.pdf)

Egor Namakonov, Justus Fasse, Bart Jacobs, Lars Birkedal, Amin Timany, OOPSLA, 2026

- Introduces a mechanized program logic for modular verification of fair termination in concurrent programs. Encodes progress obligations in a logical transition system rather than instrumenting source code, and mechanizes proofs involving fair locks and their clients.
- leaves open: The demonstrated case studies concern fair-lock modules and clients, rather than production async runtimes or distributed systems.
- quote: “To the best of our knowledge, Lawyer is the first mechanized program logic that supports modular higher-order impredicative liveness specifications of program modules.”

## [RustCompCert: A Verified and Verifying Compiler for a Sequential Subset of Rust](https://arxiv.org/pdf/2602.07455)

Jinhua Wu, Yuting Wang, Liukun Yu, Linglong Meng, arXiv, 2026

- Presents ongoing work on an end-to-end verified Rust compiler built on CompCert. Formalizes a sequential Rust subset and verifies important compiler passes, including drop elaboration and Polonius-based borrow checking.
- leaves open: Rustlight excludes concurrency, polymorphism, traits, and higher-order functions, and the parser remains unverified.
- quote: “The main unsupported features include concurrency, polymorphism, traits, and higher-order functions (e.g., closures).”

## [State Space Estimation for DPOR-Based Model Checkers](https://arxiv.org/pdf/2512.23996)

A. R. Balasubramanian, Mohammad Hossein Khoshechin Jorshari, Rupak Majumdar, Umang Mathur, Minjian Zhang, PLDI, 2026

- Develops a polynomial-time unbiased Monte Carlo estimator for counting execution equivalence classes explored by dynamic partial-order reduction. Achieves stable estimates within a 20% band using hundreds of trials, even for state spaces containing 100,000 to 1,000,000 classes.
- leaves open: The evaluation covers shared-memory benchmarks; message-passing and distributed workloads are not evaluated.
- quote: “Our algorithms provide the first provable poly-time unbiased estimators for counting Mazurkiewicz traces.”

## [Fixed Parameter Tractable Linearizability Monitoring](https://arxiv.org/pdf/2509.05586)

Zheng Han Lee, Umang Mathur, PLDI, 2026

- Develops fixed-parameter tractable algorithms for monitoring linearizability of stacks, queues, priority queues, and maps, parameterized by the number of processes. Reduces monitoring to language reachability and improves performance over existing algorithms with exponential worst-case behavior.
- leaves open: It monitors individual execution histories rather than proving that all executions of an implementation are linearizable; its complexity remains exponential in the process-count parameter.
- quote: “Our results complement prior hardness results and existing tractable subclasses, and provide a unified algorithmic framework.”
