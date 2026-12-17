"""Draws opendive's icons from the one drawing in opendive.svg: a pointer that lifts off, up and to
the left, on a blue square.

Run it from this folder after the drawing changes: python make.py. It needs Pillow, and writes
opendive.ico, opendive.icns and the tray's pictures beside itself. The numbers here are the ones
in opendive.svg; keep the two the same.
"""

import math
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).parent
BLUE = (47, 91, 230, 255)
WHITE = (255, 255, 255, 255)
BLACK = (0, 0, 0, 255)

# The drawing is 32 units across. The pointer's corners in order; a pair is the two ends of a
# rounded corner.
POINTER = [
    (21.82, 13.90),
    ((11.90, 7.66), (10.87, 8.30)),
    ((11.53, 19.76), (12.61, 20.25)),
    (15.89, 17.59),
    ((19.93, 18.78), (20.68, 17.79)),
]
ROUND = 0.67
# What it leaves behind: three lines, the middle one longest.
TRAIL = [((17.1, 19.9), (17.7, 22.4)), ((15.7, 20.1), (15.7, 24.2)), ((14.3, 19.7), (13.7, 22.2))]
TRAIL_WIDTH = 1.25
CORNER = 7.5
# How many times finer than asked a picture is drawn before it is made smaller, for smooth edges.
FINE = 8


def outline():
    """The pointer as points, its rounded corners walked in small steps."""
    plain = [p for corner in POINTER for p in (corner if isinstance(corner[0], tuple) else (corner,))]
    middle = (sum(x for x, _ in plain) / len(plain), sum(y for _, y in plain) / len(plain))
    points = []
    for corner in POINTER:
        if not isinstance(corner[0], tuple):
            points.append(corner)
            continue
        (ax, ay), (bx, by) = corner
        half = math.hypot(bx - ax, by - ay) / 2
        back = math.sqrt(max(ROUND**2 - half**2, 0))
        mx, my = (ax + bx) / 2, (ay + by) / 2
        nx, ny = (by - ay) / (2 * half), -(bx - ax) / (2 * half)
        # The corner bulges away from the middle, so its circle's centre is on the middle's side.
        if (middle[0] - mx) * nx + (middle[1] - my) * ny < 0:
            nx, ny = -nx, -ny
        cx, cy = mx + nx * back, my + ny * back
        start = math.atan2(ay - cy, ax - cx)
        turn = (math.atan2(by - cy, bx - cx) - start + math.pi) % (2 * math.pi) - math.pi
        points += [(cx + ROUND * math.cos(start + turn * i / 12), cy + ROUND * math.sin(start + turn * i / 12)) for i in range(13)]
    return points


def draw(size, plate=True, trail=True, ink=WHITE, grow=1.0):
    """One picture, `size` across. Small ones leave the trail out and draw the pointer larger."""
    fine = size * FINE
    unit = fine / 32
    picture = Image.new("RGBA", (fine, fine), (0, 0, 0, 0))
    pen = ImageDraw.Draw(picture)
    if plate:
        pen.rounded_rectangle((0, 0, fine - 1, fine - 1), radius=CORNER * unit, fill=BLUE)
    shape = outline()
    # The pointer alone is put in the middle before it is made larger.
    centre = (16.35, 13.95) if not trail else (16, 16)

    def place(point):
        return ((16 + (point[0] - centre[0]) * grow) * unit, (16 + (point[1] - centre[1]) * grow) * unit)

    pen.polygon([place(p) for p in shape], fill=ink)
    if trail:
        width = TRAIL_WIDTH * grow * unit
        for start, end in TRAIL:
            a, b = place(start), place(end)
            pen.line((a, b), fill=ink, width=round(width))
            for x, y in (a, b):
                pen.ellipse((x - width / 2, y - width / 2, x + width / 2, y + width / 2), fill=ink)
    return picture.resize((size, size), Image.LANCZOS)


def app(size):
    """The app's icon at one size: below 32 the trail would be a smudge."""
    return draw(size) if size >= 32 else draw(size, trail=False, grow=1.3)


def main():
    sizes = [16, 20, 24, 32, 40, 48, 64, 256]
    app(256).save(HERE / "opendive.ico", sizes=[(s, s) for s in sizes], append_images=[app(s) for s in sizes[:-1]])
    app(1024).save(HERE / "opendive.icns", append_images=[app(s) for s in (16, 32, 64, 128, 256, 512)])
    # Windows shows the tray's icon in colour. macOS fills a one-colour drawing in itself.
    app(16).save(HERE / "tray.png")
    app(32).save(HERE / "tray@2x.png")
    draw(18, plate=False, trail=False, ink=BLACK, grow=1.6).save(HERE / "tray-template.png")
    draw(36, plate=False, trail=False, ink=BLACK, grow=1.6).save(HERE / "tray-template@2x.png")


if __name__ == "__main__":
    main()
