// Objects: 10 rounds of 300,000 small objects kept in a list, read back, then dropped.
// Each object is its own heap allocation, as in the garbage-collected languages.
#include <cstdio>
#include <memory>
#include <vector>
struct Point {
    long long x, y;
    Point(long long x, long long y) : x(x), y(y) {}
};
int main() {
    long long s = 0;
    for (long long r = 1; r <= 10; r++) {
        std::vector<std::unique_ptr<Point>> pts;
        for (long long i = 1; i <= 300000; i++) pts.push_back(std::make_unique<Point>(i, r));
        for (const auto& p : pts) s += (p->x * p->y) % 7;
    }
    printf("%lld\n", s);
}
