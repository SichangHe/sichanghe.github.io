# Moving from Arc Browser to Zen: the Tricky Bits

I migrated from Arc to Zen about a month ago.
This memo talks about where I had to intervene, to serve as a reference in
case anyone is doing the same:

- Unlimited browsing history.
- Cookies, so I stay logged in.
- Browser extensions I use.

Example code of what you may want to run is in
[my arc-to-zen-gotchas repo](https://github.com/SichangHe/arc-to-zen-gotchas).

Overall, I've not had much complaint about Zen.

Arc is being sunset in a few days, so
I am finally rushing this memo out after (lots of) procrastination.
Below is the memo itself.

---

Finally, I have to ditch Arc.

I held on for years—Arc brought real innovations code editors have had for
decades: auto-hide vertical tab bar, maximum free screen space,
pinning tabs instead of bookmarks, and a single keyboard shortcut for
switching tabs and choosing from history.

Arc is proprietary, so I kind of knew I was on borrowed time.
When Chromium dropped Manifest V2, I stopped updating Arc so
I could keep uBlock Origin.[^ubo] Then, Arc updated itself anyway and
broke uBlock Origin.
Still, migrating browsers is such a pain that I procrastinated for
about another year.

[^ubo]: uBlock Origin is the best ad blocker, and it does not work with Manifest V3.

Now Arc is being sunset.
Not only that,
[The Browser Company announced they would remotely disable Arc instances on
December 22,
2026](https://tidbits.com/2026/10/26/the-browser-company-kicks-arc-to-the-curb-on-22-december-2026/),
an outrageous move.
I take this as a lesson to never trust a company with software I rely on.

Long story short: I looked at alternatives and decided
[Zen Browser](https://zen-browser.app/) would suit my needs.
Zen is an open-source Firefox fork with Arc-style Spaces, and **so far,
it has held up.**

Zen can import from Arc, but **its importer leaves a lot behind**.
This would have been a big hassle back in the day, but
nowadays it just means I had to make Claude some wishes, and
it took only an hour or two in total.

## Unlimited browsing history

History was what made Arc smooth.
I press <kbd>Command</kbd><kbd>T</kbd>, type a few words, and
easily choose the exact page I want,
even one I visited years ago.[^vimium_history]

[^vimium_history]: Technically, Vimium offers the same thing, but it is less well-integrated and
may not work in some tabs.

Unfortunately, Zen's importer takes only the last 180 days, at most 2000 pages,
and just the last few visits to each page. That's useless.

This somehow cannot be configured to be unlimited in e.g.
<about:config>, so I asked Claude to
copy the history straight into Zen's database.
Both browsers keep history in SQLite, so most of it is renaming columns and
converting timestamps.
Claude told me one interesting snag:
each Firefox history row carries a `url_hash`, computed by a C++ function that
plain `sqlite3` does not have.
Claude rewrote it in a few lines of Python to
match the rows Zen had already written.

Now <kbd>Command</kbd><kbd>T</kbd> in Zen finds my old pages again.

## Cookies, so I stay logged in

Zen's importer does not move cookies at all, so I would have had to log in to
every site again.

Claude decrypted Arc's cookies with the key macOS keeps in the Keychain and
wrote them into Zen. One surprise:
newer Chromium versions put a 32-byte hash of the site's domain in front of
each decrypted cookie, which has to be cut off.
Every cookie came over, and I mostly stayed logged in.

## Browser extensions

This is the most tedious part by far.

Most of my extensions exist for Firefox under the same name, but
getting the settings to carry over is harder.
Arc keeps them in its own database files that Firefox cannot read, so
Claude extracted them, and I imported the ones with an import button (Vimium,
SponsorBlock, DeArrow) and redid the rest by hand.

Arc "Boosts" did not survive.
Claude claimed it had exported them, but it had found the wrong data, so
the Boosts were lost, and I rewrote some of them by hand.
I should have used a user script extension in the first place.

## Where Claude messed up

Writing into the app.
To preinstall Firefox extensions, Claude added a file inside `Zen.app`, which
broke its code signature, and macOS then calls the app "damaged".
Putting the extensions in the profile folder works instead.

Finding the correct profile.
Zen locks its first profile in `profiles.ini`, so settings written to
any other profile are silently ignored.
What did the trick was writing to the profile Zen actually uses, with
Zen closed.

## Small uncomfortable bits

Tab switching did not sort by last-visited, and
instead was like other browsers and used the order they show up in the tab bar.
Turns out I needed to set `browser.ctrlTab.sortByRecentlyUsed = true` in
<about:config>.

Pinning tabs is <kbd>Shift</kbd><kbd>Command</kbd><kbd>D</kbd> instead of
<kbd>Command</kbd><kbd>D</kbd>. I've been getting this wrong.

Arc "profiles" are replaced with "containers" in Zen and only isolate cookies.
Though, I think that shares a bit more in terms of settings and
is actually a better design.

---

Note: this was Zen 1.24.2b; the Arc importer may behave differently in
other versions.

*Started: 2026-11-13. Finished: 2026-12-19.*
