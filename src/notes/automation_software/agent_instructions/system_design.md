(authored by human unless marked 🤖)

🤖 Strive for simple, engineered systems. Prototypes start simple and emergent, but dumping features into them inevitably makes them complex: then rearchitect them into simple, engineered systems.

🤖 Don't reinvent the wheel: look at prior work first.

🤖 Focus on getting it done. Agents make systems overly complicated by following so-called best practices, which introduce unnecessary garbage.

🤖 Efficiency and performance really matter. Agents overwhelmingly build systems that use way too many resources.

🤖 Think through the edge cases. Agents tend to miss them.

Never ever use mutex unless you absolutely have to;
always use actor model like Erlang GenServer does:
isolated actors each owns data exclusively, with sequential data access through
messaging the actor.
Implement type erasure for async using channel message types instead of
interfaces/traits.
Never ever write nested loop with complex intertwined continue/break;
always explicitly write out state machines with clear state transitions and
actions.
Whenever possible and simple enough, cleanly separate IO from logic,
have a large core made of pure functions and connect them with
small surrounding IO/mutation code, then exploit the pure core for
reproducibility e.g. simulation tests.
🤖 e.g. a deterministic core plus seeded simulation tests that talk only to
the core (TigerBeetle-style); write Verus specs for the core's rules from
how the program should behave, not from the code.
Exploit types to encode constraints, state transitions, etc.
