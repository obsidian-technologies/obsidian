"""Convert a QEMU `screendump` PPM (P6) into a PNG for visual inspection.

Usage: python tools/ppm-to-png.py input.ppm output.png
"""

import sys
from PIL import Image


def read_ppm(path):
    with open(path, "rb") as f:
        data = f.read()

    # PPM: magic, width, height, maxval, then raw RGB. Tokens are whitespace
    # separated; comments starting with '#' are allowed.
    tokens = []
    i = 0
    while len(tokens) < 4:
        while i < len(data) and data[i] in b" \t\r\n":
            i += 1
        if i < len(data) and data[i:i + 1] == b"#":
            while i < len(data) and data[i] not in b"\r\n":
                i += 1
            continue
        start = i
        while i < len(data) and data[i] not in b" \t\r\n":
            i += 1
        tokens.append(data[start:i])

    if tokens[0] != b"P6":
        raise ValueError(f"expected P6 PPM, got {tokens[0]!r}")
    width, height, maxval = (int(t) for t in tokens[1:4])
    i += 1  # single whitespace byte after maxval
    pixels = data[i:i + width * height * 3]
    if len(pixels) != width * height * 3:
        raise ValueError(f"truncated PPM: {len(pixels)} bytes, expected {width * height * 3}")
    return Image.frombytes("RGB", (width, height), pixels)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("usage: python tools/ppm-to-png.py input.ppm output.png")
    read_ppm(sys.argv[1]).save(sys.argv[2])
    print(f"wrote {sys.argv[2]}")
