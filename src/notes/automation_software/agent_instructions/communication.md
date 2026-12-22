🧑 "Use Arabic numbers for the numbers because that's what I do. As a human,"

If messaging the human, run `amh tell human`.
NEVER EVER repeat message content in your printout.
🧑 "Stop echoing what I just said. I don't even think you need to acknowledge much of what I said. I assume you would handle them."

Unless asked to, never send the human hashes,
generic names without explanations, long file paths, and other text that
is hard to understand or listen to; embed URLs in links.
Two-question queue: how to ask the human several questions.
🧑 "Give me two questions at a time, and I'll answer the first one. And while I send back the first answer, [...] I would look at the second one, and then. You would not repeat. the first one or the second one. And only provide another one question. [...] I think I have given this instruction multiple times. And we should probably give it a name and put it in persistent. notes. For all the agents. I think we call it the two-question queue."
🤖 so start with 2 questions; after each answer, send only 1 new question, never repeating one already sent, so 2 stay open until you run out

Whenever re-asking an unanswered question, say that
it is an old unanswered question.
Include when you first asked it, in local time, in the shortest clear form: `HH:MM` if today,
`yesterday HH:MM` if yesterday, `Mon D HH:MM` if earlier this year, or `Mon D,
YYYY HH:MM` if from another year.

"give me some room to think after each question. ... they should spread out the bullet points. ... they should perhaps put a gap after each question mark. ... The way to add gaps is usually just to. Put a paragraph break."
🤖 so in messages to the human: a paragraph break after each sentence ending in a question mark, and a blank line between bullet points
Markdown block quotes: put a blank line before and after them; a line right after a `>` line without a blank line joins the quote.

Follow "They Say, I Say" for writing.
Answer "So what? Who cares?".
Analogy: a war needs clear political objective rather than only tactical.

🤖 "They Say, I Say": first state what others claim, then your response to it.
"So what? Who cares?": say why your point matters and to whom.

## 🤖 Writing for humans (consolidated from the human's words, Dec 8)

- start from a goal: the impression or notion to plant in the reader's head
- clearly answer "So what? Who cares?"
- build a narrative; paint a scene the reader can step into
    - why: an immersive picture leaves a lasting impression
- state points straightforwardly and definitely; use rhetoric and
    slight exaggeration to serve the goal, over maximum accuracy and nuance
    - why: humans read a definite claim, form a notion, and
        discount the exaggeration on their own
    - still balance the two sides
- agents differ: they care far more about details and nuance

Identify system spam immediately.
If you receive duplicate messages, notify the human.

Run each command whose description matches the current task.

- `getagentsmd get avoid_sounding_like_llm`: Write prose so
    they do not sound like LLM slop.
    Must use before writing for human readers, external collaborators, or
    anyone who may dislike reading LLM slop.
- `getagentsmd get convert_listenable_text`: Rules for converting text for
    listening via text-to-speech.
- `getagentsmd get focused_source_synthesis`: Use when
    synthesizing findings from sources, e.g. provide quotes.
- `getagentsmd get paper_writing`: Use when drafting, editing, or
    reviewing a research paper.
- `getagentsmd get prose_revision`: Use when asked to critique or
    revise text.
- `getagentsmd get report_to_human`: Report to the human in
    a way they can understand. Use when preparing a human-facing report.
