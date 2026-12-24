use vstd::prelude::*;

verus! {

// Costs are staging chunks required to evacuate movable buffers.
// Each sequence position denotes a distinct backing allocation.
spec fn prefix(c: Seq<u64>, n: nat) -> int
    decreases n,
{
    if n == 0 { 0 } else {
        prefix(c, (n - 1) as nat) + c[(n - 1) as int] as int
    }
}

spec fn selected(c: Seq<u64>, p: Seq<int>, n: nat) -> int
    decreases n,
{
    if n == 0 { 0 } else {
        selected(c, p, (n - 1) as nat)
            + c[p[(n - 1) as int]] as int
    }
}

spec fn sorted(c: Seq<u64>) -> bool {
    forall|i: int, j: int|
        #![trigger c[i], c[j]]
        0 <= i && i <= j && j < c.len() ==> c[i] <= c[j]
}

// Strictly increasing indices enumerate any distinct selection.
spec fn valid(c: Seq<u64>, p: Seq<int>) -> bool {
    (forall|i: int| 0 <= i && i < p.len()
        ==> 0 <= #[trigger] p[i] && p[i] < c.len())
    && (forall|i: int| 0 <= i && i + 1 < p.len()
        ==> #[trigger] p[i] < p[i + 1])
}

proof fn rank(c: Seq<u64>, p: Seq<int>, i: nat)
    requires valid(c, p), i < p.len(),
    ensures i as int <= p[i as int],
    decreases i,
{
    assert(0 <= p[i as int]);
    if i > 0 {
        let j = (i - 1) as nat;
        rank(c, p, j);
        assert(p[j as int] < p[i as int]);
    }
}

// No other selection of n distinct movable buffers is cheaper.
proof fn cheapest(c: Seq<u64>, p: Seq<int>, n: nat)
    requires
        sorted(c), valid(c, p),
        n <= c.len(), n <= p.len(),
    ensures prefix(c, n) <= selected(c, p, n),
    decreases n,
{
    if n > 0 {
        let j = (n - 1) as nat;
        cheapest(c, p, j);
        rank(c, p, j);
        assert(p[j as int] < c.len());
        assert(c[j as int] <= c[p[j as int]]);
        assert(prefix(c, n) == prefix(c, j) + c[j as int] as int);
        assert(selected(c, p, n) == selected(c, p, j)
            + c[p[j as int]] as int);
    }
}

proof fn monotone(c: Seq<u64>, a: nat, b: nat)
    requires a <= b, b <= c.len(),
    ensures prefix(c, a) <= prefix(c, b),
    decreases b,
{
    if a < b {
        let j = (b - 1) as nat;
        monotone(c, a, j);
        assert(prefix(c, b) == prefix(c, j) + c[j as int] as int);
        assert(0 <= c[j as int] as int);
    }
}

// Executable feasibility check, avoiding integer overflow.
// Caller checks that enough candidates exist and supplies
// cap = min(free staging chunks, reclamation copy budget).
fn affordable(c: &Vec<u64>, k: usize, cap: u64) -> (ok: bool)
    requires k <= c@.len(),
    ensures ok == (prefix(c@, k as nat) <= cap as int),
{
    let mut i: usize = 0;
    let mut left = cap;
    while i < k
        invariant
            i <= k,
            k <= c@.len(),
            prefix(c@, i as nat) + left as int == cap as int,
        decreases k - i,
    {
        let x = c[i];
        assert(prefix(c@, (i as nat + 1) as nat)
            == prefix(c@, i as nat) + x as int);
        if x > left {
            proof {
                monotone(c@, (i as nat + 1) as nat, k as nat);
            }
            return false;
        }
        left = left - x;
        i = i + 1;
    }
    true
}

}

fn main() {}