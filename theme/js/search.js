// Searches every page section by plain substrings, so Chinese and code also match.
(() => {
    const wrapper = document.getElementById("mdbook-search-wrapper");
    const bar = document.getElementById("mdbook-searchbar");
    const outer = document.getElementById("mdbook-searchresults-outer");
    const header = document.getElementById("mdbook-searchresults-header");
    const list = document.getElementById("mdbook-searchresults");
    const toggle = document.getElementById("mdbook-search-toggle");
    const MAX_RESULTS = 50;
    const EXCERPT_CHARS = 160;
    const splitTerms = query => query.toLowerCase().split(/\s+/).filter(Boolean);
    let sections;
    async function load() {
        const response = await fetch(`${path_to_root}search.json`);
        if (!response.ok) throw new Error(`search.json: ${response.status}`);
        return (await response.json()).map(([url, title, body]) =>
            ({url, title, body, lowerTitle: title.toLowerCase(), lowerBody: body.toLowerCase()}));
    }
    function score(section, terms) {
        let total = 0;
        for (const term of terms) {
            const inTitle = section.lowerTitle.includes(term);
            if (!inTitle && !section.lowerBody.includes(term)) return 0;
            total += inTitle ? 10 : 1;
        }
        return total;
    }
    function appendMarked(parent, text, terms) {
        const lower = text.toLowerCase();
        let at = 0;
        while (at < text.length) {
            const hits = terms.map(term => [lower.indexOf(term, at), term.length]).filter(([start]) => start >= 0);
            if (!hits.length) break;
            const [start, length] = hits.sort((a, b) => a[0] - b[0])[0];
            const mark = document.createElement("mark");
            mark.textContent = text.slice(start, start + length);
            parent.append(text.slice(at, start), mark);
            at = start + length;
        }
        parent.append(text.slice(at));
    }
    function resultItem(section, terms) {
        const item = document.createElement("li");
        const link = document.createElement("a");
        const [page, id = ""] = section.url.split("#");
        link.href = `${path_to_root}${page}?highlight=${encodeURIComponent(terms.join(" "))}${id && `#${id}`}`;
        appendMarked(link, section.title, terms);
        const excerpt = document.createElement("span");
        excerpt.className = "teaser";
        const first = Math.max(0, Math.min(...terms.map(term => section.lowerBody.indexOf(term)).filter(i => i >= 0), section.body.length) - EXCERPT_CHARS / 4);
        appendMarked(excerpt, section.body.slice(first === section.body.length ? 0 : first, first + EXCERPT_CHARS), terms);
        item.append(link, excerpt);
        return item;
    }
    // Marks the words of a followed search result; Escape removes the marks.
    function markPage() {
        const terms = splitTerms(new URLSearchParams(location.search).get("highlight") ?? "");
        if (!terms.length) return;
        const walker = document.createTreeWalker(document.querySelector("main"), NodeFilter.SHOW_TEXT, node =>
            node.parentElement.closest(".katex, script, style") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT);
        const nodes = [];
        while (walker.nextNode()) nodes.push(walker.currentNode);
        for (const node of nodes) {
            const lower = node.data.toLowerCase();
            if (!terms.some(term => lower.includes(term))) continue;
            const marked = document.createDocumentFragment();
            appendMarked(marked, node.data, terms);
            node.replaceWith(marked);
        }
    }
    function unmarkPage() {
        for (const mark of document.querySelectorAll("main mark")) mark.replaceWith(mark.textContent);
    }
    async function search() {
        const query = bar.value;
        const terms = splitTerms(query);
        outer.classList.toggle("hidden", !terms.length);
        if (!terms.length) return list.replaceChildren();
        header.textContent = "Loading…";
        try {
            sections ??= load();
            const found = (await sections).map(section => [score(section, terms), section])
                .filter(([points]) => points).sort((a, b) => b[0] - a[0] || a[1].title.length - b[1].title.length);
            if (bar.value !== query) return;
            header.textContent = `${found.length} results for “${query}”`;
            list.replaceChildren(...found.slice(0, MAX_RESULTS).map(([, section]) => resultItem(section, terms)));
        } catch (error) {
            sections = undefined;
            header.textContent = `Search failed: ${error.message}`;
        }
    }
    function show(visible) {
        wrapper.classList.toggle("hidden", !visible);
        toggle.setAttribute("aria-expanded", String(visible));
        if (visible) return bar.select();
        bar.blur();
        remember("");
    }
    // Keeps the query in the address, so that reload, Back and old `?search=` links bring it back.
    function remember(query) {
        const url = new URL(location);
        if (query) url.searchParams.set("search", query);
        else url.searchParams.delete("search");
        if (url.href !== location.href) history.replaceState(history.state, "", url);
    }
    window.search = {hasFocus: () => document.activeElement === bar};
    toggle.addEventListener("click", () => show(wrapper.classList.contains("hidden")));
    bar.addEventListener("input", () => {
        search();
        remember(bar.value);
    });
    document.getElementById("mdbook-searchbar-outer").addEventListener("submit", event => event.preventDefault());
    // While an input method composes, e.g. Pinyin, the keys belong to it.
    wrapper.addEventListener("keydown", event => {
        if (event.isComposing) return;
        const links = [...list.querySelectorAll("a")];
        const step = {ArrowDown: 1, ArrowUp: -1}[event.key];
        if (event.key === "Enter" && event.target === bar) links[0]?.click();
        if (!step) return;
        event.preventDefault();
        (links[links.indexOf(document.activeElement) + step] ?? bar).focus();
    });
    document.addEventListener("keydown", event => {
        if (event.isComposing || event.ctrlKey || event.metaKey || event.altKey) return;
        if (event.key === "Escape") {
            unmarkPage();
            return show(false);
        }
        if (event.target.closest("input, textarea, [contenteditable]")) return;
        if (event.key === "/" || event.key === "s") {
            event.preventDefault();
            show(true);
        }
    });
    markPage();
    const query = new URLSearchParams(location.search).get("search");
    if (query) {
        bar.value = query;
        show(true);
        search();
    }
})();
