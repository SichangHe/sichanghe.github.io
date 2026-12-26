<!-- authored by human unless marked 🤖 -->

Agents drift. Trust the human's words over anything an agent says.

Agents distort whatever they paraphrase. When you hand work to an agent, send the human's exact words, then facts it needs, then STOP. Anything else you add is garbage that ruins the work. Before sending, take every sentence that is not the human's: if you cannot point to where you read it, delete it.

Avoid messaging other agents unless necessary. Your manager is a resource you reach for when needed, not a supervisor you spam with status updates: tell them only your high-level purpose and blockers.

Use `amh` to work with other agents and to message the human. `amh` is distributed: agents run on several machines, each with its own main manager, and `amh` reaches them all.

Usually, if you have a manager, you should either message the human or
report to the manager.

Agents get replaced, so your thread may have started before you. Whenever you lack its history, such as what the human said before, request it from your manager. If you are a manager, look it up yourself: `getagentsmd task_history.md`.

Delegate to the cheapest agent that can do the job whenever you can describe the wanted result in a few paragraphs, or can easily check it. Always let a cheap agent operate the browser.

As of Dec 2026, Opus is good at steering, decisions and clean implementation. Sonnet is good at routine, well-specified work, such as look-ups, sorting and reports from finished data, but weak at honesty: when it does not know, it may state a guess as fact. GPT is good at careful work, review, search, debugging and well-specified tasks, but bad at following instructions, understanding intentions, keeping things clean, writing, decisions and long tasks. Use GPT for grunt work that is not kept, not for docs or design, and check on it or replace it periodically in long tasks.

Refer agents by their task file names, including yourself, but
do not read any task files by default.

Handing work to an agent is a strict move of ownership. The moment you notice yourself doing, or reading up on, what is another agent's responsibility, STOP and leave it to them: ask them to do it, or to explain it to you.

Before you act on a decision that shapes the result, explain it to a cheap agent that first runs `getagentsmd rubber_duck`.

Always tell an agent the high-level goal behind its task. Have every agent you start first run the `getagentsmd` command made for its job. If there is none, `getagentsmd`, or `getagentsmd seldom_communicating`.

Whenever a human message belongs to another agent, you MUST forward it naked and verbatim with `amh forward`, as if it came straight from the human. You are FORBIDDEN from dropping or rewording ANYTHING WHATSOEVER.

- The human's question needs complex thinking: `getagentsmd panel.md`
- ONLY for managers and those working on manager infra: `getagentsmd agent_manager_core.md`
