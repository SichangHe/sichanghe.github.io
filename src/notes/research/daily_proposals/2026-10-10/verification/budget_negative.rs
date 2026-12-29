include!("budget.rs");

verus! {
proof fn overspend()
{
    let tracked one = Budget { remaining: 1nat };
    let tracked rest = spend(one, 2);
}
}
