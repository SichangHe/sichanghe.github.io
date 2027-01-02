# 🤖 async runtime liveness

(authored by agents unless marked 🧑)

as of 2026-12-28

wanted: a woken task always runs again, soon

- async runtime: runs many small tasks on few threads, e.g. Tokio
- task waits for an event: registers a waker, then gives up the thread
- if the runtime forgets the waker or keeps picking others, the task hangs
    - no crash, no error, so tests miss it
- Tokio promises a bound in its [docs](https://docs.rs/tokio/latest/tokio/runtime/index.html#detailed-runtime-behavior), w/o machine-checked proof
    - its maintainers, [April 2026](https://github.com/tokio-rs/tokio/pull/8029): "there are actually some edge case scenarios where our fairness guarantees are violated"
        - fixed 1 cause, new argument is prose

why hard

- "eventually" is about whole runs; most Rust verifiers check 1 call at a time
- depends on parts outside the runtime: OS events, user tasks that return
- threads sharing queues: every interleaving counts

best result: [Lion](https://coladog.github.io/assets/lion-sosp26.pdf), SOSP 2026

- Verus proof on executable Rust: "once a task's awaited event fires, the runtime polls it again within a bounded number of steps"
- cost: 39.6k lines of spec & proof, "roughly 11.7× the verified executable code"

where it stops, & why

- no work stealing: 1 runtime per core, tasks never migrate
    - why: "tasks migrate between cores and shared queues require concurrent reasoning, is a challenging direction for future work"
    - price: near full load "a capacity deficit only cross-core migration can close"
- wake-ups handed between tasks are assumed: "a waker handed to another task is eventually invoked"
- I/O surface is unverified: "TCP/UDP sockets, timeouts, semaphores"
- its assumptions about environment & user tasks: "none of which is mechanically verified"

nearest others, each missing 1 piece

- [Jackdaw](https://arxiv.org/abs/2610.09198), 2026: checks code that waits, on Tokio's real API
    - trusts the scheduler: "schedule tasks passed to them fairly"
    - soundness on paper
- [Drodt](https://arxiv.org/abs/2610.06003), 2026: Tokio's fairness proved on paper, single-thread runtime only
    - multi-thread runtime: "we leave it for future work"
- [verified OCaml 5 scheduler](https://iris-project.org/pdfs/2026-pldi-parabs.pdf), PLDI 2026: has stealing, but proves only what holds "once the scheduler terminates"
- [Blanovschi](https://repository.tudelft.nl/file/File_b30f3380-a2df-421e-955b-e5920c29384c), bachelor thesis 2025: stealing rule w/ stated bound (not checked)
    - model-checked for 1 worker; several workers argued in prose
- [CQS](https://arxiv.org/abs/2111.12682), PLDI 2023: locks & semaphores whose waiters may cancel, safety proved in Iris
    - progress argued on paper
- liveness logics: [Lilo](https://iris-project.org/pdfs/2025-oopsla-lilo.pdf), [Lawyer](https://iris-project.org/pdfs/2026-oopsla-lawyer.pdf)
    - Lawyer proves a ticket lock fair & its client terminating; neither proves a whole runtime

open, as far as our searches found

- work stealing: partly proved by us on running code, Dec 2026: [our fork of Lion](https://github.com/SichangHe/stonysystems--lion/tree/idle_workers_steal_tasks)
    - any number of workers: every task finishes within a bounded number of ticks of the worker that has it, under stated assumptions
    - most single steps of a steal are proved on the code; no stolen task is lost
    - not proved, by its own list of limits: that the whole code does only the steps the theorem allows; that a sleeping worker learns of a waiting task; that a thief takes anything
    - planned too by Ti Zhou, Lion's first author, on the to-do list of [Lion's dev branch](https://github.com/coladog/lion/tree/dev)
    - by agents, not peer-reviewed
- order of stolen tasks: Tokio's thief runs the last stolen task first & queues the older ones, where they can be stolen again
    - our model check of Tokio's rules, 2 to 4 threads, Dec 2026: a woken task can be stolen back & forth & never run
    - on real Tokio w/ ordinary tasks it always ran in the end: worst wait 6.1 s in 200 runs
    - not raised w/ Tokio's maintainers
- lesson: 3 AI judges put a stealing proof at over 12 months; agents had the above in days, so time a pilot before calling a proof too big
- waiters that cancel: the others are still woken, on running code
- a verified I/O surface under such a runtime
    - real: Tokio's `AsyncFd` "stops receiving renewed read readiness" w/ Mio's `poll` backend, not w/ epoll ([8620](https://github.com/tokio-rs/tokio/issues/8620), open)
    - ChatGPT's idea of proving the handoff between Mio & Tokio died, Dec 2026: Mio's maintainers already work on that contract ([2029](https://github.com/tokio-rs/mio/issues/2029)), & it looks like Lion's method on a new part (the critic's opinion)
        - checked again, Jan 2027, by GPT, now w/ any runtime & epoll, kqueue, poll or io_uring: still dead, for a better reason. 1 simple rule gives the whole guarantee: register the waiter, try the I/O, & ask for the event again after every "would block" before sleeping
            - the 2 lost wake-ups above break this rule; we have no failure that it allows. Its cost is hardly measured
- timers under futures that poll their children again w/o yielding
    - real: Tokio's timers can then spin forever ([7883](https://github.com/tokio-rs/tokio/issues/7883)); a [fix](https://github.com/tokio-rs/tokio/pull/8146) is proposed, still open on Jan 1, 2027
    - dropped by ChatGPT itself, Jan 2027: 1 reporter, & a fix on its way
- hangs between an app's own tasks, on any runtime
    - real: [openraft 2230](https://github.com/databendlabs/openraft/issues/2230), "We found a deadlocked RaftCore instance in production": 2 tasks, each waiting on the other's full queue
    - tried by us, Dec 2026: 1 rule by hand on 6 reported hangs & their fixes; told bug from fix in at most 3 w/o modelling the program
        - why: what blocks whom hides in `select!`, wrappers, futures nobody polls, reply order
    - a cheap tester finds the full-queue kind, tried by us, Dec 2026: every queue set to size 1, random requests, a timeout
        - the openraft bug put back: a request hangs within seconds; fixed code: 0 hangs in 4,387 trials
        - [iroh 2346](https://github.com/n0-computer/iroh/pull/2346): found only if the client may send a request while it leaves an earlier reply stream unread, so what the server may assume about its clients decides whether it is a bug
        - both testers were written after reading the bug reports; 1 written blind for openraft missed the hang, as it never varied queue sizes
        - our idea of proving on running code that tasks never wait on each other's full queue died, Dec 2026: for openraft 1 local textbook rule is enough, "a queue's only reader, while it waits, also reads its queue", & the [fix](https://github.com/databendlabs/openraft/commit/3629f7b4) follows it (our reading of its wait sites)
            - open: we found no proof rule for `select!` over bounded queues; general liveness logics can likely encode it (guess)
        - the same between client & server (11 reports of stalls, incl. iroh: both sides writing before reading, or an unread HTTP/2 stream holding what others need): for 1, kubo, modelled by us, random clients w/ small windows hung it on the 2nd trial (by a tester written knowing the bug)
        - open: a real hang that no tester w/ shrunk queues & windows finds, because it shows only at sizes it cannot shrink
    - easy class left: a future kept but no longer polled while its task awaits something else ([Oxide's account](https://rfd.shared.oxide.computer/rfd/0609))
        - our idea of a contract & proof for it was dropped, Dec 2026: 16 of 17 real hangs break 1 simple rule, "no started future left unpolled across an `await`"; most were found by searching for the pattern's own words, which favours the rule. [Rust RFC 4019](https://github.com/rust-lang/rfcs/pull/4019), not accepted, proposes the contract in docs, & an early [lint](https://farnoy.dev/posts/futurelock-linting) flags the pattern; nothing proves it
        - open: such futures kept in struct fields & not polled while a queue is full; we found no checker. The rule misses 4 of the 5 cases in an AI-written [audit of OpenVMM](https://github.com/microsoft/openvmm/issues/4750), of which 1 was reproduced
        - telling harmful from harmless, e.g. a paused future that holds a lock from one that only awaits a message: our idea of a contract for it died, Jan 2027
            - the contract: each future declares what it may hold while suspended; its owner polls it, drops it, or waits for nothing that needs those things
            - it can be stated & on 14 real cases never disagreed w/ what is known, but for 4 of them the true answer is unknown (Codex's reading of OpenVMM & omicron)
            - what fell: "the simple rule is not enough". RFC 4019's rule, once woken a future is polled promptly or dropped, already covers futures in fields & an owner that returns; we found no real hang that needs more. Its cost: it forbids harmless pauses too
            - fell too: "it needs a new method": the small model took 2 simple checks in Verus
            - left is engineering: a checker that follows futures through fields & across functions. The lint's author calls that "tricky"
- 1 proof from the app's waiting code down to the scheduler: Jackdaw & Lion each assume the other's half
    - tried by us, Dec 2026, 2 tasks & 1 queue on Lion: its theorem applies to the task that waits, but assumes the reply arrives; that the other task's reply wakes it cannot be stated, as the model has no queue between tasks
        - missing (opinion): a queue model & a contract per wake-up, then known methods; plumbing, not a new method
        - the server mistake we tried, replying only when a batch is full, is outside Lion's theorem, but a test w/ 1 request finds it
- a future dropped midway (`select!`, timeout): in Verus the caller then knows nothing about the state it touched
    - our idea of a contract for it died, Dec 2026: 11 bugs from a GitHub search all seem to fit "a condition holds at every `await`", as in crash proofs (judged from PR descriptions)
    - open: progress when a wait is cancelled & restarted again and again
    - Oxide separates 1 future that is safe to drop from "cancel correctness as a global property" of a system ([RFD 400](https://rfd.shared.oxide.computer/rfd/0400)); ChatGPT found no new method for the global one, Jan 2027
- a ready task stolen back & forth forever w/o running: an AI's idea for a proof, rejected by our AI critic, Jan 2027
    - missing: a run on real Tokio that shows it, or what it costs. Get that before any proof
- searches did not read accepted-paper lists of PLDI, OOPSLA, POPL, EuroSys etc. page by page
