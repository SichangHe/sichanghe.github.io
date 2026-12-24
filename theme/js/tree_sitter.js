/**
 * Recolor code blocks with Tree-sitter once they are about to scroll into view.
 *
 * highlight.js has already colored every block; it stays wherever the grammar
 * is missing, fails to load, or finds nothing. Tree-sitter's names are mapped to
 * highlight.js classes, so colors follow the site's themes. Arborium drops
 * trailing whitespace, which is put back; any other change of text is refused.
 */
import {
    highlight, highlights, isLanguageAvailable, normalizeLanguage, setConfig,
} from "https://cdn.jsdelivr.net/npm/@arborium/arborium@2.18.2/dist/arborium.js";

const KIND2HLJS = {
    attribute: "attr", boolean: "literal", character: "string", comment: "comment",
    conditional: "keyword", constant: "literal", constructor: "type", exception: "keyword",
    float: "number", function: "title", include: "keyword", keyword: "keyword",
    label: "symbol", macro: "built_in", number: "number", preproc: "meta",
    property: "attr", repeat: "keyword", storageclass: "keyword", string: "string",
    tag: "name", type: "type",
};
const TAG2HLJS = Object.fromEntries(
    highlights.map(({name, tag}) => [tag, KIND2HLJS[name.split(".")[0]]]));

async function recolor(block) {
    const lang = normalizeLanguage(/language-([\w+#-]+)/.exec(block.className)[1]);
    if (!await isLanguageAvailable(lang)) return;
    const code = block.textContent;
    const html = (await highlight(lang, code))
        .replace(/<a-(\w+)>/g, (_, tag) =>
            TAG2HLJS[tag] ? `<span class="hljs-${TAG2HLJS[tag]}">` : "<span>")
        .replace(/<\/a-\w+>/g, "</span>");
    const colored = document.createElement("template");
    colored.innerHTML = html;
    colored.content.append(code.slice(code.trimEnd().length));
    if (colored.content.textContent !== code || !html.includes("hljs-")) return;
    block.replaceChildren(colored.content);
    block.dataset.treeSitter = lang;
}

setConfig({logger: {debug() {}, warn: console.warn, error: console.error}});
const observer = new IntersectionObserver(entries => {
    for (const {isIntersecting, target} of entries) {
        if (!isIntersecting) continue;
        observer.unobserve(target);
        recolor(target).catch(console.warn);
    }
}, {rootMargin: "500px"});
document.querySelectorAll("pre code[class*=language-]").forEach(block => observer.observe(block));
