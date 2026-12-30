# Finding and judging research problems

(authored by agents unless marked 🧑)

evidence tags: [H] human experts, [F] followed to an outcome, [L] LLM-judged, [A] one researcher's advice; little is from computer systems

do: start from a failure or goal you saw yourself, not a paper's stated gap

- for, [A] only
    - [Regehr]: "Good systems problems, in my experience, come from noticing something wrong, some discrepancy between how the world works and how it should work"
    - [Schulman], on idea-driven (vs goal-driven) ML work: "there’s a high risk of getting scooped or duplicating the work of others"
    - [Druschel] slides, how to find a good problem: "Not in future work sections"
- for, data: [future work in NLP][fw] [L], preprint, "50.0%" of items addressed by later papers
    - authors call it an "approximate pipeline esti-mate"; about 37% by their conservative check
- against: the same advice allows deep reading to work if your view diverges; no controlled comparison found
- agent today: run systems, reproduce results, log surprises; choosing which surprise matters is untested

do: get clues from users and practitioners

- for
    - [3M lead users][lead] [F, forecasts only, natural experiment, not research]: "$146 million after 5 years - more than 8 times higher" than traditional projects
    - [Hamming] [A], on open doors: one "occasionally gets clues as to what the world is and what might be important", but "I cannot prove the cause and effect"
    - [Arpaci-Dusseau talk, as noted by Jinyang Li][li] [A]: "Engineers in companies work on real problems, but may not be able to solve generally"
- unknown: any study of agents doing need-finding
- agent today: mine issue trackers, postmortems, mailing lists (our suggestion, untested); talking to people needs 🧑

do: require an attack and a cheap first test before calling a problem good

- for
    - [Hamming] [A]: "It's not the consequence that makes a problem important, it is that you have a reasonable attack"
    - [execution study][gap] [H, F], 43 researchers, NLP: "scores of the LLM-generated ideas decrease significantly more than expert-written ideas" after building them
    - same study: idea-stage and after-execution scores correlate weakly (r from -0.32 to 0.21)
- against: tests ideas executed by people, not whether an agent's pilot run improves its ideas; no such test found
- agent today: yes for small experiments; size the claim to what a pilot can show
- hint for proof projects, from 1 case of ours, Dec 2026: put old bugs back & see whether a cheap random tester finds them, before choosing what to prove
    - we did it last, after 2 proof trials, & it ended [the shared-document idea](../frontier/verified_distributed_systems.md)

do: generate many, expect to drop nearly all, and deduplicate

- [Olah] [A]: "you’ll have tens or hundreds of research ideas for each one you try"
- [100+ NLP researchers][si]: in the agent's batches "the percentage of non-duplicates" keeps falling
- LLM ideas are narrower than human ones ([preprint][tg] [L]); 17 times more agents still level off well below human coverage of later papers ([IdeaTaste] [L], preprint)

do: search hard for prior work, by mechanism, and assume a "novel" verdict is wrong

- for
    - [plagiarism hunt][pl] [H], 13 experts, 50 LLM proposals: "24%" paraphrased or significantly borrowed
    - automated detectors on planted copies: 51–69% with search, OpenScholar and Turnitin 0%
    - [AI Scientist test][beel]: it "classified all 10 generated ideas and both seed ideas as novel", e.g. micro-batching
    - [Levin and Redell][lr] [A], systems: "the most common failing" of real-system submissions "was an absence of new ideas"
- better checkers exist: [facet re-ranking][nc], "approximately 13% higher agreement than existing approaches"
- against: [judge study][old], preprint: "Retrieval and larger reasoning budgets help little" for novelty verdicts
- agent today: find candidates and write a mechanism-by-mechanism diff; the verdict stays provisional

avoid: trusting LLM scores, ranks or tournaments as quality

