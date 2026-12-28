use vstd::prelude::*;

verus! {

broadcast use vstd::set::group_set_lemmas;

type Tag = (int, int);

// One logical root request at one protected resource.
// A tag contains a generation and a unique local operation ID.
ghost struct Gate {
    newest: int,
    running: int,
    live: Set<Tag>,
    issued: Set<Tag>,
}

spec fn init() -> Gate {
    Gate { newest: 0, running: 0,
        live: Set::empty(), issued: Set::empty() }
}

spec fn inv(s: Gate) -> bool {
    0 <= s.running <= s.newest &&
    (forall |t: Tag| #[trigger] s.live.contains(t)
        ==> t.0 == s.running && s.issued.contains(t))
}

proof fn init_ok()
    ensures inv(init()),
{}

spec fn observe(s: Gate, g: int) -> Gate {
    if g > s.newest {
        Gate { newest: g, ..s }
    } else { s }
}

spec fn enabled(s: Gate, t: Tag) -> bool {
    t.0 == s.newest && !s.issued.contains(t) &&
    (s.live.is_empty() || s.running == t.0)
}

spec fn start(s: Gate, t: Tag) -> Gate {
    if enabled(s, t) {
        Gate { running: t.0,
            live: s.live.insert(t),
            issued: s.issued.insert(t), ..s }
    } else { s }
}

// Finish corresponds to actual termination, not cancellation.
spec fn finish(s: Gate, t: Tag) -> Gate {
    if s.live.contains(t) {
        Gate { live: s.live.remove(t), ..s }
    } else { s }
}

proof fn observe_ok(s: Gate, g: int)
    requires inv(s),
    ensures inv(observe(s, g)),
        s.newest <= observe(s, g).newest,
        observe(s, g).live == s.live,
{}

proof fn start_ok(s: Gate, t: Tag)
    requires inv(s),
    ensures inv(start(s, t)),
        start(s, t).newest == s.newest,
        enabled(s, t) ==> start(s, t).live.contains(t),
        !enabled(s, t) ==> start(s, t) == s,
{
    if enabled(s, t) {
        let n = start(s, t);
        assert forall |x: Tag| #[trigger] n.live.contains(x)
            implies x.0 == n.running && n.issued.contains(x)
        by {
            if x != t {
                assert(s.live.contains(x));
                assert(!s.live.is_empty());
                assert(s.running == t.0);
                assert(x.0 == s.running);
                assert(s.issued.contains(x));
            }
        }
    }
}

proof fn finish_ok(s: Gate, t: Tag)
    requires inv(s),
    ensures inv(finish(s, t)),
        finish(s, t).newest == s.newest,
        !finish(s, t).live.contains(t),
        !s.live.contains(t) ==> finish(s, t) == s,
{
    let n = finish(s, t);
    assert forall |x: Tag| #[trigger] n.live.contains(x)
        implies x.0 == n.running && n.issued.contains(x)
    by {
        assert(s.live.contains(x));
    }
}

proof fn no_mixed_generations(s: Gate, a: Tag, b: Tag)
    requires inv(s), s.live.contains(a), s.live.contains(b),
    ensures a.0 == b.0,
{}

proof fn reject_stale(s: Gate, t: Tag)
    requires t.0 < s.newest,
    ensures start(s, t) == s,
{}

proof fn replacement_waits(s: Gate, old: Tag, new: Tag)
    requires inv(s), s.live.contains(old), old.0 < new.0,
    ensures !enabled(s, new), start(s, new) == s,
{
    assert(!s.live.is_empty());
    assert(s.running == old.0);
}

}

fn main() {}