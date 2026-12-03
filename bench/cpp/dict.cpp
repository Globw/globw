// Hash maps: 1,000,000 updates on 200,003 int keys, then 500,000 on 5,000 string keys.
#include <cstdio>
#include <string>
#include <unordered_map>
int main() {
    std::unordered_map<long long, long long> d;
    std::unordered_map<std::string, long long> words;
    for (long long i = 1; i <= 1000000; i++) {
        long long k = (i * 7919) % 200003;
        auto it = d.find(k);
        if (it != d.end()) it->second += i;
        else d[k] = i;
    }
    for (long long i = 1; i <= 500000; i++) {
        std::string w = "w" + std::to_string((i * 31) % 5000);
        auto it = words.find(w);
        words[w] = (it == words.end() ? 0 : it->second) + i % 10;
    }
    long long s = 0;
    for (long long k = 0; k <= 200002; k++) {
        auto it = d.find(k);
        s += (it == d.end() ? 0 : it->second) % 1000;
    }
    for (long long i = 0; i < 5000; i++) s += words.at("w" + std::to_string(i)) * (i % 7);
    printf("%lld\n", s * 1000000 + (long long)d.size() + (long long)words.size());
}
