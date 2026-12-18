"""Draws opendive's icons from the one drawing in opendive.svg: a white pointer on a blue square.

Run it from this folder after the drawing changes: python make.py. It needs Pillow, and writes
opendive.ico, opendive.icns and the tray's pictures beside itself, and the Store's in store/. The
numbers here are the ones in opendive.svg, with its turn worked out; keep the two the same.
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
    (19.71, 7.20),
    ((21.45, 21.04), (20.25, 21.83)),
    ((8.21, 15.36), (8.22, 13.93)),
    (12.75, 11.74),
    ((13.50, 6.78), (14.95, 6.47)),
]
ROUND = 0.8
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


def draw(size, plate=True, ink=WHITE, grow=1.0):
    """One picture, `size` across. Without its plate the pointer is drawn larger, about the middle."""
    fine = size * FINE
    unit = fine / 32
    picture = Image.new("RGBA", (fine, fine), (0, 0, 0, 0))
    pen = ImageDraw.Draw(picture)
    if plate:
        pen.rounded_rectangle((0, 0, fine - 1, fine - 1), radius=CORNER * unit, fill=BLUE)
    pen.polygon([((16 + (x - 16) * grow) * unit, (16 + (y - 16) * grow) * unit) for x, y in outline()], fill=ink)
    return picture.resize((size, size), Image.LANCZOS)


def tile(width, height):
    """A Store tile: blue to its edges, with the icon's pointer in its middle, a third of its height."""
    tile = Image.new("RGBA", (width, height), BLUE)
    pointer = draw(height // 2, plate=False, grow=1.6)
    tile.alpha_composite(pointer, ((width - pointer.width) // 2, (height - pointer.height) // 2))
    return tile


def main():
    sizes = [16, 20, 24, 32, 40, 48, 64, 256]
    draw(256).save(HERE / "opendive.ico", sizes=[(s, s) for s in sizes], append_images=[draw(s) for s in sizes[:-1]])
    draw(1024).save(HERE / "opendive.icns", append_images=[draw(s) for s in (16, 32, 64, 128, 256, 512)])
    # Windows shows the tray's icon in colour. macOS fills a one-colour drawing in itself.
    draw(16).save(HERE / "tray.png")
    draw(32).save(HERE / "tray@2x.png")
    draw(18, plate=False, ink=BLACK, grow=1.6).save(HERE / "tray-template.png")
    draw(36, plate=False, ink=BLACK, grow=1.6).save(HERE / "tray-template@2x.png")
    # The Microsoft Store package's pictures, under the names its manifest gives them.
    store = HERE / "store"
    store.mkdir(exist_ok=True)
    draw(44).save(store / "Square44x44Logo.png")
    draw(50).save(store / "StoreLogo.png")
    tile(150, 150).save(store / "Square150x150Logo.png")
    tile(310, 150).save(store / "Wide310x150Logo.png")


if __name__ == "__main__":
    main()
