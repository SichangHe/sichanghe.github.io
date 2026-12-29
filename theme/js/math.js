(() => {
    function setup() {
        const sidebar = document.querySelector("mdbook-sidebar-scrollbox");
        const menu = document.querySelector(".left-buttons");
        const headings = [...document.querySelectorAll("main :is(h1,h2,h3,h4,h5,h6) > a.header")];
        if (sidebar && menu && headings.length) {
            const toc = document.createElement("div");
            toc.id = "page-toc";
            toc.className = "sidebar-scrollbox";
            toc.hidden = true;
            const list = document.createElement("ul");
            const entries = headings.map(heading => {
                const item = document.createElement("li");
                item.style.marginInlineStart = `${(Number(heading.parentElement.tagName.slice(1)) - 1) * 0.75}rem`;
                const link = document.createElement("a");
                link.href = heading.getAttribute("href");
                link.replaceChildren(...[...heading.childNodes].map(node => node.cloneNode(true)));
                item.append(link);
                list.append(item);
                return {heading, link};
            });
            toc.append(list);
            sidebar.after(toc);
            const button = document.createElement("button");
            button.id = "toc-toggle";
            button.className = "icon-button";
            button.type = "button";
            button.title = "Toggle this page's contents (Ctrl/Command+Shift+B)";
            button.setAttribute("aria-label", "Toggle this page's contents");
            button.setAttribute("aria-controls", "page-toc");
            button.setAttribute("aria-expanded", "false");
            button.innerHTML = // The sign ☷, drawn like the icons beside it.
                '<span class="fa-svg" aria-hidden="true"><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 448 512"><path d="M32 64h128a32 32 0 0 1 0 64h-128a32 32 0 0 1 0-64zM288 64h128a32 32 0 0 1 0 64h-128a32 32 0 0 1 0-64zM32 224h128a32 32 0 0 1 0 64h-128a32 32 0 0 1 0-64zM288 224h128a32 32 0 0 1 0 64h-128a32 32 0 0 1 0-64zM32 384h128a32 32 0 0 1 0 64h-128a32 32 0 0 1 0-64zM288 384h128a32 32 0 0 1 0 64h-128a32 32 0 0 1 0-64z"/></svg></span>';
            menu.children[0].after(button);
            function centerActive() {
                const offset = active.link.getBoundingClientRect().top - toc.getBoundingClientRect().top;
                toc.scrollTop += offset - toc.clientHeight / 2;
            }
            const sidebarOpen = document.getElementById("mdbook-sidebar-toggle-anchor");
            const toggleSidebar = () => document.getElementById("mdbook-sidebar-toggle").click();
            function show(contents) {
                toc.hidden = !contents;
                sidebar.hidden = contents;
                button.setAttribute("aria-expanded", String(contents));
                if (contents && active) centerActive();
            }
            button.addEventListener("click", () => {
                if (sidebarOpen.checked) return show(toc.hidden);
                toggleSidebar();
                show(true);
            });
            // The sidebar's own button always opens the list of pages.
            sidebarOpen.addEventListener("change", () => { if (sidebarOpen.checked) show(false); });
            // Where the sidebar covers the text, make way for the chosen heading.
            list.addEventListener("click", e => {
                if (e.target.closest("a") && document.body.clientWidth < 1080) toggleSidebar();
            });
            let active;
            function update() {
                let current = entries[0];
                for (const entry of entries) {
                    if (entry.heading.getBoundingClientRect().top > window.innerHeight / 3) break;
                    current = entry;
                }
                if (active === current) return;
                active?.link.classList.remove("active");
                active?.link.removeAttribute("aria-current");
                active = current;
                active.link.classList.add("active");
                active.link.setAttribute("aria-current", "location");
                if (!toc.hidden) centerActive();
            }
            document.addEventListener("scroll", update, {passive: true});
            update();
        }
        for (const data of document.querySelectorAll("data.katex-src")) {
            data.title = "Click to copy source.";
            data.addEventListener("click", () => navigator.clipboard?.writeText(data.value).catch(console.error));
        }
    }
    if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", setup, {once: true});
    else setup();
})();
