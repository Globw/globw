// Strings: build 300,000 short strings, join them, upper-case, split, measure; 10 rounds.
#include <cctype>
#include <cstdio>
#include <string>
#include <vector>
int main() {
    long long total = 0, hits = 0;
    for (int r = 1; r <= 10; r++) {
        std::vector<std::string> parts;
        for (long long i = 1; i <= 300000; i++) parts.push_back("k" + std::to_string((i * r) % 1000));
        std::string joined;
        for (size_t i = 0; i < parts.size(); i++) {
            if (i) joined += ',';
            joined += parts[i];
        }
        for (char& ch : joined) ch = (char)std::toupper((unsigned char)ch);
        std::vector<std::string> pieces;
        size_t start = 0;
        while (true) {
            size_t comma = joined.find(',', start);
            pieces.push_back(joined.substr(start, comma == std::string::npos ? std::string::npos : comma - start));
            if (comma == std::string::npos) break;
            start = comma + 1;
        }
        for (const std::string& p : pieces) {
            total += (long long)p.size();
            if (p == "K7") hits++;
        }
    }
    printf("%lld\n", total * 1000000 + hits);
}
