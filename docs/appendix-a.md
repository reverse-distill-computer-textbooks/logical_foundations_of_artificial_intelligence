# Appendix A. Independent practice

These original prompts and checks track the thirteen topics addressed by the book’s answer appendix. They are not answers to the source’s exercises.

## A.1 Ask what a representation preserves

Two displays share the same color but differ in position. Can a color-only representation answer which one is nearest the entrance? **Check:** not unless the mapping from color to position is independently guaranteed. Choose the vocabulary after specifying the query.

## A.2 Separate predicates and object names

Represent “every blue folder is filed” and “folder p is blue.” **Check:** use a rule Blue(x) → Filed(x) and fact Blue(p), with p a constant. Filed(p) follows; Filed(q) does not without further facts.

## A.3 Find a countermodel

From P → Q and Q, can you infer P? **Check:** P=false, Q=true satisfies both premises but falsifies the claimed result. Looking for a countermodel often diagnoses an inference error faster than expanding a derivation.

## A.4 Resolve on one complementary literal

Resolve ¬Logged(x) ∨ Readable(x) with Logged(box). **Check:** substitute x=box and eliminate the Logged pair, leaving Readable(box). Renaming a variable in the first clause before resolution does not change the conclusion.

## A.5 Distinguish preference from restriction

What differs between prioritizing shorter clauses and refusing to consider longer ones? **Check:** prioritization changes order; a hard cutoff can discard a needed intermediate. If proving completeness, address both fairness and discarded branches.

## A.6 Test a default after a new observation

Suppose crates are normally empty, but a scale reading confirms this crate is loaded. **Check:** withdrawing the empty default is expected for a defeasible inference. It would not be justified if empty had been conclusively observed and the observations were being treated as jointly accurate.

## A.7 Find a separating example

One rule predicts rapid drying from airflow, another from low humidity. All training examples either have both conditions or neither. **Check:** a case with airflow and high humidity makes different predictions and is useful for distinguishing the rules, provided the outcome is reliably measured.

## A.8 Compute before interpreting the evidence

A fault has prior probability 1/10. A flag occurs for 9/10 of faults and 1/10 of non-faults. **Check:** probability of a fault given the flag is 0.09/(0.09+0.09)=1/2, not 9/10. The base rate matters.

## A.9 Distinguish truth from knowledge

In every world compatible with a curator's observations the object is in cabinet A or B; in some worlds it is in A and in the others B. **Check:** the curator knows the disjunction, but does not know either disjunct individually.

## A.10 Keep object language and metalanguage apart

Does a fact saying a string is derivable imply that a reader accepts the corresponding claim? **Check:** not without a bridge principle connecting derivability and acceptance. A fact about a representation is not automatically a fact about the represented object's world.

## A.11 Name the frame commitment

Turning off a spotlight does not change the crate's location in a simple model. **Check:** encode location persistence or use a justified successor convention. Merely omitting location effects in a bare classical axiom set does not establish that location stays fixed.

## A.12 Check a failed precondition

A plan calls Move first, but the brake starts engaged. **Check:** even if the goal ignores brake position, Move is illegal in the initial state. A Release action must precede it if that is the only way to establish its precondition.

## A.13 Recognize when memory is enough

A reading-room lamp toggles only when someone presses a button; the button's current state alone cannot indicate current lamp mode. **Check:** keep the mode and, if presses are represented by held levels, detect the rising edge. A one-bit mode plus an input-edge record can suffice; symbolic deliberation need not be involved.
