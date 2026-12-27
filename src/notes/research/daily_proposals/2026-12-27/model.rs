use vstd::prelude::*;
use vstd::iset::lemma_iset_new;

verus! {

// Use ISet for potentially infinite mathematical sets.
// In particular, a reflexive relation over all integers cannot be finite.
// API: https://verus-lang.github.io/verus/guide/spec_lib.html

// Each node identifies a policy-specific audit obligation.
// The trusted root is intended to belong to every demand set.
// Relation r is reflexive, transitive accepted-evidence reachability.

spec fn covers(d: ISet<int>, g: ISet<int>) -> bool {
    forall |x: int| #[trigger] d.contains(x) ==> g.contains(x)
}

spec fn closed(r: ISet<(int, int)>, g: ISet<int>) -> bool {
    forall |x: int, y: int|
        #[trigger] r.contains((x, y)) && g.contains(x)
        ==> g.contains(y)
}

spec fn reflexive(r: ISet<(int, int)>) -> bool {
    forall |x: int| #[trigger] r.contains((x, x))
}

spec fn transitive(r: ISet<(int, int)>) -> bool {
    forall |x: int, y: int, z: int|
        #![trigger r.contains((x, y)), r.contains((y, z))]
        r.contains((x, y)) && r.contains((y, z))
        ==> r.contains((x, z))
}

spec fn reachable_from(d: ISet<int>, r: ISet<(int, int)>, x: int) -> bool {
    exists |s: int| d.contains(s) && #[trigger] r.contains((s, x))
}

spec fn closure(d: ISet<int>, r: ISet<(int, int)>) -> ISet<int> {
    ISet::new(|x: int| reachable_from(d, r, x))
}

spec fn replaceable(a: ISet<int>, b: ISet<int>, r: ISet<(int, int)>) -> bool {
    forall |x: int| #[trigger] b.contains(x) ==> reachable_from(a, r, x)
}

// Explicitly establish the membership semantics of closure.
// Library lemma: https://verus-lang.github.io/verus/verusdoc/vstd/iset/fn.lemma_iset_new.html
proof fn closure_membership(d: ISet<int>, r: ISet<(int, int)>, x: int)
    ensures
        closure(d, r).contains(x) == reachable_from(d, r, x),
{
    lemma_iset_new(|y: int| reachable_from(d, r, y), x);
}

// Introduce reachability using a concrete existential witness.
proof fn reachable_intro(d: ISet<int>, r: ISet<(int, int)>, s: int, x: int)
    requires
        d.contains(s),
        r.contains((s, x)),
    ensures
        reachable_from(d, r, x),
{
    assert(exists |t: int| d.contains(t) && #[trigger] r.contains((t, x)));
}

// Any feasible coverage set for A also covers B.
proof fn substitution_sound(
    a: ISet<int>, b: ISet<int>, r: ISet<(int, int)>, g: ISet<int>,
)
    requires
        covers(a, g),
        closed(r, g),
        replaceable(a, b, r),
    ensures covers(b, g),
{
    assert forall |x: int| #[trigger] b.contains(x)
        implies g.contains(x) by {
        assert(reachable_from(a, r, x));
        let s = choose |s: int| a.contains(s) && r.contains((s, x));
        assert(a.contains(s));
        assert(r.contains((s, x)));
        assert(g.contains(s));
        assert(g.contains(x));
    }
    assert(covers(b, g));
}

// Establish that implication closure is itself a coverage set.
proof fn closure_properties(d: ISet<int>, r: ISet<(int, int)>)
    requires reflexive(r), transitive(r),
    ensures covers(d, closure(d, r)), closed(r, closure(d, r)),
{
    let g = closure(d, r);

    assert forall |x: int| #[trigger] d.contains(x)
        implies g.contains(x) by {
        assert(r.contains((x, x)));
        reachable_intro(d, r, x, x);
        closure_membership(d, r, x);
        assert(g.contains(x));
    }
    assert(covers(d, g));

    assert forall |x: int, y: int|
        #[trigger] r.contains((x, y)) && g.contains(x)
        implies g.contains(y) by {
        closure_membership(d, r, x);
        assert(reachable_from(d, r, x));
        let s = choose |s: int| d.contains(s) && r.contains((s, x));
        assert(d.contains(s));
        assert(r.contains((s, x)));
        assert(r.contains((x, y)));
        assert(r.contains((s, y)));
        reachable_intro(d, r, s, y);
        closure_membership(d, r, y);
        assert(g.contains(y));
    }
    assert(closed(r, g));
}

// If substitution fails, closure(A) distinguishes A from B.
proof fn substitution_countermodel(
    a: ISet<int>, b: ISet<int>, r: ISet<(int, int)>,
)
    requires
        reflexive(r), transitive(r),
        !replaceable(a, b, r),
    ensures
        covers(a, closure(a, r)),
        closed(r, closure(a, r)),
        !covers(b, closure(a, r)),
{
    closure_properties(a, r);
    let g = closure(a, r);

    if covers(b, g) {
        assert forall |x: int| #[trigger] b.contains(x)
            implies reachable_from(a, r, x) by {
            assert(g.contains(x));
            closure_membership(a, r, x);
            assert(reachable_from(a, r, x));
        }
        assert(replaceable(a, b, r));
        assert(false);
    }
    assert(!covers(b, g));
}

} // verus!

fn main() {}