# Papers collected 2026-12-31: verified systems: async runtimes, distributed systems and shared documents on running code, the Rust standard library and unsafe code, and whether a spec says what people meant
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [The Illusion of Rust Safety: Detecting Modular Unsafe Functions with LLMs](https://mainarke.github.io/assets/papers/ccs26_xiang.pdf)

Xiang Cheng, Fan Sang, Yibin Yang, Hang Zhang, Sangdon Park, Xiaokuan Zhang, Taesoo Kim, ACM CCS 2026, 2026

- Identifies modular unsafe functions: functions that compile as safe Rust but can violate module-level invariants when composed with other APIs. Its COIN system combines LLM-based detection with proof-of-concept generation and evaluated 10,000 crates, identifying 26 previously unknown cases, with 14 developer confirmations and 10 CVE assignments.
- leaves open: COIN is a detector rather than a soundness proof, and its 63.7% precision and 80.4% recall leave substantial room for false positives and missed vulnerabilities.
- quote: “On evaluation of 10,000 randomly sampled Rust crates, Coin identified 26 unknown mufs with 14 developer confirmations and 10 CVE assignments.”

## [A Verified High-Performance Composable Object Library for Remote Direct Memory Access](https://guillaume.ambal.fr/doc/POPL12026/popl.pdf)

Guillaume Ambal, George Hodgkins, Mark Madler, Gregory Chockler, Brijesh Dongol, Joseph Izraelevitz, Azalea Raad, Viktor Vafeiadis, POPL 2026, 2026

- Introduces LOCO, a formally verified composable library for building distributed objects over RDMA, and Mowgli, a modular declarative verification framework independent of the underlying memory model. Demonstrates compositional construction of barriers, ring buffers, locks, and distributed key-value stores with competitive performance.
- leaves open: The verification excludes libraries depending on RDMA atomic read-modify-write operations, which are not covered by the underlying rdmatso memory model.
- quote: “We benchmark LOCO’s barrier and ring buffer objects and show that they outperform the highly-tuned OpenMPI implementations of the same objects.”

## [Feedback-guided Adaptive Testing of Distributed Systems Designs](https://www.usenix.org/system/files/conference/nsdi26/nsdi26spring_li_prepub.pdf)

Ao Li, Ankush Desai, Rohan Padhye, NSDI 2026, 2026

- Introduces Fest, a feedback-guided schedule-generation system for testing formal distributed-system models. It uses behavioral coverage and developer-specified scenarios to guide exploration, evaluating 94 model configurations across 19 distributed systems.
- leaves open: Fest performs model-based bug finding rather than exhaustive verification, so it cannot establish correctness for behaviors omitted from the model or schedules it does not explore.
- quote: “Our implementation in the P programming framework demonstrates significant improvements across 94 distributed system model configurations: up to 41× (1.5× average) improvement in behavioral coverage, 278× (15× average) improvement in scenario coverage, and 33% more bugs detected compared to existing methods.”

## [A Synthetic Reconstruction of Multiparty Session Types](https://sungshik.github.io/papers/popl2026.pdf)

David Castro-Perez, Francisco Ferreira, Sung-Shik Jongmans, POPL 2026, 2026

- Introduces a compositional type system that verifies individual processes directly against global protocol specifications represented as labelled transition systems. Avoids the traditional projection into local types while supporting more expressive protocols, with the framework mechanized in Agda and implemented as a VS Code extension.
- leaves open: Its guarantees apply to well-behaved labelled transition systems, so arbitrary protocol specifications are not covered.
- quote: “The entire framework, including all theorems and many examples, has been formalised and mechanised in Agda, and we have developed a prototype implementation as an extension to VS Code.”

## [Choose, Don't Label: Multiple-Choice Query Synthesis for Program Disambiguation](https://arxiv.org/pdf/2604.08792)

Celeste Barnaby, Danny Ding, Osbert Bastani, Işıl Dillig, PLDI 2026, 2026

- Introduces Socrates, an interactive synthesis system that resolves ambiguous programming intent through multiple-choice questions about high-level program behavior. Answers correspond to Hoare-style specifications, enabling users to distinguish semantic interpretations without manually labeling input-output examples.
- leaves open: Its evaluation covers four program-synthesis domains rather than large production systems or natural-language system requirements.
- quote: “In our experiments, Socrates achieved perfect accuracy across all tasks, whereas prior active learning methods failed on up to 36% of benchmarks.”

## [Consistent Updates for Scalable Microservices](https://cs.nyu.edu/~wies/publ/popl26_consistent_updates.pdf)

Devora Chait-Roth, Kedar S. Namjoshi, Thomas Wies, POPL 2026, 2026

- Formalizes consistency requirements for live updates to microservices and develops algorithms that guarantee clients do not observe inconsistent behavior when old and new service versions coexist. The approach exploits semantic properties of service actions, including commutativity, and establishes an impossibility result for semantically oblivious update methods.
- leaves open: The algorithms depend on semantic properties of service actions being available or established, leaving the automated discovery and validation of those properties open.
- quote: “We show that this is unavoidable, by proving that any semantically oblivious mixed-mode update method must allow inconsistencies.”
