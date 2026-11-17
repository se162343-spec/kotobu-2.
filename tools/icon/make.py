import os
from PIL import Image, ImageDraw
here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, '..', '..', 'shell', 'icons')
INK = (0x17, 0x17, 0x1A, 255)
full = Image.open(os.path.join(here, 'full.png')).convert('RGBA')
fg = Image.open(os.path.join(here, 'foreground.png')).convert('RGBA')
def sz(im, n): return im.resize((n, n), Image.LANCZOS)
full.convert('RGB').save(os.path.join(out, 'source.png'))
sz(full, 512).save(os.path.join(out, 'icon.png'))
for n, name in [(32, '32x32'), (64, '64x64'), (128, '128x128'), (256, '128x128@2x'), (30, 'Square30x30Logo'), (44, 'Square44x44Logo'),
                (71, 'Square71x71Logo'), (89, 'Square89x89Logo'), (107, 'Square107x107Logo'), (142, 'Square142x142Logo'),
                (150, 'Square150x150Logo'), (284, 'Square284x284Logo'), (310, 'Square310x310Logo'), (50, 'StoreLogo')]:
    sz(full, n).save(os.path.join(out, name + '.png'))
full.save(os.path.join(out, 'icon.ico'), sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
full.save(os.path.join(out, 'icon.icns'))
def mask(n, round_):
    m = Image.new('L', (n * 4, n * 4), 0); d = ImageDraw.Draw(m)
    if round_: d.ellipse((0, 0, n * 4 - 1, n * 4 - 1), fill=255)
    else: d.rounded_rectangle((0, 0, n * 4 - 1, n * 4 - 1), radius=n * 4 * 0.16, fill=255)
    return m.resize((n, n), Image.LANCZOS)
for d, n, a in [('mdpi', 48, 108), ('hdpi', 72, 162), ('xhdpi', 96, 216), ('xxhdpi', 144, 324), ('xxxhdpi', 192, 432)]:
    dd = os.path.join(out, 'android-res', 'mipmap-' + d)
    for name, r in [('ic_launcher', False), ('ic_launcher_round', True)]:
        im = sz(full, n); im.putalpha(mask(n, r)); im.save(os.path.join(dd, name + '.png'))
    f = sz(fg, a); f.save(os.path.join(dd, 'ic_launcher_foreground.png'))
    Image.new('RGBA', (a, a), INK).save(os.path.join(dd, 'ic_launcher_background.png'))
    mono = Image.new('RGBA', (a, a), (255, 255, 255, 0)); mono.putalpha(f.getchannel('A')); mono.save(os.path.join(dd, 'ic_launcher_monochrome.png'))
print('icons written to', os.path.normpath(out))
