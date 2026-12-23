use vstd::prelude::*;
verus! {
struct Req { size: nat, paid: nat, gap: nat }
spec fn cost(q: Seq<Req>, i: int) -> nat {
    if 0 <= i < q.len() { q[i].paid } else { 0 }
}
spec fn total(a: Seq<nat>) -> nat
    decreases a.len()
{
    if a.len() == 0 { 0 } else { total(a.drop_last()) + a.last() }
}
spec fn ok(q: Seq<Req>, h: nat, b: nat, a: Seq<nat>, f: nat, c: nat) -> bool {
    &&& total(a) + f == c
    &&& h == cost(q, 0)
    &&& h <= b
    &&& forall|i: int| 0 <= i < q.len() ==>
        (0 < #[trigger] q[i].size <= c && q[i].paid == q[i].gap + cost(q, i+1))
}
proof fn start(b: nat, c: nat)
    ensures ok(Seq::empty(), 0, b, Seq::empty(), c, c)
{}
proof fn arrive(q: Seq<Req>, h: nat, b: nat, a: Seq<nat>, f: nat, c: nat, w: nat)
    requires ok(q,h,b,a,f,c), 0 < w <= c
    ensures ok(q.push(Req { size: w, paid: 0, gap: 0 }),h,b,a,f,c)
{
    let t = q.push(Req { size: w, paid: 0, gap: 0 });
    assert forall|i: int| 0 <= i < t.len() implies
        (0 < #[trigger] t[i].size <= c && t[i].paid == t[i].gap + cost(t,i+1)) by {
        if i < q.len() { assert(q[i].size <= c); }
    }
}
proof fn bound(q: Seq<Req>, h: nat, b: nat, a: Seq<nat>, f: nat, c: nat, i: int)
    requires ok(q,h,b,a,f,c), 0 <= i < q.len()
    ensures q[i].paid <= h <= b
    decreases i
{
    if i > 0 {
        bound(q,h,b,a,f,c,i-1);
        assert(q[i-1].size <= c);
    }
}
proof fn exact(q: Seq<Req>, h: nat, b: nat, a: Seq<nat>, f: nat, c: nat, k: int)
    requires ok(q,h,b,a,f,c), 0 < k < q.len()
    ensures h + q[k].size <= b <==> (forall|i: int| 0 <= i < k ==> #[trigger] q[i].paid + q[k].size <= b)
{
    if h + q[k].size > b { assert(q[0].paid + q[k].size > b); }
    else { assert forall|i: int| 0 <= i < k implies #[trigger] q[i].paid + q[k].size <= b by {
        bound(q,h,b,a,f,c,i);
    } }
}
spec fn grantable(q: Seq<Req>, h: nat, b: nat, f: nat, k: int) -> bool {
    0 <= k < q.len() && q[k].size <= f &&
        (k == 0 || (q[0].size > f && h + q[k].size <= b))
}
fn can_take(first: bool, front: usize, size: usize, free: usize, paid: usize, limit: usize)
    -> (yes: bool)
    requires paid <= limit
    ensures forall|q: Seq<Req>, k: int| 0 <= k < q.len() && first == (k == 0)
        && q[0].size == front && q[k].size == size ==>
        yes == #[trigger] grantable(q,paid as nat,limit as nat,free as nat,k)
{
    size <= free && (first || (front > free && size <= limit - paid))
}
proof fn priority(q: Seq<Req>, h: nat, b: nat, f: nat, k: int)
    requires 0 < k < q.len(), q[0].size <= f
    ensures grantable(q,h,b,f,0), !grantable(q,h,b,f,k)
{}
spec fn splice(q: Seq<Req>, k: int, w: nat) -> Seq<Req> {
    Seq::new((q.len()-1) as nat, |i: int|
        if i < k { Req { size: q[i].size, paid: q[i].paid + w,
            gap: q[i].gap + if i+1 == k { q[k].gap + w } else { 0 } } }
        else { q[i+1] })
}
spec fn head(q: Seq<Req>, h: nat, k: int, w: nat) -> nat {
    if k == 0 { (h - q[0].gap) as nat } else { h + w }
}
spec fn debit(q: Seq<Req>, k: int, take: bool) -> nat {
    if take { q[k].size } else { 0 }
}
proof fn depart(q: Seq<Req>, h: nat, b: nat, a: Seq<nat>, f: nat, c: nat, k: int, take: bool)
    requires ok(q,h,b,a,f,c), 0 <= k < q.len(), take ==> grantable(q,h,b,f,k)
    ensures ({
        let w = debit(q,k,take);
        let t = splice(q,k,w);
        &&& ok(t,head(q,h,k,w),b,if take { a.push(w) } else { a },(f-w) as nat,c)
        &&& forall|i: int| 0 <= i < k ==> #[trigger] t[i].paid == q[i].paid + w
        &&& forall|i: int| k <= i < t.len() ==> #[trigger] t[i] == q[i+1]
    })
{
    let w = debit(q,k,take);
    let t = splice(q,k,w);
    assert(q[0].size <= c);
    assert(q[k].size <= c);
    assert(a.push(w).drop_last() =~= a);
    assert(cost(t,0) == head(q,h,k,w));
    assert forall|i: int| 0 <= i < t.len() implies
        (0 < #[trigger] t[i].size <= c && t[i].paid == t[i].gap + cost(t,i+1)) by {
        assert(q[i].size <= c);
        assert(q[i+1].size <= c);
    }
}
proof fn refund(a: Seq<nat>, j: int)
    requires 0 <= j < a.len()
    ensures total(a.update(j,0)) + a[j] == total(a)
    decreases a.len()
{
    if j+1 == a.len() {
        assert(a.update(j,0).drop_last() =~= a.drop_last());
    } else {
        refund(a.drop_last(),j);
        assert(a.update(j,0).drop_last() =~= a.drop_last().update(j,0));
    }
}
proof fn release(q: Seq<Req>, h: nat, b: nat, a: Seq<nat>, f: nat, c: nat, j: int)
    requires ok(q,h,b,a,f,c), 0 <= j < a.len(), a[j] > 0
    ensures ok(q,h,b,a.update(j,0),f+a[j],c), a.update(j,0)[j] == 0
{ refund(a,j); }
}
fn main() {}