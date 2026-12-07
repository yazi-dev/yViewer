from pathlib import Path
from PIL import Image, ImageDraw

root = Path(__file__).resolve().parents[1]
scale = 8
image = Image.new("RGBA", (64 * scale, 64 * scale), (0, 0, 0, 0))
draw = ImageDraw.Draw(image)

def box(coords, radius, fill, outline=None, width=1):
    draw.rounded_rectangle(tuple(v * scale for v in coords), radius * scale, fill=fill,
                           outline=outline, width=width * scale)

def line(points, fill, width, joint="curve"):
    draw.line([(x * scale, y * scale) for x, y in points], fill=fill,
              width=width * scale, joint=joint)
    r = width * scale / 2
    for x, y in (points[0], points[-1]):
        draw.ellipse((x * scale - r, y * scale - r, x * scale + r, y * scale + r), fill=fill)

box((2, 2, 62, 62), 17, "#122536")
box((10, 14, 54, 46), 6, "#1c4053", "#74d7e9", 3)
line([(22, 30), (41, 30), (34, 23)], "#eefbff", 3)
line([(41, 30), (34, 37)], "#eefbff", 3)
line([(32, 46), (32, 52)], "#74d7e9", 3)
line([(23, 52), (41, 52)], "#74d7e9", 3)

image = image.resize((256, 256), Image.Resampling.LANCZOS)
image.save(root / "assets" / "logo.png")
image.save(root / "assets" / "yviewer.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
