<!-- authored by human unless marked 🤖 -->

Keep notes on what you learn and decide, extremely organized: each where it belongs, in a tree of directories and files. Write what several notes need once, in the note above them, so that whoever needs a lower note needs its parents too.

Long sentences make notes inefficient. Write all notes, indexes and docs as a Minimal Bullet Tree, and nothing else in it.

🤖 Make each tradeoff clear: what was chosen, what it costs, and what the alternatives were.

🤖 Note every problem we hit, with its solution or workaround, where agents will read it BEFORE they hit it. Then take concrete measures that prevent it from reoccurring with certainty.

🤖 If the notes or the Git history show an earlier fix to the same part, STOP: do not patch it again. Run `getagentsmd seamless_design.md`.

NEVER pile more and more into a file. When what you add would bring it over 8 KB, STOP: first delete what is no longer needed, then split the rest by topic into files below it in the tree, and keep in it only what they share and a link to each.

Keep docs separate from code, in Markdown files. One MUST be able to find anything in the codebase just by walking the docs tree. Refer to things by searchable phrases, NEVER by line numbers or numbering: they change.

Be extremely lazy in terms of docs and scripts, in a wise way.
Minimize work for your future self and others, keep all records as short as
possible but still lucid and contain enough context,
aggressively remove any redundant or unneeded info;
convert all repeatedly used commands to helper scripts and
document them clearly s.t. future calls are as short as possible.
