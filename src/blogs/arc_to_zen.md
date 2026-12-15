# Moving from Arc to Zen: the Tricky Bits

(Drafted by an agent from my migration; reviewed and edited by me.)

Finally, I have to ditch Arc.

I held on for years, because Arc brought real innovations.
Its vertical tab bar hides itself and leaves no window bar, so
pages get the whole screen.
One key opens a fuzzy search over open tabs and history,
the way code editors have let us jump to files for a long time.

I held on so hard that I had not updated Arc for a very long time, just to
keep full uBlock Origin, which needs the Manifest V2 that Chromium dropped.
Then Arc updated itself anyway, and uBlock Origin was gone.
Still, migrating browsers is such a pain that
I procrastinated for about a year.

Now Arc is being sunset.
The Browser Company announced that on December 22, 2026,
["You will no longer be able to access or use Arc on macOS or
Windows."](https://tidbits.com/2026/10/26/the-browser-company-kicks-arc-to-the-curb-on-22-december-2026/)
**I should not have trusted a company with proprietary software I use
all day.**

So I looked at alternatives and found Zen, an open-source Firefox fork with
Arc-style Spaces, appealing.
So far, it holds up.
Zen can import from Arc, but **its importer leaves a lot behind**.
That is no real problem these days: I can just say what I want and
let Claude do it.
Below is what the importer missed, and how Claude filled each gap,
in case you want to move too.

## History: the magic needs all of it

History is what makes Arc feel magical.
I press Command-T, type a few words, and land on the exact page I want,
even one I visited years ago.
That only works if the new browser has my whole history.

Zen's importer takes only the last 180 days, at most 2000 pages, and
just the last few visits to each page.
(If you raise the limits in `about:config`, do not set days to `0`:
it means zero days, not "no limit".)

So I asked Claude to copy the history straight into Zen's database.
Both browsers keep history in SQLite, so most of it is renaming columns and
converting timestamps.
The one interesting snag: each Firefox history row carries a `url_hash`,
computed by a C++ function that plain `sqlite3` does not have.
Claude rewrote it in a few lines of Python:

```python
G = 0x9E3779B9
def hs(b):
    h = 0
    for c in b:
        h = ((((h << 5) | (h >> 27)) & 0xFFFFFFFF) ^ c) * G & 0xFFFFFFFF
    return h

def url_hash(url):
    b = url.encode()
    i = b.find(b":", 0, 50)  # scheme colon, first 50 bytes only
    prefix = hs(b[:i]) & 0xFFFF if i >= 0 else 0
    return (prefix << 32) + hs(b[:1500])
```

It matched every row Zen had already written.
Now Command-T in Zen finds my old pages again.

## Cookies: logged out of everything

Zen's importer does not move cookies at all, so
I would have had to log in to every site again.
Claude decrypted Arc's cookies with the key macOS keeps in the Keychain and
wrote them into Zen.
One surprise: newer Chromium versions put a 32-byte hash of the site's
domain in front of each decrypted cookie, which has to be cut off.
Every cookie came over, and I stayed logged in.

## Extensions: same names, scattered settings

Most of my extensions exist for Firefox under the same name, but
searching by name also finds look-alikes, so
check the user count before installing one.
Their settings are harder.
Arc keeps them in its own database files that Firefox cannot read, so
Claude extracted them, and I imported the ones with an import button
(Vimium, SponsorBlock, DeArrow) and redid the rest by hand.

My Arc "Boosts" were a surprise too: most of them were actually
userscripts inside an extension, so they moved straight into Violentmonkey.

## Two traps, if your agent scripts it

- **Never write into the app.**
  The usual way to preinstall Firefox extensions adds a file inside
  `Zen.app`, which breaks its code signature, and
  macOS then calls the app "damaged".
  Putting the extensions in the profile folder works instead.
- **Find the profile Zen really uses.**
  Zen locks its first profile in `profiles.ini`, so
  settings written to any other profile are silently ignored.

Always work on a copy of the profile, with Zen closed.

## Scripts

The scripts Claude wrote are at [github.com/SichangHe/arc-to-zen-gotchas](https://github.com/SichangHe/arc-to-zen-gotchas).

---

Note: this was Zen 1.24.2b; the Arc importer may behave differently in other versions.

*2026-11-13*
