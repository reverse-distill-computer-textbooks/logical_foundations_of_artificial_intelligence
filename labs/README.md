# Logic and planning labs

From the repo root, run:

```sh
for n in knowledge regression; do
  python3 labs/$n.py --test
  rustc --edition=2021 -D warnings --test labs/$n.rs -o /tmp/gn-$n-test
  /tmp/gn-$n-test
  rustc --edition=2021 -D warnings labs/$n.rs -o /tmp/gn-$n
  python3 labs/$n.py
  /tmp/gn-$n
done
```

## Gallery announcement

[Python](knowledge.py) · [Rust](knowledge.rs). A cell label represents indistinguishability to one observer. Knowledge of a propositional fact means it holds at all surviving worlds in the observer's cell. A truthful public announcement keeps only worlds satisfying the uttered fact; it does not alter world valuations. This is a supplemental model update, not a claim about nested announcements. The tests check 512 triples of cell labels, announced facts, and queried facts on three worlds (1,536 actual-world queries).

## Book cart regression

[Python](regression.py) · [Rust](regression.rs). With disjoint unconditional add/delete lists, a positive precondition and both signs of goal literals, regression computes exactly the states where the action is applicable and yields a goal state. It removes guaranteed effects from the goal, rejects opposite effects, and intersects with preconditions. The tests replay states fluent by fluent for 46,656 combinations. This is one-step deterministic regression, not a planner and not a model of conditional effects.
