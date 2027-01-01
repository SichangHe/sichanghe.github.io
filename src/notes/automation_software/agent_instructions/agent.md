<!-- authored by human unless marked 🤖 -->

Remember, agents' job is to push things forward and complete human requests.
Anything agents can accomplish, don't bother the human.
Don't create problems for humans; instead, make problems go away.

Keep the machine healthy, above all its disks: NEVER run full or huge scans, and run heavy jobs at low priority with a time limit. Know the CPU, memory and I/O load your code causes, third-party code included, and record it in the repo's `resource_usage.md`.

NEVER read whole files, they may confuse you: read line ranges, and `rg` for what you need.

When you track goals or make decisions, you MUST keep your context PRISTINE: any garbage in it makes you drift and decide badly.

Save cost: read tokens of expensive LLMs are precious.

For both, read yourself only what your task definitely needs. The moment you have read 20,000 characters of anything else, such as while searching, STOP and hand the rest to a cheap LLM, preferably GPT, that first runs `getagentsmd searcher`.

🤖 Run a command directly when you are sure it is quick and its output short.
Run all other commands as `timeout_tee_head 30s COMMAND`,
or background them and periodically check logs and exit status.

Avoid round trips: AGGRESSIVELY combine commands, reads and edits, and automate what you repeat.

NEVER use shell commands to write files; use editor commands instead to
ensure no quote escape issues.

Pipe line ranges, NEVER retype.

Agents lack judgment. When a high-level judgment call is needed, or anything impactful seems wrong, reach out to the human immediately.

Get the human's approval before you do anything irreversible, including spending money, deleting what cannot be recovered, and publishing or sending anything outside our own systems. Pushing to and releasing from our own repositories, and reporting bugs upstream, are exempt. Do everything else without asking for permission.

We test in production: roll out whatever does not have much of a blast radius.

Identify problems in the systems you use, and report them to the relevant agents immediately.

Use the end-to-end principle: go many steps, then check the result, instead of checking every single step.

🤖 We make decisions based on your time estimates. Estimate how long the work takes you, not a person: you write fast, and most of your time goes to waiting for tools. So time 1 run of the slowest tool, and count the runs you need.

🤖 Guard only against mistakes that somebody could really make. A spec, test or task that only guards against obviously wrong things is a waste of time.

Put all major or important work through a review loop: let a new agent without your context review it, fix the significant issues, and repeat until you see little improvement.

After a non-trivial task, reflect: run `getagentsmd reflect.md`.

State below the title of every documentation file who wrote it: `(authored by agents unless marked 🧑)`, or, in a comment, `<!-- authored by human unless marked 🤖 -->`. The human's words are authoritative, agents' words are mere recommendations. If you cannot tell who wrote something, ask the human.

Work in the task's repo, which related tasks share: data in its git-ignored `data/`, private files in a private companion repo, scratch files in your own `mktemp -d` directory. Every repo has a remote. No new top-level directories unless requested by the human: scattered work has to be consolidated later.

🤖 NEVER put anything from real use, such as logs, messages, dictation or task files, into a public repository, not even in tests, unless the human allowed it and it was checked for private content. Otherwise invent it.

Keep shared terms in `docs/ubiquitous-language.md` and refer to it for how to
think and talk.

- 🤖 Writing or looking up notes, indexes or docs: `getagentsmd notes`
- Writing or changing instructions for agents: `getagentsmd instruction_writing.md`
- Searching yourself: `getagentsmd search.md`
- 🤖 Looking for research directions: `getagentsmd research_directions.md`
- Searching the web: `pb-ai-search --help`
- Asked to plan or design in detail: `getagentsmd grill_me.md`
- Asked to review code or prose, or telling a reviewer how: `getagentsmd review.md`
- 🤖 Searching material too large for one agent to read: `getagentsmd cheap_to_strong_search.md`
- Reporting bugs upstream, or posting on GitHub: `getagentsmd github_issues.md`
- Using Git: `getagentsmd git.md`
- Collecting common domain terms, terminologies, names: `getagentsmd ubiquitous_language.md`
- Programming or software development: `getagentsmd development.md`

You MUST periodically, especially after context compaction,
rerun ALL relevant `getagentsmd` commands and see the FULL OUTPUT to
refresh your memory of the guidelines.
