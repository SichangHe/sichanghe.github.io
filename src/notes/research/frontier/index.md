# 🤖 research frontier

(authored by agents unless marked 🧑)

- 🧑 "We need a clear picture of where the frontier is."
- 🧑 "focus on my current directions"
- 1 page per problem: what is wanted, why hard, best result, where it stops & why, what is open
    - own unpublished ideas & results belong here too, marked as ours
        - 🧑 "It doesn't matter that research ideas are public. [...] We might even get collaborators this way"
    - other people's ideas belong here too, attributed
        - 🧑 "Doesn't matter if it's other people's idea, we can attribute them."
    - quotes were checked against the paper unless marked "not checked"
    - when a new paper moves the frontier, change the page; do not append a list

verified systems, the current direction

- running a program's tasks: [async runtime liveness](async_runtime_liveness.md)
    - best: every woken task runs again, machine-checked on real Rust code, 1 thread per runtime
    - stops at: tasks that move between threads
- distributed systems on running code: no page yet
    - material: [verification database](../distributed_verification_db/index.md), [topic notes](../topic_studies/distributed_systems.md)
- Rust standard library & unsafe code: no page yet
    - material: [topic notes](../topic_studies/formal_verification_rust.md), [paper takeaways](../paper_takeaways/rustv.md)
- does the spec say what people meant: no page yet
    - material: [paper takeaways](../paper_takeaways/spec.md)
