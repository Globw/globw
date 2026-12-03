# Strings: build 300,000 short strings, join them, upper-case, split, measure; 10 rounds.
total = 0
hits = 0
for r in range(1, 11):
    parts = []
    for i in range(1, 300001):
        parts.append("k" + str((i * r) % 1000))
    joined = ",".join(parts)
    pieces = joined.upper().split(",")
    for p in pieces:
        total += len(p)
        if p == "K7":
            hits += 1
print(total * 1000000 + hits)
