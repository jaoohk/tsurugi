"""Render a dumped ratatui TestBackend buffer (cells.json) to a terminal-window PNG."""
import json, os, unicodedata
from PIL import Image, ImageDraw, ImageFont

ROOT = r"C:\dev\tsurugi"
rows = json.load(open(os.path.join(ROOT, "cells.json"), encoding="utf-8"))
HROWS, COLS = len(rows), len(rows[0])

DEF_FG = (243, 246, 248)   # tsurugi text    #f3f6f8
DEF_BG = (11, 18, 32)      # tsurugi bg      #0b1220
NAMED = {"Black": (0,0,0), "Red": (205,0,0), "Green": (0,205,0), "Yellow": (205,205,0),
         "Blue": (0,0,238), "Magenta": (205,0,205), "Cyan": (0,205,205), "Gray": (229,229,229),
         "DarkGray": (127,127,127), "LightRed": (255,127,127), "LightGreen": (127,255,127),
         "LightYellow": (255,255,127), "LightBlue": (127,127,255), "LightMagenta": (255,127,255),
         "LightCyan": (127,255,255), "White": (255,255,255)}

def conv(c, default):
    if c == "reset" or c is None:
        return default
    if isinstance(c, str):
        return NAMED.get(c, default)
    if c[0] == -1:  # indexed 256
        n = c[1]
        if n < 16:
            return NAMED.get(["Black","Red","Green","Yellow","Blue","Magenta","Cyan","Gray",
                              "DarkGray","LightRed","LightGreen","LightYellow","LightBlue",
                              "LightMagenta","LightCyan","White"][n], default)
        if n >= 232:
            v = 8 + (n - 232) * 10
            return (v, v, v)
        n -= 16
        steps = [0, 95, 135, 175, 215, 255]
        return (steps[n // 36], steps[(n // 6) % 6], steps[n % 6])
    return tuple(c)

def F(bold=False, size=19):
    p = r"C:\Windows\Fonts\consolab.ttf" if bold else r"C:\Windows\Fonts\consola.ttf"
    return ImageFont.truetype(p, size)

PAD, HEADER = 26, 48
fr, fb = F(False), F(True)
CW = fr.getlength("M")
CH = 25
W = PAD*2 + int(COLS * CW) + 2
H = PAD*2 + HEADER + HROWS * CH
img = Image.new("RGB", (W, H), (9, 8, 13))
d = ImageDraw.Draw(img)

# window chrome
d.rounded_rectangle([2, 2, W-3, H-3], radius=16, fill=DEF_BG, outline=(38, 52, 77), width=2)
d.rounded_rectangle([2, 2, W-3, HEADER+PAD-6], radius=16, fill=DEF_BG)
d.rectangle([2, HEADER+PAD-22, W-3, HEADER+PAD-6], fill=DEF_BG)
for i, c in enumerate([(255,111,159), (255,184,107), (90,215,160)]):
    x = PAD + i*26
    d.ellipse([x, 17, x+15, 32], fill=c)
d.text((PAD+96, 14), "tsurugi", font=F(True, 20), fill=DEF_FG)
tw = d.textlength("tsurugi", font=F(True, 20))
d.text((PAD+100+tw, 14), "— C:\\dev\\tsurugi", font=F(False, 20), fill=(111,129,155))

ox, oy = PAD, PAD + HEADER
for y, row in enumerate(rows):
    for x, (sym, fg_c, bg_c, attrs, u_c) in enumerate(row):
        if sym == "":
            continue
        bg = conv(bg_c, DEF_BG)
        fg = conv(fg_c, DEF_FG)
        if attrs & 2:  # DIM
            fg = tuple(int(f*0.55 + b*0.45) for f, b in zip(fg, bg))
        cx0, cy0 = ox + int(x*CW), oy + y*CH
        if bg != DEF_BG:
            d.rectangle([cx0, cy0, cx0+CW+1, cy0+CH], fill=bg)
        if sym == " ":
            if attrs & 8:
                uc = conv(u_c, fg)
                d.line([cx0, cy0+CH-4, cx0+CW, cy0+CH-4], fill=uc, width=2)
            continue
        if sym in ("┏", "┛", "❯"):
            # Consolas lacks these glyphs; draw them as vectors in the cell.
            if sym == "┏":
                d.line([cx0+2, cy0+3, cx0+CW-3, cy0+3], fill=fg, width=3)
                d.line([cx0+2, cy0+3, cx0+2, cy0+CH-3], fill=fg, width=3)
            elif sym == "┛":
                d.line([cx0+3, cy0+CH-4, cx0+CW-3, cy0+CH-4], fill=fg, width=3)
                d.line([cx0+CW-3, cy0+3, cx0+CW-3, cy0+CH-4], fill=fg, width=3)
            else:
                d.line([cx0+3, cy0+4, cx0+CW-4, cy0+CH//2, cx0+3, cy0+CH-4], fill=fg, width=3, joint="curve")
            continue
        wide = unicodedata.east_asian_width(sym[0]) in ("W", "F") if sym else False
        fnt = fb if attrs & 1 else fr
        twd = d.textlength(sym, font=fnt)
        span = CW*2 if wide else CW
        tx = cx0 + max(0, (span - twd) / 2)
        d.text((tx, cy0+2), sym, font=fnt, fill=fg)
        if attrs & 8:
            uc = conv(u_c, fg)
            d.line([cx0, cy0+CH-4, cx0+cw_span(span), cy0+CH-4], fill=uc, width=2) if False else d.line([cx0, cy0+CH-4, cx0+span, cy0+CH-4], fill=uc, width=2)

def cw_span(s):
    return s

out = os.path.join(ROOT, "assets", "readme", "tsurugi-tui.png")
img.save(out)
img.save(r"C:\dev\tsurugi-tui-print.png")
print(out, img.size, "cell", round(CW, 2), CH)
print("\n".join("".join(c[0] for c in r).rstrip() for r in rows if "".join(c[0] for c in r).strip()).encode("ascii", "replace").decode())
