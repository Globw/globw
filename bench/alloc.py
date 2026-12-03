# Objects: 10 rounds of 300,000 small objects kept in a list, read back, then dropped.
class Point:
    def __init__(self, x, y):
        self.x = x
        self.y = y


s = 0
for r in range(1, 11):
    pts = []
    for i in range(1, 300001):
        pts.append(Point(i, r))
    for p in pts:
        s += (p.x * p.y) % 7
print(s)
