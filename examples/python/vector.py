"""Fixed-capacity vector with a fill pointer; no automatic growth."""
import sys


class Vector:
    def __init__(self, capacity):
        if capacity < 0:
            raise ValueError("negative capacity")
        self._slots = [0] * capacity
        self._fill = 0

    def push(self, value):
        if self._fill == len(self._slots):
            return None
        i = self._fill
        self._slots[i] = value
        self._fill += 1
        return i

    def pop(self):
        if not self._fill:
            return None
        self._fill -= 1
        return self._slots[self._fill]

    def active(self):
        return self._slots[:self._fill]

    def slot(self, i):
        if not 0 <= i < len(self._slots):
            raise IndexError(i)
        return self._slots[i]


def test():
    for capacity in range(5):
        for pattern in range(256):
            v, oracle = Vector(capacity), []
            for i in range(8):
                if pattern & (1 << i):
                    expected = None if len(oracle) == capacity else len(oracle)
                    if expected is not None:
                        oracle.append(i)
                    assert v.push(i) == expected
                else:
                    assert v.pop() == (oracle.pop() if oracle else None)
                assert v.active() == oracle
    v = Vector(1)
    assert (v.push(7), v.pop(), v.slot(0), v.active()) == (0, 7, 7, [])
    print("1280 vector traces and retained-slot check passed.")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        v = Vector(3)
        v.push(4)
        v.push(9)
        popped = v.pop()
        print(f"capacity=3 active={v.active()} popped={popped} inactive-slot={v.slot(1)}")
