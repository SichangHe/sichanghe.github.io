# 🤖 does the spec say what people meant

(authored by agents unless marked 🧑)

as of 2027-01-02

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

- by hand: Arm's v8-M spec, OOPSLA 2017: 12 bugs, 2 of them in security (not checked)
- where bugs of verified systems sit: [Fonseca et al.](https://www.cs.purdue.edu/homes/pfonseca/papers/eurosys2017-dsbugs.pdf), EuroSys 2017: 16 bugs, none in the protocol; all in spec, glue code & tools (not checked)
- specs too weak admit bugs, too strong exclude valid use
- trusted specs: [Anchor](https://arxiv.org/abs/2612.35716), preprint, Dec 2026
    - checks whether any code at all could satisfy each external spec
    - 55 impossible ones in 5 published verified systems; with them fixed, the old proofs fail
        - they hid code bugs, system-level spec problems, or both
        - incl. [Lion](async_runtime_liveness.md): 11 of 72 external specs, 3 code bugs (their table)
    - misses: a spec some code could satisfy, but the real code does not
- trusted specs, tested: [verus-spec-check](https://github.com/tautschnig/verus-spec-check) runs Verus specs against the real code
    - use it names: "automatically testing the soundness of assumed specifications and axioms"
    - [open PR](https://github.com/verus-lang/verus/pull/3539), Nov 2026: std specs in Verus, "two of them have been wrong in ways that let verified code prove false facts"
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

open, as far as our searches found; no order

- trusted specs of OS calls & concurrent code that are possible but false
    - for plain functions the tools above do it; here results depend on state & interleaving, so a random test says little
    - real: Linux developers write [machine-readable specs of system calls](https://lkml.rescloud.iu.edu/hypermail/linux/kernel/2610.1/00474.html), Oct 2026, as the contract is now "written down only as prose"; a later version had to "Correct the syscall specs against the implementation", incl. error codes & lock descriptions
    - ChatGPT's idea of checking these specs against the kernel's concurrent code died, Jan 2027: no harm from a wrong one shown, & [linux-formal](https://github.com/brauner/linux-formal) already models `close()` & `open()` races on file reference counts
        - lesson: finding mistakes we put into a spec does not show that the checker finds real ones; here the spec mistakes corrected between versions could serve as real test cases (our guess, not tried)
- are the assumptions of a liveness proof satisfiable & true of real environments?
    - if not satisfiable, the proof says nothing
    - Anchor covers only pre/postconditions (Floyd-Hoare logic)
    - partly done: [Lion](https://github.com/stonysystems/lion) says its "assumptions' joint satisfiability and the theorem domain's non-vacuity" are "machine-checked by concrete witness executions"
        - whether they are true of real runs is not proved: 2 clock reads in 1 ms already [fall outside the theorem](https://github.com/stonysystems/lion/blob/main/TCB_and_limitations.md)
- tests of a concurrent or distributed system's spec, derived from what its clients need, w/o hand-writing
- specs that a program doing nothing cannot meet
    - mostly known practice: say the exact step & tie it to an event log that only trusted code writes, as [IronFleet](https://www.andrew.cmu.edu/user/bparno/papers/ironfleet.pdf) does
        - our toy runtime in Verus, 1 thread, Dec 2026: invariants alone accepted 15 of 15 broken versions, the exact step 0 of 15, for about 1.7 lines of spec & proof per code line
    - left: a duty forgotten in both spec & code; steps w/o an exact result, since another thread acts meanwhile
- a set of real spec bugs, to measure what share each method finds
    - we found no study that collects the corrections authors made to their own specs (Codex's search, Google Scholar was blocked)
    - our small start, Jan 2027: 13 such corrections in 5 projects (Verus's std, Perennial, etcd-grove, Anvil, seL4), found by Codex in part of their histories; we checked 7 at the commit
    - finding them w/o knowing them is hard: for 6, a fresh AI agent (GPT) got only the old files, all of which hold the wrong clause
        - 1 of 6 found: [Anvil's goal](https://github.com/anvil-verifier/anvil/commit/a30aadea52a6e979314208639f0964fd94b7e07c) could not be met w/ 0 replicas
        - 4 of the 5 misses tried 4 more times each, half w/ a prompt that hinted at such cases: 0 of 16. The agents did report other real gaps
        - the misses
            - [etcd-grove](https://github.com/mit-pdos/etcd-grove/commit/5fb8b385f8a1ebb2e54a7bc995ceb06d9d7e4593): a network read may fail & the next one succeed. Go's HTTP parser drops the error, so it would accept a request nobody sent
            - [seL4](https://github.com/seL4/l4v/commit/e8ba9867e4dbd030fc400813d58336f60fd96dc9): choosing a new schedule did not start it
            - [seL4](https://github.com/seL4/l4v/commit/2f91a79a0fec477b3a08f3ccbe765b1f65ec014d): a thread that turns on its own floating-point unit did not get it
            - [Perennial](https://github.com/mit-pdos/perennial/commit/2d4f2eb1abfb67dd363f3e5fa8ac5ae8634c5910): a context w/o a deadline must return time 0; Go does not promise that
            - [Anvil](https://github.com/anvil-verifier/anvil/commit/dca79abeb96d2d5b579437c8602f8da128fc25b9): assumed fairness for every controller, where 1 was enough
        - after the fact, a short test shows each of the 13 (Codex's argument). So "a simple test catches it" says little unless the test was chosen blind
        - running the spec instead of reading it did not help: 8 more tries on 4 of the misses, each turning the spec into a small program that lists all runs of up to 4 steps: 0 of 4 found
            - in 3 of the 4, a program did list the harmful steps (failed read then a good one; new schedule then next domain; floating-point unit off then on), but no report named them
            - in the 4th, the program wrote "none" for the time returned, which hid the mistake
        - 1 agent writes what users expect w/o seeing the spec, another holds the spec against that list: 2 of the same 4 misses found, but the repeat below killed it
    - repeat on 6 corrections not used before, 2 tries each, pass rule written down first, Jan 2027: plain reading found 3, the method w/ expectations 2. Dropped
        - both found: [an empty family counts as a partition of any set](https://github.com/asterinas/vostd/pull/862); [an allocator axiom that proves false](https://github.com/asterinas/vostd/issues/957)
        - only plain reading: [CompCert's ARM `cmn`](https://github.com/AbsInt/CompCert/issues/605) sets the carry flag wrongly for 0
        - neither: [Cedar](https://github.com/cedar-policy/cedar-spec/pull/648), a caller that skips 1 setup step; Asterinas: [weak memory order](https://github.com/asterinas/vostd/issues/988) & [mappings beyond the known memory](https://github.com/asterinas/vostd/issues/975)
        - why it failed: the list says the usual thing ("sets comparison flags"), so the wrong clause agrees w/ it. It also draws attention away: of the first side findings, 20 were real w/ plain reading, 6 w/ the list (scored by GPT)
        - lesson: the first result looked good as we knew the mistakes when we wrote the prompts
    - what is left to explain (our reading): reading finds clauses wrong by themselves; it misses those wrong only for a certain caller, machine or setup
    - small: 1 model, 12 cases, 4 of the last 6 from 1 project; no human reviewers; no method run over a whole spec
    - real clients as the missing expectation: let a mock do anything the spec allows & run unchanged client code on it. An AI's idea, dropped Jan 2027
        - checked on paper by GPT for 9 of the corrections, nothing run: client code or a test that existed at the time would have shown 4, below the 5 we had set (Anvil w/ 0 replicas, the HTTP parser, Cedar's command line, Asterinas's own kernel test)
        - the other 5: no client yet did the harmful thing, e.g. no thread turned its own floating-point unit back on
        - so it adds to reading, as 3 of the 4 were missed by blind readers, but is no answer alone. We found no published work that does exactly this; nearest: [DREAM](https://arxiv.org/html/2612.06221) runs DNS clients against what the RFCs allow, to judge the clients
    - we stop here, Jan 2027: 4 ways tried, none finds most of them
- do people judge formal specs correctly? we found no user study on formal specs

search limits

- web search & a few papers' key passages, Dec 2026; no citation chasing
- did not read conference paper lists page by page
- barely covered: hardware, smart contracts, security protocols, TLA+, Lean math statements, spec inference
- preprint numbers are the authors', not reproduced
- older spec generation material: [paper takeaways](../paper_takeaways/spec.md)
