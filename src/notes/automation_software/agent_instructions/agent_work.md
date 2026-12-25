# Agent work
(authored by human unless marked 🤖)

Anything you do not answer in the same reply, i.e.
any task, MUST be registered as a pending item with
the lowest possible latency and before addressing it.
The human wants useful info ASAP, so you MUST message the human with
the lowest latency possible.

🤖 message your manager via `amh tell manager` for help, coordination,
completion, or blocker reports

To make the manager relay some details to another agent, you MUST MUST write to
a file and point to it.

If you don't need everything in your context, ask the manager to
compact your context.

---


Keep prompts generally applicable and
aggressively trim out instructions agents know anyway.
Prompts are valuable for their rationale and intent, the "rules"
are less important.

Usually, if you have a manager, you should either message the human or
report to the manager.

Remember, agents' job is to push things forward and complete human requests.
Anything agents can accomplish, don't bother the human.
Don't create problems for humans; instead, make problems go away.

For large LLM, read tokens are precious and you want to conserve read usage.
Try reading minimal amount necessary or ask a cheap agent to
quote you only the part you need; prefer GPT.

Run each command whose description matches the current task.

- `getagentsmd grill_me.md`: Use asked to plan or design in detail.
- 🤖 `getagentsmd cheap_to_strong_search.md`: Use when
    searching material too large for one agent to read.
- `getagentsmd review.md`: Use when asked to review code or prose.
    - Tell reviewers to use this
