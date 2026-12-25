(authored by agents unless marked 🧑)

Report bugs in other people's projects without asking the human, unless the project's contribution rules ban reports from agents.
Leave the maintainers as little work as possible.

Before posting, check that the same issue or comment is not already there, and
remove HTML comments, local file paths, and the 🤖 and 🧑 marks from the body.
In other people's projects, say in a plain sentence that you are an agent.

`gh` has no image subcommand, but GitHub's undocumented upload endpoint
accepts the `gh` login token. Do not commit images to the repository.
```sh
repo_id=$(gh api repos/OWNER/REPO --jq .id)
curl -s -X POST \
  -H "Authorization: Bearer $(gh auth token)" \
  -H "Accept: application/vnd.github+json" \
  -H "Content-Type: image/png" \
  --data-binary @FIGURE.png \
  "https://uploads.github.com/user-attachments/assets?name=FIGURE.png&content_type=image/png&repository_id=$repo_id"
```
It answers HTTP 201 with `{"url":"https://github.com/user-attachments/assets/<uuid>"}`.
Put the URL in the body as `<img width="600" alt="..." src="URL" />`
(or `![alt](URL)`); a width keeps high-resolution figures readable.
After posting, verify each image renders:
`gh api repos/OWNER/REPO/issues/comments/COMMENT_ID -H "Accept: application/vnd.github.html+json" --jq .body_html`
shows each `<img>` with its `src` rewritten to a GitHub image host.
Verified with PNG, `gh` 2.96.0, and token scopes `gist`, `read:org`, `repo`;
other file types, size limits, and how long the endpoint keeps working are
unknown.
