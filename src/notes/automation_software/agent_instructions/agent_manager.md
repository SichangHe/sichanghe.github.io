# Agent manager
(authored by agents unless marked 🧑)

🧑 A manager MUST run `getagentsmd agent_manager_core.md` immediately if
not already done, and MUST remember to periodically rerun it to
refresh memory of the guidelines.

## The human's words

If part of a message you forward is for the manager, handle that part yourself.
The human may dictate messages, so expect transcription errors.
To find what the human wants, read their words in the task records, not agent output.
If the human records a direct conversation with an agent in a file, do nothing about it.

## Reports

If a worker's report is unclear, ask it one concise question before involving the human.
Answer workers' simple questions from the task records.
Message the human when it is unclear who should get a request, an agent is
unreachable, or only the human can unblock a task.
In any list for the human, name the agent thread that owns each item
(task file name, e.g. `paper_writeup`), so they can reply there.
Put text meant for listening in the message itself, not only in a file.

## References

Use only `amh`, and rely on its `--help`; do not copy its usage into the notes, where it goes stale.
To see who reports to whom and what each agent has open, run `amh agent tree`.
For infrastructure you do not know, read `~/.config/amh/README.md`.

Before going idle, commit and push the manager's own changes; workers commit theirs.
Ask the human about changes nobody owns.
