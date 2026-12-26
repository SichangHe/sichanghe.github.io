use vstd::prelude::*;

verus! {

struct Record {
    seq: u64,
    value: Option<u64>,
}

struct Image {
    inside: Record,
    outside: Record,
    cap: u64,
}

spec fn empty() -> Record {
    Record { seq: 0, value: None }
}

spec fn valid(r: Record) -> bool {
    r.seq == 0 ==> r.value == None::<u64>
}

spec fn vmax(a: u64, b: u64) -> u64 {
    if a >= b { a } else { b }
}

spec fn best(s: Image) -> Record {
    if s.inside.seq >= s.outside.seq { s.inside } else { s.outside }
}

spec fn inv(s: Image, t: Record) -> bool {
    valid(s.inside) && valid(s.outside) && valid(t)
    && (s.inside.seq == s.outside.seq ==> s.inside == s.outside)
    && best(s).seq <= t.seq
    && (best(s).seq == t.seq ==> best(s) == t)
    && (best(s).seq < t.seq ==> t.seq <= s.cap)
}

// None means Unknown; Some(None) means definitive absence.
spec fn read(s: Image) -> Option<Option<u64>> {
    if best(s).seq >= s.cap { Some(best(s).value) } else { None }
}

proof fn read_sound(s: Image, t: Record)
    requires inv(s, t),
    ensures read(s).is_some() ==> read(s) == Some(t.value),
{
    if best(s).seq >= s.cap {
        assert(best(s).seq == t.seq);
        assert(best(s) == t);
    }
}

spec fn widen(s: Image, c: u64) -> Image {
    Image { inside: s.inside, outside: s.outside, cap: c }
}

proof fn widening_sound(s: Image, t: Record, c: u64)
    requires inv(s, t), c >= s.cap,
    ensures inv(widen(s, c), t),
        read(widen(s, c)).is_some() ==> read(widen(s, c)) == read(s),
{
    assert(best(widen(s, c)) == best(s));
}

spec fn purged() -> Image {
    Image { inside: empty(), outside: empty(), cap: 0 }
}

// Inside summarizes every surviving record selected for compaction.
// Outside summarizes every surviving record not selected.
proof fn publish_purge(s: Image, t: Record, c: u64, new_root: bool)
    requires inv(s, t), s.outside.seq == 0,
        s.inside.seq > s.cap, s.inside.value == None::<u64>,
    ensures t.value == None::<u64>,
        inv(if new_root { widen(purged(), c) } else { s },
            if new_root { empty() } else { t }),
        read(if new_root { widen(purged(), c) } else { s }).is_some()
            ==> read(if new_root { widen(purged(), c) } else { s }) == Some(t.value),
{
    assert(best(s) == s.inside);
    assert(best(s).seq == t.seq);
    assert(best(s) == t);
    assert(inv(purged(), empty()));
    widening_sound(purged(), empty(), c);
    read_sound(s, t);
    read_sound(widen(purged(), c), empty());
}

// A subsequent failure loses the inside run and raises the cap.
spec fn lose_inside(s: Image) -> Image {
    Image { inside: empty(), outside: s.outside,
            cap: vmax(s.cap, s.inside.seq) }
}

proof fn subsequent_loss(s: Image, t: Record)
    requires inv(s, t),
    ensures inv(lose_inside(s), t),
{
    let a = lose_inside(s);
    assert(best(a) == s.outside);
    if s.inside.seq <= s.outside.seq {
        assert(best(s) == s.outside);
    } else {
        assert(best(s) == s.inside);
        assert(s.outside.seq < t.seq);
        if t.seq == s.inside.seq {
            assert(t.seq <= a.cap);
        } else {
            assert(t.seq <= s.cap);
        }
    }
}

spec fn cost(r: u64, c: u64, w: nat) -> nat {
    if r < c { w } else { 0 }
}

// The maximum is the cheapest safe constant bound for two cells.
proof fn segment_min(a: u64, b: u64, x: u64, y: u64,
                     wx: nat, wy: nat, c: u64)
    requires c >= a, c >= b,
    ensures cost(x, vmax(a,b), wx) + cost(y, vmax(a,b), wy)
         <= cost(x,c,wx) + cost(y,c,wy),
{
    assert(vmax(a,b) <= c);
    assert(cost(x,vmax(a,b),wx) <= cost(x,c,wx));
    assert(cost(y,vmax(a,b),wy) <= cost(y,c,wy));
}

}

fn main() {}