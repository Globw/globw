# Sorting: 2,000,000 pseudo-random integers (a linear congruential generator), sorted
# with the standard library's sort, then an order-dependent checksum.
a = []
x = 42
for i in range(2000000):
    x = (x * 1103515245 + 12345) % 2147483648
    a.append(x)
a.sort()
c = 0
for i in range(1, 2000001):
    c = (c + i * (a[i - 1] % 1000003)) % 1000000007
print(c)
