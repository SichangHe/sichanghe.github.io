"""Try the theme's scripts in Google Chrome, on the finished output of build.sh.

Usage: uv run --no-project --with playwright python scripts/test_theme.py OUTPUT
Takes about 10 s and 1 GB of memory. Covers what broke before: see README.md.
"""

import functools
import http.server
import re
import sys
import threading

from playwright.sync_api import Page, expect, sync_playwright


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def press(page: Page, target: str, key: str, composing: bool) -> None:
    """A key press as the page sees it; `composing`: it belongs to e.g. Pinyin input."""
    page.evaluate(
        """([target, key, isComposing]) => document.querySelector(target).dispatchEvent(
            new KeyboardEvent("keydown", {key, isComposing, bubbles: true, cancelable: true}))""",
        [target, key, composing],
    )


def test(page: Page, site: str) -> None:
    bar, links = page.locator("#mdbook-searchbar"), page.locator("#mdbook-searchresults a")

    # Search opens in view, also far down a long page.
    page.goto(f"{site}/notes/research/agent_frontier.html")
    page.evaluate("window.scrollTo(0, document.body.scrollHeight / 2)")
    assert page.evaluate("window.scrollY") > 1000, "the test page is too short"
    press(page, "body", "/", composing=True)
    expect(bar).to_be_hidden()
    press(page, "body", "/", composing=False)
    expect(bar).to_be_in_viewport()
    expect(bar).to_be_focused()

    # Words with a dash or quotes find pages, and the query survives a reload.
    for query in ['"rust"', "git-lfs"]:
        bar.fill(query)
        expect(links.first).to_be_visible()
        text = links.first.locator("xpath=..").inner_text().lower()
        assert re.search(query.strip('"').split("-")[0], text), f"{query} found: {text}"
    page.reload()
    expect(bar).to_have_value("git-lfs")
    expect(links.first).to_be_visible()

    # Keys that pick a Chinese word do nothing else; afterwards they work.
    here = page.url
    press(page, "#mdbook-searchbar", "Enter", composing=True)
    press(page, "#mdbook-searchbar", "Escape", composing=True)
    page.wait_for_timeout(300)
    assert page.url == here, "Enter opened a result while a word was being typed"
    expect(bar).to_be_visible()
    press(page, "#mdbook-searchbar", "Escape", composing=False)
    expect(bar).to_be_hidden()

    # The arrows in the sidebar open a section.
    section = page.locator("#mdbook-sidebar li.chapter-item:not(.expanded):has(> ol)").first.element_handle()
    section.query_selector(".chapter-fold-toggle").click()
    assert "expanded" in section.get_attribute("class"), "a section opens"

    # Shortcuts for the sidebar and the page contents.
    sidebar = page.locator("#mdbook-sidebar-toggle-anchor")
    assert sidebar.is_checked(), "the sidebar starts open on a wide screen"
    page.keyboard.press("Control+Shift+B")
    expect(page.locator("#page-toc")).to_be_visible()
    page.keyboard.press("Control+b")
    assert not sidebar.is_checked(), "Ctrl+B closes the sidebar"


def test_phone(page: Page, site: str) -> None:
    """Where the sidebar starts closed and covers the text."""
    page.goto(f"{site}/blogs/perfect_grayscale.html")
    contents, pages = page.locator("#page-toc"), page.locator("mdbook-sidebar-scrollbox")
    page.locator("#toc-toggle").click()
    expect(contents).to_be_in_viewport()
    contents.locator("a").nth(2).click()
    expect(contents).not_to_be_in_viewport()
    assert "#" in page.url, "a chosen heading is shown"
    page.locator("#mdbook-sidebar-toggle").click()
    expect(pages).to_be_in_viewport()
    expect(contents).to_be_hidden()
    page.locator("#mdbook-sidebar-toggle").click()
    formula = """Math.max(...[...document.querySelectorAll(".katex-display")].map(it => (it.scrollLeft = 999, it.scrollLeft)))"""
    assert page.evaluate(formula) > 0, "wide formulas scroll"
    page.locator(".menu-title").click()
    page.wait_for_url(f"{site}/")


handler = functools.partial(Quiet, directory=sys.argv[1])
with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as server, sync_playwright() as playwright:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    browser = playwright.chromium.launch(channel="chrome")
    try:
        page = browser.new_page(viewport={"width": 1400, "height": 800})
        page.set_default_timeout(10_000)
        test(page, f"http://127.0.0.1:{server.server_port}")
        phone = browser.new_page(viewport={"width": 390, "height": 844})
        phone.set_default_timeout(10_000)
        test_phone(phone, f"http://127.0.0.1:{server.server_port}")
    finally:
        browser.close()
        server.shutdown()
print("theme: all fine")
