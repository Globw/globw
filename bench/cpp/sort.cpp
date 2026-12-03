// Sorting: 2,000,000 pseudo-random integers (a linear congruential generator), sorted
// with the standard library's sort, then an order-dependent checksum.
#include <algorithm>
#include <cstdio>
#include <vector>
int main() {
    std::vector<long long> a;
    long long x = 42;
    for (int i = 0; i < 2000000; i++) {
        x = (x * 1103515245 + 12345) % 2147483648LL;
        a.push_back(x);
    }
    std::sort(a.begin(), a.end());
    long long c = 0;
    for (long long i = 1; i <= 2000000; i++) c = (c + i * (a[i - 1] % 1000003)) % 1000000007;
    printf("%lld\n", c);
}
