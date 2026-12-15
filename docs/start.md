# Start here

A machine can prove that a lamp is on, lack the information to know it is on, or find a plan that would turn it on. Those are different claims. The book’s central thread is to say which claim you are making before choosing a representation or an algorithm.

## Edition and route

Use the [publisher’s 1987 edition](https://www.sciencedirect.com/book/monograph/9780934613316/logical-foundations-of-artificial-intelligence) and the [chapter index](../CHAPTERS.md). Start with [Chapter 2](02.md) for modelling, then [Chapter 4](04.md) for proofs and [Chapter 5](05.md) for proof search. [Chapter 6](06.md) asks what changes when conclusions can be withdrawn. [Chapter 9](09.md) adds an agent’s information, while [Chapter 12](12.md) moves from inferring truths to choosing actions.

![Three claims that should not be conflated](../diagrams/claims.svg)

## Knowledge lab

Explore a finite set of possible worlds and see how public information narrows it: [Python](../labs/knowledge.py) · [Rust](../labs/knowledge.rs). A fact in the actual world can be true without being known; the other worlds that remain possible are what matter.

## Regression lab

Work backward from a goal through an action with explicit preconditions and effects: [Python](../labs/regression.py) · [Rust](../labs/regression.rs). Compare the regressed goal against independently executing the action in small states. This is a finite teaching model, not a general planner.

Run the labs with the [lab instructions](../labs/README.md). Try the [original practice appendix](appendix-a.md) and the [cross-chapter review](review.md).
