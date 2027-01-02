# Papers collected 2027-01-02: verified systems: async runtimes, distributed systems and shared documents on running code, the Rust standard library and unsafe code, and whether a spec says what people meant
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [Trace-Guided Synthesis of Effectful Test Generators](https://www.cs.purdue.edu/homes/bendy/papers/clouseau/clouseau.pdf)

Zhe Zhou, Ankush Desai, Benjamin Delaware, Suresh Jagannathan, PLDI 2026, 2026

- Introduces Clouseau, which uses under-approximate trace specifications to synthesize property-based test generators for effectful APIs, databases, and distributed protocols. Its evaluation includes real-world distributed systems and database transactions.
- leaves open: Its effectiveness depends on user-supplied uHat specifications; weakening these specifications can cause timeouts and generate tests misaligned with intended behavior.
- quote: “In both settings, the generators synthesized by Clouseau are significantly more effective than the default testing strategy, and are competitive with state-of-the-art, handwritten solutions.”

## [A Separation Logic for Parallel Time Complexity with Work and Span Credits](https://arxiv.org/pdf/2607.11582)

Alexandre Moine, Sam Westrick, Joseph Tassarotti, ICFP 2026, 2026

- Introduces Parcas, a mechanized separation logic for proving both work and span bounds in fork-join parallel programs. Case studies include parallel prefix sums, merge sort, and a concurrent Treiber lock-free stack.
- leaves open: The current model supports fork-join parallelism; extending it to futures and general concurrency is explicitly left for future work.
- quote: “We demonstrate Parcas on several case studies, including parallel prefix sums, parallel merge sort, and a variant of Treiber’s lock-free stack that mixes concurrency with parallelism.”

## [Raw Pointers, Refined: Agentic Verification of Unsafe Rust](https://arxiv.org/pdf/2612.20917)

Stefan Weigl-Bosker, Ryan Fanchiotti, Kristofer Gaudel, Nico Lehmann, Ranjit Jhala, Evan Johnson, arXiv, 2026

- Introduces Centrifuge, which uses AI agents to generate Flux refinement contracts for raw-pointer operations in Rust core and alloc. Across 17 low-level crates, it checks 4,481 of 4,891 functions and identifies 12 bugs.
- leaves open: The approach primarily addresses spatial memory safety; Flux cannot express some shared-memory concurrency and reference invariants, leaving some functions trusted or unverified.
- quote: “Finally, we evaluate Centrifuge on 17 low-level crates, where it verifies 91.6% of 4,891 functions and pinpoints twelve bugs, showing that agentic endogenous verification is a practical way to prevent classes of memory safety errors at compile time.”

## [Bounding Byzantine Impact in Open CRDT Systems](https://cbaquero.github.io/web/pdf/albouy2026-bounding-byzantine-impact-papoc-authorversion.pdf)

Timothé Albouy, Carlos Baquero, Abel Dantas, Antonio Fernández Anta, Davide Frey, Francisco Maia, César Sánchez, PaPoC 2026, 2026

- Introduces bounded Byzantine CRDTs, using proof-of-work costs proportional to the semantic impact of updates. This bounds cumulative adversarial influence even across Sybil identities and applies to collaborative editable documents.
- leaves open: The examples assume a single datatype and CRDT instance; sufficiently resourced adversaries can still cause proportionate harm, and proof-of-work imposes costs on honest participants.
- quote: “We introduce bounded Byzantine CRDTs, a rate-limiting framework for CRDTs in which each update carries an associated cost that limits the influence of adversarial operations relative to the resources they expend.”
