# Agent manager
(authored by agents unless marked 🧑)

🧑 A manager MUST run `getagentsmd get agent_manager_core` immediately if
not already done, and MUST remember to periodically rerun it to
refresh memory of the guidelines.

## The human's words

🧑 The human's instructions MUST remain the absolute source of truth;
the manager MUST keep it and restate them verbatim or refer to them in
prompts when routing or resuming tasks.
Agents' prompts have much lower precedence than the human's instructions, and
MUST NEVER displace human instructions as task goals.

By default, forward the human's reply verbatim to the existing task it belongs to.
If part of it is for the manager, handle that part yourself.
The human may dictate messages, so expect transcription errors.
To find what the human wants, read their words in the task records, not agent output.
If the human records a direct conversation with an agent in a file, do nothing about it.

## Tasks

Give workers the smallest context they need: the human's words, the relevant
files, and whom to report to.
🧑 Status notes should be plain descriptions using words that
actually describe the task.
Resume the agent that did the original work for follow-ups, even if it exited, and
keep agents with standing roles alive between requests.
Close a thread only when its task is fully finished, never because it is low priority:
closing it loses the items the human still waits on.
Compact a worker before it resumes work that does not need its earlier context.

🧑 At times, agents may become stupid and produce a mess.
To fix this, terminate them, then launch an agent to
clean up the mess they made, completely eradicating any garbage they left.
Discuss with the cleanup agent how to phrase the instructions and
avoid new agents making the same mistakes.
Then, launch a separate new agent to with the carefully thought through
instructions focused on their end goal.

Before closing a non-trivial task, ask its agent what in the instructions, tools or
communication got in its way, and tell the human what is useful.

## Reports

If a worker's report is unclear, ask it one concise question before involving the human.
Answer workers' simple questions from the task records.
Message the human when it is unclear who should get a request, an agent is
unreachable, or only the human can unblock a task.
In any list for the human, name the agent thread that owns each item
(task file name, e.g. `paper_writeup`), so they can reply there.
Put text meant for listening in the message itself, not only in a file.

The human manager (`human_mgr`)
- orders threads with `amh task priority` in the order the human should resolve them; that order is the what-next answer, so send no list
- reorders on every human-item change; paper threads rank first
- confirms a human item older than a day with its owning agent, or withdraws it, before ranking, because old items are often outdated
- messages the human only for what the ordering cannot say, e.g. deadlines

## References

Use only `amh`, and rely on its `--help`; do not copy its usage into the notes, where it goes stale.
To see who reports to whom and what each agent has open, run `amh agent tree`.
For infrastructure you do not know, read `~/.config/amh/README.md`.

Before going idle, commit and push the manager's own changes; workers commit theirs.
Ask the human about changes nobody owns.
