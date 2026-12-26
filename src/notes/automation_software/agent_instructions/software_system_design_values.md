<!-- authored by human unless marked 🤖 -->

Think about how the system does or does not reflect the following values, and
optimize for them.

Robustness and correctness are the most important.

Approachability and Simplicity need a high lower bound so it can be understood.
Keep rules, in code and in instructions, as simple as possible:
find the smallest set of simple rules that covers every case,
instead of adding a special rule per bug;
where possible, make it mechanically checkable (state machine, Verus proof, test).
E.g., voice control has modes standby, input, and command;
input and command are entered only from standby and return only to standby,
which replaced a pile of special cases.

Maintainability is necessary if we want long-term development.
Composability helps here, e.g. separation of concerns among modules.

Try to have Observability, Debuggability, Transparency,
Operability whenever possible.

After the above, optimize development Velocity by making it as easy as
possible to add features, fix bugs, and test.

Provide the Performance needed. Optimize this after the other values above.
The key is to avoid unnecessary work as much as possible.
High Efficiency: use no more CPU, memory, IO, etc. than needed.

Focus on Availability and Resiliency if the use case demands it.
Design fault tolerance, redundancy, graceful degradation, and
damage isolation if needed.

Consider Safety, Security, Integrity, Thoroughness, Rigor when applicable.

If interfacing with other software, consider Compatibility, Extensibility,
Expressiveness, Interoperability, Stability.

Build high Portability only if confirmed needed.

Reasoning only helps, not ensures.
Good evaluation is key to ensuring and knowing we meet above values.
