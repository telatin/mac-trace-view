"""Validate PNG size and sampled pixel variety without third-party packages."""
from pathlib import Path
import math
import struct
import sys
import zlib

path = Path(sys.argv[1] if len(sys.argv) > 1 else "shots/now.png")
data = path.read_bytes()
assert data[:8] == b"\x89PNG\r\n\x1a\n", "Not a PNG"
assert data[12:16] == b"IHDR", "Missing PNG header"
width, height, depth, color_type, _, _, interlace = struct.unpack(">IIBBBBB", data[16:29])
assert depth == 8 and interlace == 0, "Only non-interlaced 8-bit PNG is supported by this check"
channels = {0: 1, 2: 3, 4: 2, 6: 4}[color_type]
offset = 8
compressed = bytearray()
while offset + 12 <= len(data):
    length = struct.unpack(">I", data[offset:offset + 4])[0]
    kind = data[offset + 4:offset + 8]
    payload = data[offset + 8:offset + 8 + length]
    if kind == b"IDAT":
        compressed.extend(payload)
    offset += length + 12
raw = zlib.decompress(compressed)
stride = width * channels
previous = bytearray(stride)
position = 0
values = []
colors = set()

def paeth(a, b, c):
    estimate = a + b - c
    da, db, dc = abs(estimate - a), abs(estimate - b), abs(estimate - c)
    return a if da <= db and da <= dc else b if db <= dc else c

for y in range(height):
    filter_type = raw[position]
    position += 1
    row = bytearray(raw[position:position + stride])
    position += stride
    for index in range(stride):
        left = row[index - channels] if index >= channels else 0
        above = previous[index]
        diagonal = previous[index - channels] if index >= channels else 0
        if filter_type == 1:
            row[index] = (row[index] + left) & 255
        elif filter_type == 2:
            row[index] = (row[index] + above) & 255
        elif filter_type == 3:
            row[index] = (row[index] + ((left + above) // 2)) & 255
        elif filter_type == 4:
            row[index] = (row[index] + paeth(left, above, diagonal)) & 255
        elif filter_type != 0:
            raise ValueError(f"Unsupported PNG filter {filter_type}")
    if y % 8 == 0:
        for x in range(0, width, 8):
            pixel = tuple(row[x * channels:x * channels + channels])
            if channels in (3, 4):
                values.append(pixel[0] * 0.2126 + pixel[1] * 0.7152 + pixel[2] * 0.0722)
            else:
                values.append(pixel[0])
            colors.add(pixel)
    previous = row
mean = sum(values) / len(values)
deviation = math.sqrt(sum((value - mean) ** 2 for value in values) / len(values))
print(f"PNG {width}x{height}, {len(data)} bytes, {len(colors)} sampled colors, luminance stddev {deviation:.2f}")
assert width >= 1000 and height >= 700, "Window image is too small"
assert len(data) > 10000, "PNG is unexpectedly small"
assert len(colors) > 100 and deviation > 10, "Image appears blank or nearly blank"
print("Nonblank capture verified")
