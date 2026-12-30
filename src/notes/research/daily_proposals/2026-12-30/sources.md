# Papers collected 2026-12-30: verified systems: async runtimes, distributed systems and shared documents on running code, the Rust standard library and unsafe code, and whether a spec says what people meant
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [CULPA: Universal Detection of Memory-Safety Bugs in Unsafe Rust Through the Lens of Safety Requirements](https://www.usenix.org/system/files/usenixsecurity26-chen-hung-mao.pdf)

Hung-Mao Chen, Bo Lu, Xu He, Xiaokuan Zhang, Kun Sun, USENIX Security 2026, 2026

- Transforms Rust standard-library safety requirements into compositional executable predicates and uses memory-segment tracking and requirement graphs to analyze unsafe code. Its evaluation of the top 1,000 Rust packages uncovered 55 previously unknown memory-safety bugs, 29 confirmed by developers.
- leaves open: It requires manually authored and refined specifications for standard-library unsafe APIs and excludes FFI, logic errors, runtime panics, and multi-threaded interactions.
- quote: “CULPA uncovers 55 previously unknown (zero-day) memory-safety bugs, 29 of which have been confirmed by developers.”

## [Rusted Types: Static Detection of Rust Type Confusion Bugs](https://seclab.cse.cuhk.edu.hk/papers/icse26-DeRust.pdf)

Zeyang Zhuang, Wei Meng, Michael R. Lyu, ICSE 2026, 2026

- Introduces DeRust, a static analyzer that tracks interprocedural data flows from unsafe type conversions, including pointer casts and transmute, to sensitive operations. It reports 54 previously unknown bugs across the top 1,000 Rust packages, with 13 RustSec IDs assigned.
- leaves open: DeRust lacks pointer analysis, which may miss execution paths, and leaves FFI-boundary type conversions and dynamic validation for future work.
- quote: “Our evaluation shows that DeRust can detect all the type confusion bugs in the benchmark datasets, and further helped report 54 previously unknown bugs in the top 1,000 Rust packages with 13 RustSec IDs assigned.”

## [A Verified Parallel Scheduler for OCaml 5](https://iris-project.org/pdfs/2026-pldi-parabs.pdf)

Clément Allain, Gabriel Scherer, PLDI 2026, 2026

- Presents Parabs, a mechanized verification of a realistic work-stealing scheduler for OCaml 5 using Iris and Rocq. It also verifies the Chase-Lev deque and introduces new prophecy-variable abstractions for reasoning about future-dependent linearization points.
- leaves open: The proof covers Zoo's supported subset of OCaml 5, and the performance evaluation uses a small benchmark suite rather than production-scale workloads.
- quote: “We provide basic benchmarks demonstrating that its performance is on par with other schedulers from the OCaml ecosystem.”

## [It Takes Two to Entangle](https://rabbitwhite1.github.io/projects/entangle/paper.pdf)

Zhanghan Wang, Ding Ding, Hang Zhu, Haibin Lin, Aurojit Panda, ASPLOS 2026, 2026

- Introduces Entangle, a static verification system that checks whether distributed deep-learning implementations refine their sequential reference models. It uses iterative rewriting and equality saturation, evaluates on GPT and Llama-3, and provides actionable bug-localization information.
- leaves open: Its evaluation omits data parallelism and pipeline parallelism because the graph-capture frontend cannot expose the required computation graph structure.
- quote: “Our approach can scale to today’s large models and deployments: we evaluate it using GPT and Llama-3.”
