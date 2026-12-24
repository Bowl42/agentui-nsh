"""Verify native PNG exports using only Python's standard library.

Run the image-export native steps into out/image-export-pixels.log first,
then python3 tests/image-export-pixels.py out/image-export-pixels.log.
The generated picture is white; the default foreground tint is grayscale.
"""
import base64
import json
import re
import struct
import sys
import zlib


def png(encoded):
    data = base64.b64decode(encoded)
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    at, compressed = 8, b""
    while at < len(data):
        length = struct.unpack(">I", data[at:at + 4])[0]
        kind, chunk = data[at + 4:at + 8], data[at + 8:at + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
            assert depth == 8 and color in (2, 6) and interlace == 0
        if kind == b"IDAT":
            compressed += chunk
        at += length + 12
    channels = 4 if color == 6 else 3
    stride = width * channels
    raw = zlib.decompress(compressed)
    previous = bytearray(stride)
    rows = []
    for y in range(height):
        offset = y * (stride + 1)
        mode, row = raw[offset], bytearray(raw[offset + 1:offset + 1 + stride])
        for x in range(stride):
            left = row[x - channels] if x >= channels else 0
            above = previous[x]
            diagonal = previous[x - channels] if x >= channels else 0
            if mode == 0:
                prediction = 0
            elif mode == 1:
                prediction = left
            elif mode == 2:
                prediction = above
            elif mode == 3:
                prediction = (left + above) // 2
            elif mode == 4:
                p = left + above - diagonal
                distances = [abs(p - left), abs(p - above), abs(p - diagonal)]
                prediction = [left, above, diagonal][distances.index(min(distances))]
            else:
                raise AssertionError(f"Unknown PNG filter {mode}")
            row[x] = (row[x] + prediction) % 256
        rows.append(row)
        previous = row
    def pixel(x, y):
        result = list(rows[y][x * channels:(x + 1) * channels])
        return result if channels == 4 else result + [255]
    return width, height, pixel


payload = json.loads(re.search(r"EXPORTED_PNG (\{[^\n]+\})", open(sys.argv[1]).read())[1])
w, h, mask = png(payload["mask"])
assert (w, h) == (400, 200)
assert mask(40, 40)[3] == 0, mask(40, 40)
assert mask(300, 150)[3] == 0, mask(300, 150)
assert mask(200, 100) == [0, 0, 0, 255], mask(200, 100)
w, h, annotated = png(payload["annotated"])
assert (w, h) == (200, 100)
assert max(annotated(20, 20)[:3]) < 200, annotated(20, 20)
assert annotated(100, 50) == [255, 255, 255, 255], annotated(100, 50)
print("ImageEditor Images: rectangle and brush mask holes, grayscale tint and untouched pixels passed")
