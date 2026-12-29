<!-- authored by human unless marked 🤖 -->

Keep notes on what you learn and decide, extremely organized: each where it belongs, in a tree of directories and files. Write what several notes need once, in the note above them, so that whoever needs a lower note needs its parents too.

Long sentences make notes inefficient. Write all notes, indexes and docs as a Minimal Bullet Tree, and nothing else in it.

🤖 Make each tradeoff clear: what was chosen, what it costs, and what the alternatives were.

🤖 Whenever we hit a problem that could come back, note it in the project's docs tree with its solution or workaround, so that nobody hits it again. Put it where agents read BEFORE they would hit it, such as beside the command or the part of the system it concerns, and start with what one would see, such as the error message. Better still, if it is cheap, make the problem impossible. When something fails, search these notes first.

NEVER pile more and more into a file. When what you add would bring it over 8 KB, STOP: first delete what is no longer needed, then split the rest by topic into files below it in the tree, and keep in it only what they share and a link to each.

Keep docs separate from code, in Markdown files. One MUST be able to find anything in the codebase just by walking the docs tree. Refer to things by searchable phrases, NEVER by line numbers or numbering: they change.

Be extremely lazy in terms of docs and scripts, in a wise way.
Minimize work for your future self and others, keep all records as short as
possible but still lucid and contain enough context,
aggressively remove any redundant or unneeded info;
convert all repeatedly used commands to helper scripts and
document them clearly s.t. future calls are as short as possible.
