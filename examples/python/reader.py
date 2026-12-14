"""Read one data form, never evaluate it. ASCII tokens, lists, comments."""
import re
import sys


def read(text):
    if not text.isascii() or len(text) > 4096:
        raise ValueError("input limit")
    tokens = iter(re.findall(r';[^\n]*|[()]|[^(); \t\r\n]+', text))
    tokens = (t for t in tokens if not t.startswith(';'))

    def form(t, depth):
        if depth > 32:
            raise ValueError("nesting limit")
        if t == '(':
            children = []
            for child in tokens:
                if child == ')':
                    return tuple(children)
                children.append(form(child, depth + 1))
            raise ValueError("unclosed list")
        if re.fullmatch(r'[+-]?[0-9]+', t):
            n = int(t)
            if not -(2**63) <= n < 2**63:
                raise ValueError("integer range")
            return n
        if re.fullmatch(r'[a-zA-Z][a-zA-Z0-9-]*', t):
            return t.upper()
        raise ValueError("unsupported token")

    result = form(next(tokens, ""), 0)
    if next(tokens, None) is not None:
        raise ValueError("multiple forms")
    return result


def render(x):
    if isinstance(x, tuple):
        return "(" + " ".join(map(render, x)) + ")"
    return str(x)


def test():
    for n in range(-128, 128):
        x = f"(a {n} (b))"
        value = read(x)
        assert value == ("A", n, ("B",))
        assert read(render(value)) == value
    assert read("(a; comment )\n ())") == ("A", ())
    assert read("-9223372036854775808") == -(2**63)
    for x in ["", "(", ")", "a b", "#.(run)", "(a . b)", "'a",
              '"s"', "é", "9223372036854775808", "("*34+"a"+")"*34,
              "a"*4097]:
        try:
            read(x)
        except ValueError:
            continue
        raise AssertionError(x)
    print("256 reader round trips and edge cases passed.")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        print(render(read("(item -12 (red blue) ; optional label\n ())")))