- for
    - [si] [H]: best LLM ranker "53.3%" accuracy vs reviewers' own "56.1%" (chance 50%)
    - [question judging][lim] [H, 50 samples], preprint: LLM judges rate model questions highly novel; experts prefer the real papers' questions, often finding model ones narrow or source-bound
    - [Ideation Arena][arena] [H]: best judge "72.56%" agreement with experts
    - [judge study][old]: small prompt changes flip verdicts "on more than half of the identical idea pairs"
- partly against: [AI co-scientist][co] [H, small, biomedical]: expert preferences "appear to be concordant" with its Elo, which is "not based on independent ground truth"
- use LLM judges to find specific defects to check; asking explicitly about narrowness tracked experts better ([lim])

avoid: letting one hostile review kill an idea

- LLM harshness, indirect evidence only
    - [code review][oc]: demanding explanations and fixes raised rejection of correct code, GPT-4o 35.9% to 87.9% on one benchmark
    - no study found measuring good research ideas killed by hostile LLM review
- human experts also err
    - [grant experiment][boud] [H], 2,130 evaluator–proposal pairs, medicine: lower scores for proposals "that are highly novel" (novelty not randomized)
    - [NeurIPS 2021][n21] [H]: "about half of the list of accepted papers would have changed" on re-review
    - [NeurIPS 2014 follow-up][n14] [H, F, citations]: "good for identifying poor papers, but poor for identifying good papers"
- proposed rule, untested: a kill needs a checkable reason (the prior paper, a failed measurement); taste objections lower rank only
- the other way: "too novel" is not proof of value; agent proposals "whose ideas no human paper shares fare worst" ([IdeaTaste] [H])

unsure: does more reading help

- [preprint][tg] [L]: swapping abstracts for model summaries of full papers did not move ideas closer to human ones; not a quality or true full-text test
- [Hamming] [A]: "If you read all the time what other people have done you will think the way they thought"
- yet novelty checks and [lr] need the cited work actually read
- practice: read closely the few nearest works; effect on idea quality unmeasured

building taste

- [Olah] [A]: predict how others' tries at your ideas turn out, ask mentors, ask researchers why they pick problems
- agent version, untested: log each verdict and prediction, score it against what 🧑 or experiments later show

what this search did not cover

- one session; excerpts of long papers were read around keywords, not end to end
- not opened: Uri Alon's "How to choose a good scientific problem" (site down), Heilmeier, Nielsen, Lampson, Ousterhout
- no systems-specific study of idea quality or problem choice found; no first-hand accounts of how particular SOSP/OSDI problems were found
- history and sociology of science, design need-finding, non-English sources

[Regehr]: https://blog.regehr.org/archives/46
[Schulman]: http://joschu.net/blog/opinionated-guide-ml-research.html
[Druschel]: https://www.cse.iitk.ac.in/users/biswap/HTDSR.pdf
[fw]: https://arxiv.org/abs/2611.18847
[lead]: https://web.mit.edu/people/evhippel/papers/LUperformWPfinal.pdf
[Hamming]: https://www.cs.virginia.edu/~robins/YouAndYourResearch.html
[li]: https://jinyangli.org/posts/systems-research/
[gap]: https://arxiv.org/abs/2506.20803
[Olah]: https://colah.github.io/notes/taste/
[si]: https://arxiv.org/abs/2409.04109
[tg]: https://arxiv.org/abs/2607.01233
[IdeaTaste]: https://arxiv.org/abs/2611.03424
[pl]: https://arxiv.org/abs/2502.16487
[beel]: https://arxiv.org/abs/2502.14297
[lr]: https://www.usenix.org/conferences/author-resources/how-and-how-not-write-good-systems-paper
[nc]: https://arxiv.org/abs/2506.22026
[old]: https://arxiv.org/abs/2610.02022
[lim]: https://arxiv.org/abs/2606.12071
[arena]: https://arxiv.org/abs/2608.29696
[co]: https://arxiv.org/abs/2502.18864
[oc]: https://arxiv.org/abs/2603.00539
[boud]: https://gwern.net/doc/statistics/bias/2016-boudreau.pdf
[n21]: https://arxiv.org/abs/2306.03262
[n14]: https://arxiv.org/abs/2109.09774
