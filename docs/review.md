# Cross-chapter review

## Truth and information

**Question.** In the actual world, all lights are off. Mira’s observation would be the same if the back light were on. What can Mira correctly claim?

**Answer.** She may truly say all lights are off by luck; she cannot claim to know it under the model. Knowledge of a proposition requires it in every world compatible with her information.

## Negative facts and withdrawn conclusions

**Question.** A catalog application marks every item without a loan record as available. A delayed event records a loan. Is the original conclusion a theorem of first-order logic from the loan records alone?

**Answer.** No. It uses an extra closed-world assumption about completeness of the loan records. Retracting the answer when the snapshot changes is a property of that inference policy, not a failure of classical monotonicity.

## Proving a plan rather than proposing one

**Question.** A planner proposes “place parcel on shelf.” Why is the effect of the action not enough to verify the plan?

**Answer.** The action has to be enabled in its predecessor state, and any other desired facts have to survive. Replaying the plan with an independent transition model can reveal missed preconditions and destructive effects.
