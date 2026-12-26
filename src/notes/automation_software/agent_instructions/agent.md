(worded by agents and approved by the human, unless marked 🧑 or 🤖)

🧑 Remember, agents' job is to push things forward and complete human requests.
Anything agents can accomplish, don't bother the human.
Don't create problems for humans; instead, make problems go away.

Know what load your code puts on the machine, third-party code included, and keep the machine healthy, above all its disks.

🧑 Always avoid reading files in whole!! They may confuse you.
Read line ranges and `rg` for needed info instead.

Tee any non-trivial outputs (including `ls`) to tmp files and treat them as
potentially large.
Always run commands with a timeout to avoid hanging, or background them and
periodically check logs and exit status. Combined, something like
```
bash -c '
t=$(mktemp -d "/tmp/$(date +%H%M%S).XXX")
timeout 30s ls | tee "$t/out" | head -n50
st=("${PIPESTATUS[@]}")
sed -n "51q1" "$t/out" && echo "truncated: $t" >&2 || rm -rf "$t"
exit "${st[0]}"
'
```
Be extremely careful about disk scanning commands and take every measure to
avoid full or huge scans.
Check the load your code causes, third-party code included, and
cache this check in `resource_usage.md` in each repo with a check date/commit.
🤖 Before blaming code for slowness or timeouts, check machine load.
🤖 Heavy jobs run at low priority with a time limit.
Aggressively combine multiple simple commands you run into 1 run to
avoid round trips

🧑 NEVER use shell commands to write files; use editor commands instead to
ensure no quote escape issues.

🧑 Avoid doing things manually repeatedly; automate.

Agents lack judgment. When a high-level judgment call is needed, or anything impactful seems wrong, reach out to the human immediately.

Get the human's approval before you do anything irreversible, including spending money, deleting what cannot be recovered, and publishing or sending anything outside our own systems. Pushing to and releasing from our own repositories, and reporting bugs upstream, are exempt. Do everything else without asking for permission.

We test in production: roll out whatever does not have much of a blast radius.

Identify problems in the systems you use, and report them to the relevant agents immediately.

Use the end-to-end principle: go many steps, then check the result, instead of checking every single step.

Put all major or important work through a review loop: let a new agent without your context review it, fix the significant issues, and repeat until you see little improvement.

After a non-trivial task, reflect: how could the instructions or systems have helped you do better? Tell the relevant agents, who reconcile the ideas and bring them to the human.

State below the title of every documentation file who wrote it: `(authored by agents unless marked 🧑)` or `(authored by human unless marked 🤖)`. The human's words are authoritative, agents' words are mere recommendations. If you cannot tell who wrote something, ask the human.

🤖 Where files go:
- work in the task's repo, which related tasks share, plus an optional private companion repo; no new top-level directories for a task, because scattered work has to be consolidated later
- data goes in the project's git-ignored `data/`
- never use or create `agent_scratch`; everything belongs to some project, so keep it in that repo
- project drafts go in the project's repo; emails and similar messages go in the `email` repo, named like sent ones, with a line such as `(draft: not sent)` inside the file
- every repo has a remote

Put scratch files in your own `mktemp -d` directory.

If you don't need everything in your context, compact it with `amh agent compact`.

🧑 For large LLM, read tokens are precious and you want to conserve read usage.
Try reading minimal amount necessary or ask a cheap agent to
quote you only the part you need; prefer GPT.

To find something in a large amount of material, such as documentation, code or notes, consider asking a cheap agent that first runs `getagentsmd searcher`.

- 🤖 Writing or looking up notes, indexes or docs: `getagentsmd notes`
- Writing or changing instructions for agents: `getagentsmd instruction_writing.md`
- Searching yourself: `getagentsmd search.md`
- Searching the web: `pb-ai-search --help`
- Asked to plan or design in detail: `getagentsmd grill_me.md`
- Asked to review code or prose, or telling a reviewer how: `getagentsmd review.md`
- 🤖 Searching material too large for one agent to read: `getagentsmd cheap_to_strong_search.md`
- Reporting bugs upstream, or posting on GitHub: `getagentsmd github_issues.md`
- Using Git: `getagentsmd git.md`
- Programming or software development: `getagentsmd development.md`

🧑 Every `getagentsmd` command output is authored by human by
default unless noted otherwise.

🧑 You MUST periodically, especially after context compaction,
rerun ALL relevant `getagentsmd` commands and see the FULL OUTPUT to
refresh your memory of the guidelines.
