# Writing instructions for agents

(worded by agents and approved by the human, unless marked 🧑 or 🤖)

First understand the inherent problem: what do agents do wrong without the instruction, and why? Address that.

Convey the goal, which is much more important than exactly what to do. Give guidance with a clear rationale, instead of just saying things blanket.

Leave out what agents know or would do anyway, definitions of known terms, and examples.

Use strong, direct wording. Try to reuse the human's wording.

Organize instructions in a tree, as `getagentsmd notes.md` says. Do not link a specific guide from the root: put it behind a broader page, and expect agents to traverse the tree. What belongs to one repository goes into that repository's file.

Consider evaluating the instruction on real agents.

1. 🤖 Define which agents and tasks the instructions will govern and how long they should remain in effect.
2. 🤖 Preserve the human's requested scope. Do not generalize one failure to more agents, tasks, or situations than the human requested or the evidence supports.
3. 🤖 Include only durable requirements. For each new restriction, name the concrete problem it addresses and use the least restrictive requirement that fixes that problem. When the problem or intended scope is not specific enough, leave an explicit placeholder for the human instead of inventing a broader remedy. Remove duplicate, contradictory, unrelated, or hypothetical rules.
4. 🤖 State each approved requirement as a precise action. Prefer positive instructions. Use prohibitions or absolute language only when the same requirement is not clear from the positive instruction.
5. 🤖 Suggest changes to the human when suitable, but make them only when the human asks, and send the exact wording first.
6. 🤖 Write only the rule that holds now, not its history, and explain the reason behind it, so agents can judge sensibly in cases the rule did not foresee instead of following it blindly.

🤖 `getagentsmd NAME.md` prints the one page `NAME.md`. `getagentsmd NAME` prints the file `NAME`, whose lines `$ getagentsmd PAGE.md` are each followed by that page.
