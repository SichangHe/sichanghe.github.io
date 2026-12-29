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
    const TITLE_POINTS = 10;
    const PART_OF_WORD = 0.4;
    const SAME_PAGE = 0.8;
    // Lower case without accents and curly quotes. Keeps the length, so positions fit the original text.
    const fold = text => text.replace(/[‘’]/g, "'").replace(/[“”]/g, '"')
        .replace(/[\u00c0-\u024f\u0370-\u03ff\u1e00-\u1fff]/g, letter => letter.normalize("NFD")[0]).toLowerCase();
    const splitTerms = query => [...new Set(fold(query).split(/[\s"-]+/).filter(Boolean))];
    let sections;
    async function load() {
        const response = await fetch(`${path_to_root}search.json`);
        if (!response.ok) throw new Error(`search.json: ${response.status}`);
        return (await response.json()).map(([url, title, body]) =>
            ({url, title, body, foldedTitle: fold(title), foldedBody: fold(body)}));
    }
    // 1 where `term` is a whole word of `text`, less where it is only part of one, 0 where it is absent.
    function match(text, term) {
        const isLetter = char => char !== undefined && /[\p{L}\p{N}]/u.test(char);
        let at = text.indexOf(term);
        if (at < 0) return 0;
        for (; at >= 0; at = text.indexOf(term, at + 1)) {
            if (!isLetter(text[at - 1]) && !isLetter(text[at + term.length])) return 1;
        }
        return PART_OF_WORD;
    }
    // Sections with any of the terms, best first. Rare terms count more, and so do titles with few other words.
    function rank(sections, terms) {
        const found = sections.map(section => ({section, points: 0, nTerms: 0}));
        for (const term of terms) {
            const points = sections.map(({foldedTitle, foldedBody}) =>
                TITLE_POINTS * match(foldedTitle, term) * (1 + term.length / foldedTitle.length) + match(foldedBody, term));
            const weight = Math.log(1 + sections.length / points.filter(Boolean).length);
            points.forEach((value, i) => {
                found[i].points += value * weight;
                found[i].nTerms += value > 0;
            });
        }
        for (const result of found) result.points *= (result.nTerms / terms.length) ** 2;
        const byPoints = (a, b) => b.points - a.points;
        const ranked = found.filter(({points}) => points).sort(byPoints);
        // Each further section of the same page counts less, so that 1 long page does not fill the list.
        const nBefore = new Map();
        for (const result of ranked) {
            const page = result.section.url.split("#")[0];
            const n = nBefore.get(page) ?? 0;
            nBefore.set(page, n + 1);
            result.points *= SAME_PAGE ** n;
        }
        return ranked.sort(byPoints).map(({section}) => section);
    }
    // Names of the chapters above a page, from the sidebar.
    function chaptersAbove(href) {
        const names = [];
        const own = [...document.querySelectorAll("#mdbook-sidebar li a[href]")].find(link => link.href === href);
        for (let item = own?.closest("li").parentElement.closest("li"); item; item = item.parentElement.closest("li")) {
            const label = item.querySelector("a, span span").cloneNode(true);
            label.querySelector("strong")?.remove();
            names.unshift(label.textContent.trim());
        }
        return names;
    }
    function appendMarked(parent, text, terms) {
        const folded = fold(text);
        let at = 0;
        while (at < text.length) {
            const hits = terms.map(term => [folded.indexOf(term, at), term.length]).filter(([start]) => start >= 0);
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
        link.append(chaptersAbove(new URL(path_to_root + page, location).href).map(name => `${name} » `).join(""));
        appendMarked(link, section.title, terms);
        const excerpt = document.createElement("span");
        excerpt.className = "teaser";
        const first = Math.max(0, Math.min(...terms.map(term => section.foldedBody.indexOf(term)).filter(i => i >= 0), section.body.length) - EXCERPT_CHARS / 4);
        appendMarked(excerpt, section.body.slice(first === section.body.length ? 0 : first, first + EXCERPT_CHARS), terms);
        item.append(link, excerpt);
        return item;
    }
    // Marks the words of a followed search result; Escape or a click on one removes the marks.
    function markPage() {
        const terms = splitTerms(new URLSearchParams(location.search).get("highlight") ?? "")
            .filter(term => !/^[a-z]$/.test(term));
        if (!terms.length) return;
        const walker = document.createTreeWalker(document.querySelector("main"), NodeFilter.SHOW_TEXT, node =>
            node.parentElement.closest(".katex, script, style") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT);
        const nodes = [];
        while (walker.nextNode()) nodes.push(walker.currentNode);
        for (const node of nodes) {
            const folded = fold(node.data);
            if (!terms.some(term => folded.includes(term))) continue;
            const marked = document.createDocumentFragment();
            appendMarked(marked, node.data, terms);
            node.replaceWith(marked);
        }
    }
    function unmarkPage() {
        for (const mark of document.querySelectorAll("main mark")) mark.replaceWith(mark.textContent);
        remember("highlight", "");
    }
    async function search() {
        const query = bar.value;
        const terms = splitTerms(query);
        outer.classList.toggle("hidden", !terms.length);
        if (!terms.length) return list.replaceChildren();
        header.textContent = "Loading…";
        try {
            sections ??= load();
            const found = rank(await sections, terms);
            if (bar.value !== query) return;
            header.textContent = `${found.length} result${found.length === 1 ? "" : "s"} for “${query}”${found.length > MAX_RESULTS ? `, best ${MAX_RESULTS} shown` : ""}`;
            list.replaceChildren(...found.slice(0, MAX_RESULTS).map(section => resultItem(section, terms)));
        } catch (error) {
            sections = undefined;
            header.textContent = `Search failed: ${error.message}`;
        }
    }
    function show(visible) {
        wrapper.classList.toggle("hidden", !visible);
        toggle.setAttribute("aria-expanded", String(visible));
        if (visible) {
            // The box sits at the top of the page.
            window.scrollTo(0, 0);
            return bar.select();
        }
        bar.blur();
        remember("search", "");
    }
    // Keeps a value in the address, so that reload, Back and old `?search=` links bring it back.
    function remember(key, value) {
        const url = new URL(location);
        if (value) url.searchParams.set(key, value);
        else url.searchParams.delete(key);
        if (url.href !== location.href) history.replaceState(history.state, "", url);
    }
    window.search = {hasFocus: () => document.activeElement === bar};
    toggle.addEventListener("click", () => show(wrapper.classList.contains("hidden")));
    bar.addEventListener("input", () => {
        search();
        remember("search", bar.value);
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
    document.querySelector("main").addEventListener("click", event => {
        if (event.target.closest("mark")) unmarkPage();
    });
    markPage();
    const query = new URLSearchParams(location.search).get("search");
    if (query) {
        bar.value = query;
        show(true);
        search();
    }
})();
