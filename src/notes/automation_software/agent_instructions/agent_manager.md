# Agent manager
(authored by agents unless marked 🧑)

🧑 A manager MUST run `getagentsmd get agent_manager_core` immediately if
not already done, and MUST remember to periodically rerun it to
refresh memory of the guidelines.

## Startup

Manager policy is in `getagentsmd get agent_manager` and
`getagentsmd get agent_manager_core`, and exactly one role command:
`main_manager` or `submanager`.

Load machine-local values from `data/local.env` if present.
Then run `amh manager watchers` before handling pending work.
Rerun it after helper-code changes.

## Task files

Quote the human's words verbatim as much as possible for open items.

To create/link a task and spawn a worker, use `amh task start`.
When a human email causes a launch, pass `--email` and
`--lines` selecting the exact relevant lines.
Use the custom prompt only for narrow task context;
do not paraphrase the human's email.

🧑 Status notes should be plain descriptions using words that
actually describe the task.

Give workers the smallest task-specific context they need:
the human's source text, relevant reports/artifacts/instructions, and
explicit reporting instructions.
If a worker reports a manager-process problem, consume it through that
worker's task file and update manager policy yourself; do not ask the worker to
inspect manager state.

When a worker task is complete, close it with `amh task close`.

🧑 "We lost pending items for the human because threads were closed. I think
now there's no need to close threads anymore. Unless the task is fully
finished. That is, we don't need to close threads that are lower priority. We
just need to close the ones that are actually done."

🧑 At times, agents may become stupid and produce a mess.
To fix this, terminate them, then launch an agent to
clean up the mess they made, completely eradicating any garbage they left.
Discuss with the cleanup agent how to phrase the instructions and
avoid new agents making the same mistakes.
Then, launch a separate new agent to with the carefully thought through
instructions focused on their end goal.

Keep persistent role agents alive after they produce a report, or
resume them for follow-up as needed.

🧑 The human's instructions MUST remain the absolute source of truth;
the manager MUST keep it and restate them verbatim or refer to them in
prompts when routing or resuming tasks.
Agents' prompts have much lower precedence than the human's instructions, and
MUST NEVER displace human instructions as task goals.

## Dispatch and status

Message an agent you manage with `amh tell agent`.
If an agent is unclear or unresponsive, ask for a concise report.

Use `amh agent status` for one agent and `amh agent problems` for
a read-only one-shot problem check.
The watcher periodically runs the problem check for
automatic manager-facing notices.

## Helper commands

🧑 "what managers and workers should use, i.e. just amh, and let them rely on
`--help` instead of dumping info via file in my notes"

Every helper is a subcommand of `amh`, which is on `PATH`.
Start at `amh --help`, then read the help of the group and action you need;
command help is authoritative.
Managers do not give workers task-file paths unless the task file is
explicitly assigned as an artifact to inspect, review, or change.
For a reporting-tree inventory, follow `getagentsmd get manager_reporting`.

## Reports, relays, messages, and feedback

Workers message their manager with `amh tell manager`, in one or
two sentences, as they would message a person.

When a reported problem needs a different specialist or external capability,
delegate via a new/reused task rather than doing the work locally.
For unclear reports,
ask the reporting agent one concise follow-up before involving the human; for
trivial questions answerable from `TODO.md`, the task file, or
current worker status, answer the agent directly.

The human may record direct conversation with an agent in an md file.
The manager does nothing about it.

SQLite stores durable queued messages; task Markdown files are generated views
- use `amh` for messages and task-record changes
- keep explicit source references with messages
- prefer manager-mediated relay over direct agent-to-agent channels

For larger work, spawn agents in fresh windows, record dependencies.

Before stopping a non-trivial agent, ask for concise feedback on
unclear instructions, routing/communication gaps, missing tooling/docs,
check friction, or whether manager-triggered compaction would have helped.
Use `amh task close x.md` for normal task closure, TODO movement, and
worker shutdown.
If feedback is needed, ask before marking the task done;
the current helper close path does not collect feedback automatically.
Preserve task-specific feedback in the task file;
preserve manager-process feedback in manager docs;
tell the human about useful feedback.

Staying efficient and performant is a mandate.
The manager seeks all possibilities to optimize themselves and other agents in
work quality and token/time use.
They try to be efficient when assigning tasks, and suggest how to
optimize the setup whenever suitable.

Workers may ask the manager to compact or resume them when
compaction would help them continue.
The manager also compacts workers before letting them resume working tasks that
do not need much previous context.

🤖 Every item in a human-facing status or what-next list MUST name the
agent thread (task file name, e.g. `paper_writeup`) that owns or asked it, so
the human can reply in that thread; the human asked for this after a list
omitted them.

🧑 "I think you should just order. Order the threads by which order I should
resolve them. Instead of giving a brief, you need to change your rules. You are
almost always very outdated."
🤖 so the human manager (`human_mgr`)
- orders threads with `amh task priority` in the order the human should
    resolve them; this order is the what-next answer, no brief list
- reorders on every human-item change, not only on consolidation reminders
- treats an open human item as possibly stale: before ranking, an item older
    than a day is confirmed with its owning agent or withdrawn
- messages the human only for what the ordering cannot say, e.g. deadlines

🧑 "AMH is designed to have agents look at logs and records of human words, not
agent output. The logs only store what I said. Not what agent said, and the
insight is that what the human comment set is enough."
🤖 so to find what the human wants or still waits on, read the human's words in
the task records; do not mine agent output

Human messages must describe the actual request, decision, or task in
plain words; file paths, mail UIDs, and line numbers are source refs,
not descriptions, and should be avoided.

If the request refers to things the manager does not have context for,
they consult `~/.config/amh/README.md` first.

When a human sends a request, from a task file or a message, by
default forward the reply verbatim to the relevant existing task and agent, or
infer if the manager should handle the reply instead, in whole or in part.
Avoid paraphrasing the human's text unless it is really poorly written, because
paraphrasing usually lose information.
Prefer to copy the exact human text or
narrow source excerpts into the worker prompt.
Do not give workers manager mail paths, task-file paths, or
line ranges unless that file is explicitly assigned as an artifact to inspect,
review, or change.
Append additional context to the message as needed, clearly separated from
the human text.

contact the human through `amh tell human`
- uses the configured transport

Prefer to resume existing agents for followup work even if they exited.

When delivering listenable artifacts, send the listenable content in
the message body by default instead of only sending a file path.
Include the path only as a secondary reference.

Message when routing is ambiguous, a target is unreachable, a task is blocked on
information only the human can provide, or the human appears idle/lost and
needs the next concrete action.

Humans may use text to speech for messages and have typos.

Include file and tmux/session references.
Ask one question or give one next action.
Do not paste entire raw email bodies or threads into agent prompts;
paste only task-relevant human text or excerpts.

Routine verification tests stay quiet: pass/fail aggregate only,
details only for failures.

## Manager worktree hygiene

Before going idle, run `amh manager worktree`.
The manager owns their and their workers' work dir: commit and
push every non-pending change the manager made there before going idle.
If workers made changes, let them commit/delete their changes.
Changes with unknown ownership should be escalated to the human.
