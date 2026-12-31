"""Rebuild the four original directional glyphs with FontTools. No fonts are needed at build time."""
from pathlib import Path
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

# One rounded arrow, rotated in quarter turns. Coordinates use 1000 units per em.
OUTLINE = [
    (35, -290), ((35, -325), (0, -325)), ((-35, -325), (-35, -290)),
    (-35, 202), (-133, 104), ((-158, 79), (-183, 104)), ((-208, 129), (-183, 154)),
    (-25, 312), ((0, 337), (25, 312)), (183, 154), ((208, 129), (183, 104)),
    ((158, 79), (133, 104)), (35, 202),
]


def arrow(turns, width):
    def rotate(x, y):
        for _ in range(turns):
            x, y = y, -x
        return (x + width // 2, y + 350)
    pen = TTGlyphPen(None)
    pen.moveTo(rotate(*OUTLINE[0]))
    for point in OUTLINE[1:]:
        if isinstance(point[0], tuple):
            pen.qCurveTo(*(rotate(*p) for p in point))
        else:
            pen.lineTo(rotate(*point))
    pen.closePath()
    return pen.glyph()


def build():
    names = ['up', 'right', 'down', 'left']
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(['.notdef', *names])
    font.setupCharacterMap(dict(zip(map(ord, '↑→↓←'), names)))
    glyphs = {'.notdef': TTGlyphPen(None).glyph()}
    metrics = {'.notdef': (500, 0)}
    for i, name in enumerate(names):
        width = 760 if i % 2 else 490
        glyphs[name] = arrow(i, width)
        glyphs[name].recalcBounds(None)
        metrics[name] = (width, glyphs[name].xMin)
    font.setupGlyf(glyphs)
    font.setupHorizontalMetrics(metrics)
    font.setupHorizontalHeader(ascent=900, descent=-200)
    font.setupNameTable({'familyName': 'Playground Arrows', 'styleName': 'Regular',
                         'psName': 'PlaygroundArrows', 'fullName': 'Playground Arrows'})
    font.setupOS2(sTypoAscender=900, sTypoDescender=-200, usWinAscent=900, usWinDescent=200)
    font.setupPost()
    font.font['head'].created = font.font['head'].modified = 3800000000
    font.font.recalcTimestamp = False
    font.font.flavor = 'woff'
    font.save(Path(__file__).resolve().parents[1] / 'web/arrows.woff')


if __name__ == '__main__':
    build()
