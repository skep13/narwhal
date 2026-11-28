#!/usr/bin/env python3
"""Narwhal's macOS iconset: the owner's narwhal logo (ui/logo-source.png,
white on black) in the accent teal on a deep-sea tile with a soft glow.
Writes the iconset PNGs into argv[1]; install.sh compiles them with iconutil.
Requires Pillow."""
import os
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

SRC = Path(__file__).resolve().parents[1] / "ui" / "logo-source.png"
ACCENT = (62, 210, 211)
TOP, BOTTOM = (28, 34, 44), (11, 13, 17)


def master(size=1024):
    logo = Image.open(SRC).convert("L")
    logo = logo.crop(logo.point(lambda v: 255 if v > 128 else 0).getbbox())
    # Squircle-ish tile like macOS icons, with the usual ~10% margin.
    tile = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    inset = int(size * 0.1)
    grad = Image.new("RGBA", (size, size))
    d = ImageDraw.Draw(grad)
    for y in range(size):
        t = y / (size - 1)
        d.line([(0, y), (size, y)], fill=tuple(int(a + (b - a) * t) for a, b in zip(TOP, BOTTOM)) + (255,))
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle([inset, inset, size - inset, size - inset],
                                           radius=int(size * 0.18), fill=255)
    tile.paste(grad, (0, 0), mask)
    # The logo, ~62% of the tile wide, centred a touch high.
    inner = size - 2 * inset
    w = int(inner * 0.78)
    h = int(logo.height * w / logo.width)
    alpha = logo.resize((w, h), Image.LANCZOS)
    x, y = (size - w) // 2, (size - h) // 2 - int(size * 0.01)
    glow = Image.new("L", (size, size), 0)
    glow.paste(alpha, (x, y))
    glow = glow.filter(ImageFilter.GaussianBlur(size * 0.03)).point(lambda v: int(v * 0.45))
    colour = Image.new("RGBA", (size, size), ACCENT + (255,))
    tile.paste(colour, (0, 0), ImageChops.multiply(glow, mask))
    shape = Image.new("L", (size, size), 0)
    shape.paste(alpha, (x, y))
    tile.paste(colour, (0, 0), shape)
    return tile


def main(out):
    os.makedirs(out, exist_ok=True)
    big = master()
    for s in (16, 32, 128, 256, 512):
        big.resize((s, s), Image.LANCZOS).save(f"{out}/icon_{s}x{s}.png")
        big.resize((s * 2, s * 2), Image.LANCZOS).save(f"{out}/icon_{s}x{s}@2x.png")


if __name__ == "__main__":
    main(sys.argv[1])
