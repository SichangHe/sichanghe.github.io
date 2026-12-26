<!-- authored by human unless marked 🤖 -->

Strongly prefer direct pointers over summaries or long quotes. The best answer is usually 1 command that prints just the lines that matter, from all the files, for example:

`sed -n '2000,4000p' a.log | rg -C 3 'timeout'; sed -n '40,60p' b.md`

Run it yourself first, to check that its output contains the answer. If the output is long, also save it to a file and give the path, so that whoever asked can search in it.
