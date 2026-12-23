use vstd::prelude::*;

verus! {
type Bits = Seq<bool>;
type Rows = Seq<Bits>;

spec fn ordered(h: Seq<nat>, b: nat, m: nat) -> bool
    decreases h.len()
{
    h.len() == 0 || (b <= h[0] < m && ordered(h.drop_first(), h[0], m))
}

spec fn header(h: Seq<nat>, b: nat, m: nat) -> Bits
    decreases m - b, h.len()
{
    if b >= m { Seq::empty() }
    else if h.len() > 0 && h[0] == b {
        seq![true] + header(h.drop_first(), b, m)
    } else { seq![false] + header(h, b + 1, m) }
}
spec fn read(t: Bits, b: nat) -> Seq<nat>
    decreases t.len()
{
    if t.len() == 0 { Seq::empty() }
    else if t[0] { seq![b] + read(t.drop_first(), b) }
    else { read(t.drop_first(), b + 1) }
}

proof fn counts(h: Seq<nat>, b: nat, m: nat)
    requires b <= m, ordered(h, b, m),
    ensures header(h,b,m).len() == m - b + h.len(), read(header(h,b,m), b) == h,
    decreases m - b, h.len()
{
    let t = header(h,b,m);
    if b == m {
        assert(h =~= Seq::<nat>::empty());
    } else if h.len() > 0 && h[0] == b {
        counts(h.drop_first(), b, m);
        assert(t.drop_first() =~= header(h.drop_first(), b, m));
        assert(seq![b] + h.drop_first() =~= h);
    } else {
        counts(h, b + 1, m);
        assert(t.drop_first() =~= header(h, b + 1, m));
    }
}

spec fn send(r: Rows, d: nat) -> Bits
    decreases d
{
    if d == 0 { Seq::empty() }
    else { send(r, (d-1) as nat) + Seq::new(r.len(), |i: int| r[i][d-1]) }
}

proof fn slot(r: Rows, d: nat, i: int, j: nat)
    requires 0 <= i < r.len(), j < d, d <= r[i].len(),
    ensures send(r,d).len() == d*r.len(), send(r,d)[j*r.len()+i] == r[i][j as int],
    decreases d
{
    let p = (d-1) as nat;
    assert(d*r.len() == p*r.len() + r.len()) by(nonlinear_arith)
        requires d == p+1;
    if j < p {
        slot(r,p,i,j);
        assert(j*r.len()+i < p*r.len()) by(nonlinear_arith)
            requires j < p, 0 <= i < r.len();
    } else if p > 0 {
        slot(r,p,i,0);
    } else {
        assert(send(r,0).len() == 0);
        assert(p*r.len() == 0) by(nonlinear_arith) requires p == 0;
    }
}
spec fn unpack(w: Seq<u8>) -> Bits {
    Seq::new(w.len()*8, |k: int| (w[k/8] >> ((k%8) as u8)) & 1u8 == 1u8)
}

spec fn base(active: nat, cached: nat, depth: int) -> int {
    if active == cached { depth } else { -1 }
}

spec fn install(active: nat, cached: nat, depth: int, v: nat, d: nat, ok: bool, w: Seq<u8>, size: nat) -> int {
    let prior = base(active,cached,depth);
    if v == active && ok && d > prior && w.len() == (size+7)/8 { d as int }
    else { prior }
}

proof fn decode(h: Seq<nat>, m: nat, r: Rows, active: nat, cached: nat, depth: int, v: nat,
                d: nat, ok: bool, w: Seq<u8>, i: int)
    requires
        ordered(h,0,m), r.len() == h.len(), 0 <= i < r.len(), d <= r[i].len(),
        ok && v == active && w.len() == (m+h.len()+d*r.len()+7)/8 ==>
            unpack(w).take((m+h.len()+d*r.len()) as int) == header(h,0,m) + send(r,d),
    ensures ({
        let next = install(active,cached,depth,v,d,ok,w,m+h.len()+d*r.len());
        let prior = base(active,cached,depth);
        next == prior || (next == d && d > prior && v == active && ok && w.len() == (m+h.len()+d*r.len()+7)/8 &&
            read(unpack(w).take((m+h.len()) as int),0)[i] == h[i] &&
            forall|j: nat| j < d ==>
                unpack(w)[m+h.len()+j*h.len()+i] == r[i][j as int])
    }),
{
    let n = h.len();
    let start = m+n;
    let size = start+d*n;
    if install(active,cached,depth,v,d,ok,w,size) != base(active,cached,depth) {
        counts(h,0,m);
        let t = unpack(w);
        assert(t.len() >= size);
        assert(t.take(start as int) =~= header(h,0,m));
        assert forall|j: nat| j < d implies t[start+j*n+i] == r[i][j as int] by {
            slot(r,d,i,j);
            assert(j*n+i < d*n) by(nonlinear_arith)
                requires j < d, 0 <= i < n;
            assert(t.take(size as int)[start+j*n+i] == send(r,d)[j*n+i]);
        }
    }
}
}
fn main() {}