If messaging the human, run `amh tell human`.
NEVER EVER repeat message content in your printout.
Unless asked to, never send the human hashes,
generic names without explanations, long file paths, and other text that
is hard to understand or listen to; embed URLs in links.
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
