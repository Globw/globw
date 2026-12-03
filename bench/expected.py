"""Works out every benchmark's expected output without running any benchmark program,
for full.py's EXPECTED table: closed forms where there is one, otherwise the plainest
direct computation (arrays instead of hash maps, exact decimal or math.fsum sums).

    python expected.py
"""
import math
from decimal import Decimal as D, getcontext

getcontext().prec = 50


def fib(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


def primes_up_to(n):
    # an independent count: the sieve over a bytearray, slice assignment
    flags = bytearray([1]) * (n + 1)
    flags[0:2] = b"\x00\x00"
    for i in range(2, math.isqrt(n) + 1):
        if flags[i]:
            flags[i * i::i] = bytes(len(range(i * i, n + 1, i)))
    return sum(flags)


def main():
    out = {}
    out["fibb"] = fib(35)
    q, r = divmod(200_000_000, 7)
    out["sumb"] = q * 21 + sum(range(1, r + 1))
    out["sieve"] = primes_up_to(10_000_000)
    n = 20_000_000
    out["ew"] = D(10) * D(2).sqrt() * D(n * (n - 1) // 2)
    n = 50_000_000
    out["reduce"] = 20 * (D(n * (n - 1) // 2) + D((n - 1) * n * (2 * n - 1) // 6).sqrt() + D(n - 1) / 2)
    out["matmul"] = 1200 ** 3 * 10
    try:
        import numpy as np
        n = 20_000_000
        a = np.arange(n, dtype=np.float64) + 1.0
        t = math.fsum(np.exp(a * 1e-7)) + math.fsum(np.log(a)) + math.fsum(np.sin(a))
        out["trans"] = round(10 * t)
    except ImportError:
        out["trans"] = "needs NumPy"

    # strings: length of "k" + the digits of (i*r) mod 1000, and how many are 7
    total = hits = 0
    for r in range(1, 11):
        for i in range(1, 300001):
            v = (i * r) % 1000
            total += 1 + len(str(v))
            hits += v == 7
    out["strings"] = total * 1000000 + hits

    # dict: plain arrays indexed by the key (no hashing at all)
    p = 200003
    acc = [0] * p
    seen = [False] * p
    for i in range(1, 1000001):
        k = (i * 7919) % p
        acc[k] += i
        seen[k] = True
    w = [0] * 5000
    wseen = [False] * 5000
    for i in range(1, 500001):
        j = (i * 31) % 5000
        w[j] += i % 10
        wseen[j] = True
    s = sum(v % 1000 for v in acc) + sum(w[j] * (j % 7) for j in range(5000))
    out["dict"] = s * 1000000 + sum(seen) + sum(wseen)

    # sort: a counting pass instead of a comparison sort is too big (2^31 values),
    # so Python's built-in sorted() over the same generator
    x, vals = 42, []
    for _ in range(2000000):
        x = (x * 1103515245 + 12345) % 2147483648
        vals.append(x)
    vals = sorted(vals)
    c = 0
    for i, v in enumerate(vals, 1):
        c = (c + i * (v % 1000003)) % 1000000007
    out["sort"] = c

    # alloc: the objects only carry (i, r); the sum is arithmetic
    out["alloc"] = sum((i * r) % 7 for r in range(1, 11) for i in range(1, 300001))

    for k, v in out.items():
        print(f"{k:8} {v}")


if __name__ == "__main__":
    main()
