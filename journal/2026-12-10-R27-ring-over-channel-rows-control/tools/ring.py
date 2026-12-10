import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGB")
W, H = im.size
px = im.load()
ys = {}
for y in range(H):
    n = 0
    xs = []
    for x in range(0, min(W, 700)):
        if px[x, y] == (0, 176, 244):
            n += 1; xs.append(x)
    if n:
        ys[y] = (n, min(xs), max(xs))
# group consecutive y
groups = []
for y in sorted(ys):
    if groups and y - groups[-1][1] <= 1:
        groups[-1][1] = y; groups[-1][2] = max(groups[-1][2], ys[y][0])
        groups[-1][3] = min(groups[-1][3], ys[y][1]); groups[-1][4] = max(groups[-1][4], ys[y][2])
    else:
        groups.append([y, y, ys[y][0], ys[y][1], ys[y][2]])
print(W, H, [tuple(g) for g in groups])
