#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f472b6"; TITLE = "Training Load Planner"; SUB = "Balance hard weeks and recovery, one step at a time."; HERO = "staircase"; N = "1703"
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
A = rgb(ACCENT); BG=(9,12,20); CARD=(20,26,40); TXT=(235,240,248); MUT=(148,163,184)
def font(s,bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def frame(t=1.0):
    W,H=1200,750; im=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(im,"RGBA")
    for i in range(28):
        d.ellipse([W-420+i*6,-260+i*4,W+80-i*2,240-i*2],fill=A+(7,))
    d.rounded_rectangle([48,44,W-48,H-44],32,fill=CARD+(235,),outline=A+(120,),width=2)
    d.text((88,80),f"ARA {N}",font=font(26,True),fill=A)
    d.text((88,118),TITLE,font=font(52,True),fill=TXT)
    d.text((88,186),SUB,font=font(25),fill=MUT)
    for i,lab in enumerate(["EN","PT","ES"]):
        x=W-330+i*78; d.rounded_rectangle([x,78,x+62,118],20,fill=A+(255,) if i==0 else (30,38,56,255))
        d.text((x+16,87),lab,font=font(20,True),fill=(10,12,18) if i==0 else TXT)
    x0,y0,x1,y1=88,258,W-88,540
    if HERO=="staircase":
        vals=[420,0,560,380,0,900,300]
        for i,v in enumerate(vals):
            h=(40+v/900*220)*t; x=x0+i*138
            d.rounded_rectangle([x,y1-h,x+104,y1],14,fill=A+(120+int(i*16),))
            d.text((x+8,y1+14),str(v),font=font(22,True),fill=TXT)
    elif HERO=="ribbon":
        pts=[(x0+i*102, y0+150-70*math.sin(i/1.7)*t) for i in range(11)]
        d.line(pts,fill=A,width=26,joint="curve")
        for i,(x,y) in enumerate(pts):
            d.ellipse([x-13,y-13,x+13,y+13],fill=(255,255,255))
            d.text((x-14,y+24),f"{i+1}k",font=font(19,True),fill=MUT)
    elif HERO=="road":
        d.polygon([(x0,y1),(x1,y1),(x1-140,y0+30),(x0+140,y0+30)],fill=(24,34,52))
        for i in range(9):
            y=y1-i*30*t; wdt=8+i*2
            d.rounded_rectangle([W//2-wdt,y-16,W//2+wdt,y],6,fill=A)
        for i in range(7):
            x=x0+i*160; d.rounded_rectangle([x,y1+18,x+120,y1+58],18,fill=(30,38,56))
            d.text((x+16,y1+27),f"mi {i*4}",font=font(20,True),fill=TXT)
    else:
        prof=[900,1050,980,1300,1450,1200,1600,1500,1750,1400,1100]
        pts=[(x0+i*102, y1-(v-800)/1000*250*t) for i,v in enumerate(prof)]
        d.polygon(pts+[(x1,y1),(x0,y1)],fill=A+(150,))
        d.line(pts,fill=(255,255,255),width=5,joint="curve")
        for x,y in pts[::2]: d.ellipse([x-8,y-8,x+8,y+8],fill=A)
    for i,(lab,val) in enumerate([('Weekly load', '2,440 AU'), ('ACWR', '1.16'), ('Balance', 'sweet spot')]):
        x=88+i*348; d.rounded_rectangle([x,612,x+316,690],20,fill=(15,20,32),outline=(51,65,85))
        d.text((x+22,626),lab,font=font(19),fill=MUT); d.text((x+22,650),val,font=font(32,True),fill=TXT)
    return im
if __name__=="__main__":
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(0.15+0.85*i/11) for i in range(12)]+[frame(1.0)]*4
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
