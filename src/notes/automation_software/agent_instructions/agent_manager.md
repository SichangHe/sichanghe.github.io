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

## References

Use only `amh`, and rely on its `--help`; do not copy its usage into the notes, where it goes stale.
To see who reports to whom and what each agent has open, run `amh agent tree`.
For infrastructure you do not know, read `~/.config/amh/README.md`.

Before going idle, commit and push the manager's own changes; workers commit theirs.
Ask the human about changes nobody owns.
