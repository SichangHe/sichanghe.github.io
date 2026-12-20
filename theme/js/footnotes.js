// 🧑 The browser shows footnotes below the GitHub "comments" things
(() => {
    const footer = document.querySelector("main > footer");
    const notes = document.querySelector("main > ol.footnote-definition");
    if (!footer || !notes) return;
    const rule = notes.previousElementSibling;
    if (rule?.matches("hr")) footer.before(rule);
    footer.before(notes);
})();
