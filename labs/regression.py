"""Regress a conjunction of positive and negative goals through one action."""
import sys

def holds(state, pos, neg):
    return state & pos == pos and state & neg == 0

def regress(pre, add, delete, pos, neg):
    assert not add & delete and not pos & neg
    if delete & pos or add & neg:
        return None
    required = pre | (pos & ~add)
    forbidden = neg & ~delete
    return None if required & forbidden else (required, forbidden)

def test():
    for pre in range(8):
        for add in range(8):
            for delete in range(8):
                if add & delete:
                    continue
                for pos in range(8):
                    for neg in range(8):
                        if pos & neg:
                            continue
                        guess = regress(pre,add,delete,pos,neg)
                        for state in range(8):
                            before = guess is not None and holds(state,*guess)
                            # Independently replay each of the three fluents.
                            after = sum(1 << i for i in range(3)
                                if add >> i & 1 or (state >> i & 1 and not delete >> i & 1))
                            assert before == (holds(state,pre,0) and holds(after,pos,neg))

if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        # Bits: dock ready, cart parked, aisle obstructed.
        pos, neg = regress(1,2,4,2,4)
        print(f"book cart predecessor: positive={pos}, negative={neg}")
