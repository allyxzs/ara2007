#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL, deterministic). Reflects the dark UI."""
from PIL import Image, ImageDraw, ImageFont
import os
PAL = "#38bdf8"; NAME = "Autopilot Decision Notebook"; N = 2007; HERO = "fork"
ROWS = [('Stopping distance', '33.56 m'), ('Safety margin', '11.44 m'), ('Time to collision', '2.70 s'), ('Sensor horizon', '7.20 s'), ('Decision score', '60.0 /100')]
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
def font(sz):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p, sz)
    return ImageFont.load_default()
def hexrgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def hero(d, t):
    c = hexrgb(PAL)
    d.rounded_rectangle([48,150,760,520], 24, fill=(13,18,32), outline=(255,255,255), width=1)
    if HERO=="fork":
        d.line([90,340,400,340], fill=c, width=34); d.line([400,340,700,220], fill=c, width=34)
        d.line([400,340,700,460], fill=(248,113,113), width=34); d.ellipse([190,308,254,372], outline=c, width=6)
    elif HERO=="bubble":
        d.ellipse([240,190,560,510], outline=c, width=5); d.ellipse([310,260,490,440], outline=c, width=3)
        d.line([400,430,470,300,580,340], fill=c, width=20, joint="curve"); d.ellipse([640,250,690,300], fill=(253,230,138))
        d.line([665,300,665,420], fill=(253,230,138), width=10)
    elif HERO=="beam":
        d.rounded_rectangle([90,470,720,484], 7, fill=c); d.ellipse([368,190,432,254], outline=c, width=6)
        d.line([400,254,392,380], fill=c, width=18); d.line([394,300,300,350], fill=c, width=12); d.line([394,300,500,260], fill=c, width=12)
        d.line([392,380,340,470], fill=c, width=14); d.line([392,380,470,440], fill=c, width=14); d.ellipse([386,322,410,346], fill=(248,113,113))
    elif HERO=="flock":
        for i in range(34):
            x=100+(i*83+t*7)%600; y=200+(i*47)%280; r=6+(i%3)*3
            d.ellipse([x-r,y-r,x+r,y+r], fill=c)
        d.ellipse([250,220,560,470], outline=c, width=3)
    elif HERO=="grid":
        for i in range(9): d.line([100+i*72,190,100+i*72,490], fill=c, width=2)
        for i in range(5): d.line([90,210+i*70,710,210+i*70], fill=c, width=2)
        x=110+(t*52)%580; d.ellipse([x-18,196,x+18,232], outline=(255,255,255), width=4)
    elif HERO=="transect":
        d.polygon([(48,250),(760,235),(760,520),(48,520)], fill=(8,47,46))
        d.line([80,300,320,300,400,400,620,400,710,470], fill=c, width=5)
        x=150+(t*44)%480; d.ellipse([x-46,382,x+46,418], fill=c)
    else:
        d.ellipse([90,200,170,280], fill=(56,189,248)); d.ellipse([640,205,712,277], fill=(251,146,60))
        d.arc([130,150,680,420], 180, 360, fill=c, width=4)
        d.line([80,470,730,470], fill=c, width=6)
        x=140+(t*46)%520; d.rounded_rectangle([x-36,420,x+36,458], 10, fill=c)
        d.ellipse([x-30,452,x-2,480], outline=c, width=5); d.ellipse([x+8,452,x+36,480], outline=c, width=5)
def frame(t):
    img = Image.new("RGB",(1200,675),(7,9,15)); d = ImageDraw.Draw(img); c=hexrgb(PAL)
    d.ellipse([900,-260,1400,240], fill=(20,24,40))
    d.text((48,38), f"ARA {N}", font=font(26), fill=c)
    d.text((48,72), NAME, font=font(40), fill=(248,250,252))
    hero(d,t)
    mx=90+(t*54)%620; d.ellipse([mx-10,528,mx+10,548], fill=c); d.line([90,538,710,538], fill=(60,70,90), width=3)
    y=170
    for k,v in ROWS:
        d.rounded_rectangle([800,y,1152,y+64], 16, fill=(255,255,255))
        d.rounded_rectangle([800,y,1152,y+64], 16, fill=(17,22,36), outline=(60,70,90))
        d.text((824,y+8), v, font=font(28), fill=c); d.text((824,y+40), k[:34], font=font(16), fill=(148,163,184)); y+=78
    d.text((48,610), "127.0.0.1 · EN / PT / ES · local-first", font=font(20), fill=(100,116,139))
    return img
os.makedirs(OUT, exist_ok=True)
frame(3).save(os.path.join(OUT,"print.png"))
frames=[frame(t) for t in range(12)]
frames[0].save(os.path.join(OUT,"demo.gif"), save_all=True, append_images=frames[1:], duration=180, loop=0)
print("assets ok")
