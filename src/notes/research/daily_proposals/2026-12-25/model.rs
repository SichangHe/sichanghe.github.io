use vstd::prelude::*;

verus! {

// Labels: 0 = supported, 1 = refuted, 2 = abstain.
// t and f are nonnegative integer hypothesis weights.
pub open spec fn loss(d: u8, t: int, f: int) -> int {
    if d == 0 { 4 * f }
    else if d == 1 { 4 * t }
    else { t + f }
}

pub open spec fn risk(t: int, f: int) -> int {
    if 4 * f <= 4 * t && 4 * f <= t + f {
        4 * f
    } else if 4 * t <= t + f {
        4 * t
    } else {
        t + f
    }
}

// Exact minimum-loss terminal decision in the finite model.
pub fn choose(t: u64, f: u64) -> (d: u8)
    requires
        t <= u64::MAX / 4,
        f <= u64::MAX / 4,
    ensures
        d <= 2,
        loss(d, t as int, f as int) == risk(t as int, f as int),
{
    let a = 4 * f;
    let b = 4 * t;
    let c = t + f;
    if a <= b && a <= c { 0 }
    else if b <= c { 1 }
    else { 2 }
}

pub proof fn risk_is_minimum(t: int, f: int)
    ensures
        risk(t, f) <= 4 * f,
        risk(t, f) <= 4 * t,
        risk(t, f) <= t + f,
{
    if 4 * f <= 4 * t && 4 * f <= t + f {
        assert(risk(t, f) == 4 * f);
    } else if 4 * t <= t + f {
        assert(4 * t <= 4 * f);
    } else {
        assert(t + f <= 4 * f);
    }
}

// An observation partitions a fixed weighted world set.
// Optimal unconstrained terminal loss cannot increase.
pub proof fn partition_bound(
    t0: int, f0: int, t1: int, f1: int,
)
    requires t0 >= 0, f0 >= 0, t1 >= 0, f1 >= 0,
    ensures
        risk(t0, f0) + risk(t1, f1)
            <= risk(t0 + t1, f0 + f1),
{
    risk_is_minimum(t0, f0);
    risk_is_minimum(t1, f1);
    let t = t0 + t1;
    let f = f0 + f1;
    if 4 * f <= 4 * t && 4 * f <= t + f {
        assert(risk(t, f) == 4 * f);
    } else if 4 * t <= t + f {
        assert(risk(t, f) == 4 * t);
    } else {
        assert(risk(t, f) == t + f);
    }
}

// Four equal-weight worlds: truth is XOR of two observations.
// Either observation alone has zero decision value.
// Observing both completely resolves the modeled verdict.
pub proof fn complementary_observations()
    ensures
        risk(2, 2) == 4,
        risk(1, 1) + risk(1, 1) == risk(2, 2),
        2 * risk(1, 0) + 2 * risk(0, 1) == 0,
{
    assert(risk(2, 2) == 4);
    assert(risk(1, 1) == 2);
    assert(risk(1, 0) == 0);
    assert(risk(0, 1) == 0);
}

// Both contingent branches must fit, not merely their average.
pub fn feasible(
    remaining: u64, first: u64, left: u64, right: u64,
) -> (ok: bool)
    ensures ok <==> (
        first as int + left as int <= remaining as int &&
        first as int + right as int <= remaining as int
    ),
{
    if first > remaining {
        false
    } else {
        let rest = remaining - first;
        left <= rest && right <= rest
    }
}

}

fn main() {}