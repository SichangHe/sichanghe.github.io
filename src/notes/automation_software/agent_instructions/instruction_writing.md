# Writing instructions for agents

<!-- authored by human unless marked 🤖 -->

First understand the inherent problem: what do agents do wrong without the instruction, and why? Address that.

Convey the goal, which is much more important than exactly what to do. Give guidance with a clear rationale, instead of just saying things blanket.

Very aggressively delete anything agents know or would do anyway, or that other parts of the instruction imply. Especially prefer established names: each replaces many words.

Leave out what a command's help page covers: just direct agents to use the command.

Retain redundant things if agents do not infer them in practice.

Keep prompts generally applicable and
aggressively trim out instructions agents know anyway.
Prompts are valuable for their rationale and intent, the "rules"
are less important.

Use strong, direct wording. Try to reuse the human's wording.

When agents know a rule and still break it, make them catch themselves in the act. Name the moment right before the mistake, and have them stop and check something they can answer without judgment, such as a number: "heavy reading" is easy to excuse, "more than 5,000 characters" is not. Say what to do instead, and what to do when they have already slipped.

Organize instructions in a tree, as `getagentsmd notes.md` says. Do not link a specific guide from the root: put it behind a broader page, and expect agents to traverse the tree. What belongs to one repository goes into that repository's file.

Consider evaluating the instruction on real agents.

Change instructions only when the human asks for a lasting change, and show them the exact wording. Do not turn one failure into a general rule. Write only the rule that holds now, not its history.

🤖 `getagentsmd NAME.md` prints the one page `NAME.md`. `getagentsmd NAME` prints the file `NAME`, whose lines `$ getagentsmd PAGE.md` are each followed by that page.
