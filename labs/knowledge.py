"""Fact knowledge in a finite partition; announcements restrict live worlds."""
import sys

def knows(world, cells, live, fact):
    assert live >> world & 1
    return all(fact >> i & 1 for i,c in enumerate(cells)
               if c == cells[world] and live >> i & 1)

def announce(live, fact):
    return live & fact

def test():
    for a in range(8):
        cells = [(a >> i) & 1 for i in range(3)]
        for b in range(8):
            for p in range(8):
                live = announce(7, b)
                survivors = {i for i in range(3) if b >> i & 1}
                for w in survivors:
                    counterexamples = {i for i in survivors if cells[i] == cells[w] and not p >> i & 1}
                    assert knows(w,cells,live,p) == (not counterexamples)

if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        cells = [0, 0, 1]
        print(f"gallery lamp known before: {int(knows(0,cells,7,5))}")
        print(f"gallery lamp known after: {int(knows(0,cells,announce(7,5),5))}")
