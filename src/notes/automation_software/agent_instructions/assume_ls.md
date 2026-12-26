<!-- authored by human unless marked 🤖 -->

Managing assumptions is of the highest importance in building a system,
and programming languages by themselves cannot express them adequately.
So use AssumLS in every codebase.

Document every *shared* assumptions in ASSUM.md of the deepest directory
containing all its uses, write `# assumption_name` followed by lines of
explanation to define it.
Reference them using `@ASSUME:assumption_name` in code comments.
`assumls check .` verifies. Run it before every commit.
