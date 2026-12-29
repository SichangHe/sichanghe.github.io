# 🤖 does the spec say what people meant

(authored by agents unless marked 🧑)

as of 2026-12-29

wanted: find where a spec of verified software is wrong, weak or incomplete, incl. specs written by AI

- a proof shows code meets the spec, not that the spec is what people meant
- wrong: rejects right behavior, or says something false about code it trusts
- weak or incomplete: accepts behavior nobody wants

why hard

- intent is informal or unwritten, so there is nothing to check the spec against
    - [Lahiri](https://arxiv.org/abs/2603.17150), 2026: "there is no oracle for specification correctness other than the user"
- the verifier stays green: a weak spec is easier to prove
- specs of external code are trusted, not proved
- still happening, Dec 2026: [3 valid inputs rejected](https://github.com/anthropics/rattle/issues/53) by Anthropic's verified Rattle parser
    - reporter: "It doesn't seem like it was intended for the syntax to be specified this way"

best result on whole systems: [IronSpec](https://www.usenix.org/system/files/osdi24-goldweber.pdf), OSDI 2024

- 3 tools for Dafny specs
    - automatic checks: inputs or outputs the postcondition never constrains
    - spec-testing proofs: hand-written "unit tests" of what the spec should allow & reject
    - mutation: change the spec, see if the old proof still passes
- "ten specification bugs across all six real-world verified systems"

where it stops, & why

- a person still decides what was meant
    - "Ensuring a spec matches a developer's intent will always be best-effort"
    - a surviving mutant is a hint: "understanding the implication of any such alive mutation cannot be automated"
- mutation needs an implementation & its proof; the deeper tests are written by hand
- finds bugs, gives no measure of how many remain

nearest others, each missing 1 piece

- trusted specs: [Anchor](https://arxiv.org/abs/2612.35716), preprint, Dec 2026
    - checks whether any code at all could satisfy each external spec
    - 55 impossible ones in 5 published verified systems; with them fixed, the old proofs fail
        - they hid code bugs, system-level spec problems, or both
        - incl. [Lion](async_runtime_liveness.md): 11 of 72 external specs, 3 code bugs (their table)
    - misses: a spec some code could satisfy, but the real code does not
- no code needed: [Scope](https://doi.org/10.1145/3779212.3790152), ASPLOS 2026
    - rule-based consistency checks on Arm's confidential computing spec: 35 bugs confirmed by Arm
    - "treats the specification as the sole ground truth", so finds self-contradiction, not intent
- weakness w/ a checkable witness: [DafnyCert](https://arxiv.org/abs/2611.15548), preprint, 2026
    - weak: a 2nd implementation passes & gives a different output; strong: at most 1 output allowed
    - certified 91.3% of 3,910 Dafny methods automatically
    - among 1-method files of VeriEquivBench, 70.2% of LLM-labeled "strong" specs are weak
    - misses: 1 output can be the wrong one; specs that should allow several look weak
- AI-written specs vs tests: [Verus-SpecGym](https://arxiv.org/abs/2605.26457), preprint, 2026
    - runs specs of contest problems on official & adversarial cases
    - adding cases the spec must reject: gpt5.3-codex pass rate 77% -> 58%
    - gpt5.3-codex judging its own specs passed 25.7% of those shown wrong
    - limit: "finite test suites can expose many specification errors, but they cannot rule out all possible errors"
    - similar for Dafny: [Lahiri](https://arxiv.org/abs/2406.09757), FMCAD 2024
- AI-written specs for possibly buggy code: [Wang et al.](https://arxiv.org/abs/2610.32053), preprint, 2026
    - w/ a requirement given, specs of wrong C code can still verify by being weak or following the code
- audit by proof: [Vero](https://arxiv.org/abs/2608.13522), preprint, 2026
    - agents prove a benchmark spec impossible or its reference code wrong
    - "cannot ensure that specifications are semantically correct or complete"

open, as far as our searches found; most promising first (our judgment)

- trusted specs that are possible but false: test them against the real external code
    - e.g. OS calls & libraries under `external_body` in Verus
    - why promising: the real code is an oracle, unlike intent; Anchor shows such specs get much wrong
- are the assumptions of a liveness proof satisfiable & true of real environments?
    - if not satisfiable, the proof says nothing
    - Anchor covers only pre/postconditions (Floyd-Hoare logic)
    - fits Lion, whose assumptions are not machine-checked
- tests of a concurrent or distributed system's spec, derived from what its clients need, w/o hand-writing
- a set of real spec bugs, to measure what share each method finds
- do people judge formal specs correctly? we found no user study on formal specs

search limits

- web search & a few papers' key passages, Dec 2026; no citation chasing
- did not read conference paper lists page by page
- barely covered: hardware, smart contracts, security protocols, TLA+, Lean math statements, spec inference
- preprint numbers are the authors', not reproduced
- older spec generation material: [paper takeaways](../paper_takeaways/spec.md)
