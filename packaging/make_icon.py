#!/usr/bin/env python3
"""Generates the icesweep smiley icon PNGs without external dependencies."""
import math
import struct
import sys
import zlib


def clamp(v, lo=0.0, hi=1.0):
    return lo if v < lo else hi if v > hi else v


def lerp(a, b, t):
    return a + (b - a) * t


def sample_icon(x, y):
    d = math.hypot(x, y)
    if d > 0.95:
        return None

    # Smile arc
    arc = math.hypot(x, y - 0.06)
    if y > 0.20 and abs(arc - 0.42) < 0.075:
        return (0x2B, 0x1C, 0x00)

    # Eyes
    if math.hypot(x + 0.33, y + 0.16) < 0.115 or math.hypot(x - 0.33, y + 0.16) < 0.115:
        return (0x2B, 0x1C, 0x00)

    if d > 0.87:
        # Golden rim
        t = clamp((y + 0.95) / 1.9)
        return (
            lerp(0xFF, 0xC2, t),
            lerp(0xE3, 0x82, t),
            lerp(0x72, 0x00, t),
        )

    # Yellow face
    t = clamp((y + 0.87) / 1.74)
    r = lerp(0xFF, 0xF2, t)
    g = lerp(0xEE, 0xAC, t)
    b = lerp(0x8C, 0x18, t)

    # Soft top-left gloss
    if math.hypot(x + 0.30, y + 0.36) < 0.28:
        r = lerp(r, 0xFF, 0.35)
        g = lerp(g, 0xFF, 0.35)
        b = lerp(b, 0xFF, 0.35)

    return (r, g, b)


def render(size, samples=4):
    pixels = bytearray()
    total = samples * samples
    for py in range(size):
        for px in range(size):
            r = g = b = 0.0
            covered = 0
            for sy in range(samples):
                for sx in range(samples):
                    x = (px + (sx + 0.5) / samples) / size * 2.0 - 1.0
                    y = (py + (sy + 0.5) / samples) / size * 2.0 - 1.0
                    c = sample_icon(x, y)
                    if c is not None:
                        r += c[0]
                        g += c[1]
                        b += c[2]
                        covered += 1
            if covered:
                pixels += bytes(
                    (
                        int(round(r / covered)),
                        int(round(g / covered)),
                        int(round(b / covered)),
                        int(round(covered / total * 255.0)),
                    )
                )
            else:
                pixels += b"\x00\x00\x00\x00"
    return bytes(pixels)


def write_png(path, size, pixels):
    raw = bytearray()
    stride = size * 4
    for y in range(size):
        raw.append(0)
        raw += pixels[y * stride : (y + 1) * stride]

    def chunk(kind, data):
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 9))
    png += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def main():
    out_dir = sys.argv[1] if len(sys.argv) > 1 else "."
    for size in (16, 32, 48, 64, 128, 256):
        write_png(f"{out_dir}/icesweep-{size}.png", size, render(size))
        print(f"wrote {out_dir}/icesweep-{size}.png")


if __name__ == "__main__":
    main()
