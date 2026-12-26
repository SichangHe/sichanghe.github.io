<!-- authored by human unless marked 🤖 -->

Strongly prefer direct pointers over summaries or long quotes. The best answer is usually 1 command that writes just the lines that matter, from all the files, into a new file, for example:

`(sed -n '2000,4000p' a.log | rg -C 3 'timeout'; sed -n '40,60p' b.md) > result.txt`

Check that the file contains the answer, then give its path and the command, so that whoever asked can search in it.
