"""Draws the launcher's own art: its icon (a glowing gem in a silver ring) and the three pad
pictures that Kenney's set, as PistonPort uses it, lacks. Needs Pillow."""
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ASSETS = Path(__file__).resolve().parent.parent / "launcher" / "assets"
SIZES = [(size, size) for size in (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)]


def ramp(size, top, bottom):
    line = Image.new("RGBA", (1, size))
    for y in range(size):
        t = y / (size - 1)
        line.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)) + (255,))
    return line.resize((size, size))


def disc(size, box):
    mask = Image.new("L", (size, size))
    ImageDraw.Draw(mask).ellipse(box, fill=255)
    return mask


def icon():
    n = 1024
    out = Image.new("RGBA", (n, n))
    out.paste(ramp(n, (246, 249, 252), (120, 130, 146)), mask=disc(n, (24, 24, n - 24, n - 24)))
    out.paste(ramp(n, (196, 32, 40), (110, 12, 24)), mask=disc(n, (92, 92, n - 92, n - 92)))
    out.paste(ramp(n, (92, 102, 118), (226, 232, 240)), mask=disc(n, (172, 172, n - 172, n - 172)))
    gem = disc(n, (210, 210, n - 210, n - 210))
    out.paste(ramp(n, (10, 60, 190), (40, 190, 255)), mask=gem)
    glow = Image.new("L", (n, n))
    ImageDraw.Draw(glow).ellipse((300, 420, n - 300, n - 180), fill=235)
    glow = ImageChops.multiply(glow.filter(ImageFilter.GaussianBlur(70)), gem)
    out.paste(Image.new("RGBA", (n, n), (190, 245, 255, 255)), mask=glow)
    shine = Image.new("L", (n, n))
    ImageDraw.Draw(shine).ellipse((330, 250, n - 330, 470), fill=210)
    shine = ImageChops.multiply(shine.filter(ImageFilter.GaussianBlur(16)), gem)
    out.paste(Image.new("RGBA", (n, n), (255, 255, 255, 255)), mask=shine)
    return out.resize((256, 256), Image.Resampling.LANCZOS)


def pad(draw_on):
    n = 512
    image = Image.new("RGBA", (n, n))
    draw_on(ImageDraw.Draw(image))
    return image.resize((64, 64), Image.Resampling.LANCZOS)


WHITE, DARK = (255, 255, 255, 255), (40, 40, 40, 255)


def start(d):
    d.polygon([(128, 96), (416, 256), (128, 416)], fill=WHITE)


def select(d):
    d.rounded_rectangle((72, 168, 440, 344), 24, fill=WHITE)


def view(d):
    d.ellipse((64, 64, 448, 448), fill=WHITE)
    d.rectangle((160, 176, 288, 280), outline=DARK, width=28)
    d.rectangle((224, 232, 352, 336), fill=WHITE, outline=DARK, width=28)


if __name__ == "__main__":
    image = icon()
    image.resize((128, 128), Image.Resampling.LANCZOS).save(ASSETS / "ultraport.png")
    image.save(ASSETS / "ultraport.ico", sizes=SIZES)
    icons = ASSETS / "pads" / "icons"
    pad(start).save(icons / "playstation" / "playstation_button_start.png")
    pad(select).save(icons / "playstation" / "playstation_button_select.png")
    pad(view).save(icons / "xbox" / "xbox_button_view.png")
