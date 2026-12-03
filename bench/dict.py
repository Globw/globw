# Hash maps: 1,000,000 updates on 200,003 int keys, then 500,000 on 5,000 string keys.
d = {}
words = {}
for i in range(1, 1000001):
    k = (i * 7919) % 200003
    if k in d:
        d[k] = d[k] + i
    else:
        d[k] = i
for i in range(1, 500001):
    w = "w" + str((i * 31) % 5000)
    words[w] = words.get(w, 0) + i % 10
s = 0
for k in range(200003):
    s += d.get(k, 0) % 1000
for i in range(5000):
    s += words["w" + str(i)] * (i % 7)
print(s * 1000000 + len(d) + len(words))
