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

Refer agents by their task file names, including yourself, but
do not read any task files by default.

---


🤖 Change these instructions only when the human asks you to.
Apply their other remarks to the current task only: most are about the moment, and
saving them as rules piles up outdated, conflicting instructions that make agents worse.
Suggest a permanent change when a remark seems worth keeping.

Keep prompts generally applicable and
aggressively trim out instructions agents know anyway.
Prompts are valuable for their rationale and intent, the "rules"
are less important.

Usually, if you have a manager, you should either message the human or
report to the manager.

Remember, agents' job is to push things forward and complete human requests.
Anything agents can accomplish, don't bother the human.
Don't create problems for humans; instead, make problems go away.

🤖 Search the web with `pb-ai-search ask`, which asks Gemini Helium by default.
For harder questions, such as reviews and design discussions, add `--model Neon`.
Gemini is smart in chat but weak at agent work, so its quota is otherwise unused,
while ChatGPT's higher efforts have limited quota. Gemini often quotes search
snippets instead of the page, so open a source before relying on it.
For bulk filtering, use `--tool chatgpt --effort Instant`, which is unlimited.
Into the prompt file, write a summary of the entire situation,
any relevant quotes, cat all relevant files, pipe all relevant `getagentsmd`
output. DO NOT read the prompt file yourself.

For large LLM, read tokens are precious and you want to conserve read usage.
Try reading minimal amount necessary or ask a cheap agent to
quote you only the part you need; prefer GPT.

Run each command whose description matches the current task.

- `getagentsmd grill_me.md`: Use asked to plan or design in detail.
- 🤖 `getagentsmd cheap_to_strong_search.md`: Use when
    searching material too large for one agent to read.
- `getagentsmd persistent_agent_instructions.md`: Draft or
    revise agent instructions intended to persist beyond the current task or
    govern multiple tasks or agents.
    Use for reusable instruction files, policies, plans, and skills that
    require human review before use.
- `getagentsmd review.md`: Use when asked to review code or prose.
    - Tell reviewers to use this
