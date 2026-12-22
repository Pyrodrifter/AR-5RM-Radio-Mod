"""Draw the startup pictures in pictures/, for the AR-5RM's 160x128 screen.

Needs Pillow, numpy and the Bahnschrift font that comes with Windows. The pixel art ones are in
pixel_pictures.py. The others are dithered to the 65,536 colors the screen has.
"""
from pixel_pictures import PIXEL_PICTURES
from PIL import Image,ImageDraw,ImageFont,ImageFilter,ImageChops
import math,random
from pathlib import Path
W,H,K=160,128,4
F=lambda n,s:ImageFont.truetype("C:/Windows/Fonts/"+n,s)
AMBER=(255,176,32);INK=(5,8,12)
def canvas(c=INK): return Image.new("RGB",(W*K,H*K),c)
def grad(stops):
    im=Image.new("RGB",(1,H*K)); 
    for y in range(H*K):
        t=y/(H*K-1)
        for (a,ca),(b,cb) in zip(stops,stops[1:]):
            if a<=t<=b: u=(t-a)/(b-a); im.putpixel((0,y),tuple(int(ca[i]+(cb[i]-ca[i])*u) for i in range(3))); break
    return im.resize((W*K,H*K))
def glow(base,layer,r,gain=1.0):
    g=layer.filter(ImageFilter.GaussianBlur(r*K)); 
    if gain!=1: g=g.point(lambda v:min(255,int(v*gain)))
    return ImageChops.screen(ImageChops.screen(base,g),layer)
def text(im,xy,s,font,fill,track=0,anchor="mm"):
    """Final-size text, centred, with letter spacing."""
    d=ImageDraw.Draw(im); w=sum(d.textlength(c,font=font)+track for c in s)-track; x=xy[0]-w/2
    for c in s: d.text((round(x),xy[1]),c,font=font,fill=fill,anchor="lm"); x+=d.textlength(c,font=font)+track
def down(im): return im.resize((W,H),Image.LANCZOS)
def sunset():
    random.seed(4); im=grad([(0,(12,8,40)),(.35,(70,18,92)),(.6,(226,70,98)),(.66,(255,150,80)),(1,(255,150,80))]); d=ImageDraw.Draw(im)
    for _ in range(56):
        x,y=random.randrange(W*K),random.randrange(int(H*K*.4)); r=random.choice([1,1,2])
        if not(5*K<y<40*K and 26*K<x<134*K): d.ellipse((x-r,y-r,x+r,y+r),fill=(235,220,255))
    cx,cy,R=76*K,72*K,30*K; sun=Image.new("RGB",im.size); m=Image.new("L",im.size); ImageDraw.Draw(m).ellipse((cx-R,cy-R,cx+R,cy+R),fill=255)
    for y in range(cy-R,cy+R): t=(y-cy+R)/(2*R); ImageDraw.Draw(sun).line((cx-R,y,cx+R,y),fill=(255,int(226-130*t),int(96+40*t)))
    md=ImageDraw.Draw(m)
    for i,y in enumerate((74,79,84,89)): md.rectangle((0,y*K,W*K,y*K+(1.2+.7*i)*K),fill=0)
    halo=Image.new("RGB",im.size); halo.paste(sun,(0,0),m); im=ImageChops.screen(im,halo.filter(ImageFilter.GaussianBlur(10*K))); im.paste(sun,(0,0),m); d=ImageDraw.Draw(im)
    def ridge(base,amp,col,seed):
        random.seed(seed); pts=[(0,H*K)]; x=0; y=base
        while x<=W+20: pts.append((x*K,(y+random.uniform(-amp,amp))*K)); x+=random.randint(7,13)
        d.polygon(pts+[(W*K,H*K)],fill=col)
    ridge(90,5,(92,28,84),2); ridge(99,5,(44,14,58),7); ridge(111,4,(16,7,30),11)
    tx,by,ty=120,114,58; c=(16,7,30)
    for s in(-1,1): d.line(((tx+s*7)*K,by*K,tx*K,ty*K),fill=c,width=int(1.5*K))
    n=7
    for i in range(n):
        a,b=i/n,(i+1)/n; wa,wb=7*(1-a),7*(1-b); ya,yb=by-(by-ty)*a,by-(by-ty)*b
        d.line(((tx-wa)*K,ya*K,(tx+wb)*K,yb*K),fill=c,width=K); d.line(((tx+wa)*K,ya*K,(tx-wb)*K,yb*K),fill=c,width=K)
    d.line((tx*K,(ty-9)*K,tx*K,ty*K),fill=c,width=int(1.2*K)); d.ellipse(((tx-1.6)*K,(ty-11)*K,(tx+1.6)*K,(ty-8)*K),fill=(255,70,70))
    im=down(im); text(im,(80,15),"AR-5RM",F("bahnschrift.ttf",27),(255,244,230),1); text(im,(80,33),"RADIO MOD",F("bahnschrift.ttf",11),(255,170,150),3); return im
def carrier():
    base=canvas((4,8,14)); d=ImageDraw.Draw(base)
    for x in range(0,W+1,16): d.line((x*K,0,x*K,H*K),fill=(9,22,32),width=2)
    for y in range(0,H+1,16): d.line((0,y*K,W*K,y*K),fill=(9,22,32),width=2)
    for col,am,ph,cyc,w in(((20,70,110),17,.9,2.5,1),((40,200,220),25,0,3.8,1.6)):
        l=Image.new("RGB",base.size); p=[(x,(73+am*math.sin(math.pi*x/(W*K))**1.5*math.sin(2*math.pi*cyc*x/(W*K)+ph+3*math.sin(math.pi*x/(W*K))))*K) for x in range(0,W*K+1,2)]
        ImageDraw.Draw(l).line(p,fill=col,width=int(w*K),joint="curve"); base=glow(base,l,3.2,1.5)
    im=down(base); text(im,(80,19),"AR-5RM",F("bahnschrift.ttf",30),(240,250,252),1); d=ImageDraw.Draw(im); d.rectangle((24,36,135,36),fill=AMBER)
    text(im,(80,118),"VHF  UHF  AIR",F("bahnschrift.ttf",12),(120,205,215),1); d.rectangle((24,107,135,107),fill=(24,60,74)); return im
def radar():
    base=canvas((3,9,7)); cx,cy,R=80,49,44; d=ImageDraw.Draw(base); sweep=Image.new("RGB",base.size); s=ImageDraw.Draw(sweep)
    for i in range(80): a=-52-i; k=(1-i/80)**1.7; s.pieslice(((cx-R)*K,(cy-R)*K,(cx+R)*K,(cy+R)*K),a-1.2,a+.2,fill=(int(12*k),int(150*k),int(74*k)))
    base=ImageChops.screen(base,sweep); d=ImageDraw.Draw(base); g=(26,120,70)
    for r in(15,29,44): d.ellipse(((cx-r)*K,(cy-r)*K,(cx+r)*K,(cy+r)*K),outline=g,width=3)
    d.line(((cx-R)*K,cy*K,(cx+R)*K,cy*K),fill=(18,80,48),width=3); d.line((cx*K,(cy-R)*K,cx*K,(cy+R)*K),fill=(18,80,48),width=3)
    for a in range(0,360,15): q=math.radians(a); r0=R-(5 if a%45==0 else 2.5); d.line(((cx+r0*math.cos(q))*K,(cy+r0*math.sin(q))*K,(cx+R*math.cos(q))*K,(cy+R*math.sin(q))*K),fill=(60,190,110),width=4)
    l=Image.new("RGB",base.size); e=ImageDraw.Draw(l); q=math.radians(-52); e.line((cx*K,cy*K,(cx+R*math.cos(q))*K,(cy+R*math.sin(q))*K),fill=(150,255,180),width=6)
    for x,y,r,c in((97,22,2.6,AMBER),(66,31,2.1,(150,255,170)),(103,63,1.7,(90,200,120)),(60,67,1.7,(70,160,100))): e.ellipse(((x-r)*K,(y-r)*K,(x+r)*K,(y+r)*K),fill=c)
    im=down(glow(base,l,2.4,1.4)); text(im,(80,112),"AR-5RM",F("bahnschrift.ttf",26),(215,255,225),2); return im
def night():
    random.seed(9); im=grad([(0,(2,5,18)),(.55,(10,28,66)),(.8,(28,62,104)),(1,(28,62,104))]); d=ImageDraw.Draw(im)
    for _ in range(85):
        x,y=random.randrange(W*K),random.randrange(int(H*K*.68)); r=random.choice([1,1,2,2,3]); v=random.randint(120,255)
        if not(3*K<y<30*K and 24*K<x<136*K): d.ellipse((x-r,y-r,x+r,y+r),fill=(v,v,min(255,v+20)))
    a=Image.new("RGB",im.size); p=ImageDraw.Draw(a)
    for r in(26,38,50): p.arc(((112-r)*K,(56-r)*K,(112+r)*K,(56+r)*K),105,165,fill=(90,190,235),width=int(1.4*K))
    im=glow(im,a,2,1.2); sat=Image.new("RGBA",(60*K,24*K)); q=ImageDraw.Draw(sat)
    for x0 in(2,40):
        q.rectangle((x0*K,6*K,(x0+18)*K,18*K),fill=(36,84,160,255),outline=(150,190,235,255),width=K//2+1)
        for j in(1,2): q.line(((x0+6*j)*K,6*K,(x0+6*j)*K,18*K),fill=(130,170,220,255),width=2)
        q.line((x0*K,12*K,(x0+18)*K,12*K),fill=(130,170,220,255),width=2)
    q.rectangle((20*K,11*K,40*K,13*K),fill=(170,180,190,255)); q.rounded_rectangle((24*K,5*K,36*K,19*K),K,fill=(222,226,230,255)); q.rectangle((24*K,14*K,36*K,16*K),fill=(255,176,32,255))
    sat=sat.rotate(28,expand=True,resample=Image.BICUBIC); im.paste(sat,(112*K-sat.width//2,50*K-sat.height//2),sat); d=ImageDraw.Draw(im)
    e=Image.new("RGB",im.size); ImageDraw.Draw(e).ellipse((-90*K,96*K,250*K,436*K),fill=(70,170,235)); im=ImageChops.screen(im,e.filter(ImageFilter.GaussianBlur(5*K))); d=ImageDraw.Draw(im); d.ellipse((-90*K,98*K,250*K,438*K),fill=(6,22,44))
    for _ in range(60): x=random.gauss(random.choice([38,80,116]),10); y=random.uniform(105,126); d.ellipse((x*K-2,y*K-2,x*K+3,y*K+3),fill=(255,200,110))
    im=down(im); text(im,(80,17),"AR-5RM",F("bahnschrift.ttf",28),(245,250,255),1); return im
def beacon():
    im=grad([(0,(34,40,48)),(.5,(20,24,30)),(1,(12,15,19))]); d=ImageDraw.Draw(im)
    for y in range(0,H*K,K): d.line((0,y,W*K,y),fill=tuple(max(0,v-3) for v in im.getpixel((5,y)))) if (y//K)%2 else None
    for x,y in((8,8),(151,8),(8,119),(151,119)): d.ellipse(((x-3)*K,(y-3)*K,(x+3)*K,(y+3)*K),fill=(70,78,88),outline=(10,12,15),width=3); d.line(((x-1.8)*K,(y+1.2)*K,(x+1.8)*K,(y-1.2)*K),fill=(16,19,24),width=4)
    l=Image.new("RGB",im.size); p=ImageDraw.Draw(l); cx,cy=80,43
    p.line((cx*K,(cy-2)*K,cx*K,(cy+32)*K),fill=AMBER,width=4*K); p.line((cx*K,(cy+14)*K,(cx-13)*K,(cy+32)*K),fill=AMBER,width=3*K); p.line((cx*K,(cy+14)*K,(cx+13)*K,(cy+32)*K),fill=AMBER,width=3*K); p.ellipse(((cx-5)*K,(cy-7)*K,(cx+5)*K,(cy+3)*K),fill=AMBER)
    for r in(15,25,35):
        for s0 in(-42,138): p.arc(((cx-r)*K,(cy-2-r)*K,(cx+r)*K,(cy-2+r)*K),s0,s0+84,fill=AMBER,width=int(3.2*K))
    im=down(glow(im,l,3,.8)); text(im,(80,93),"AR-5RM",F("bahnschrift.ttf",30),(240,243,246),1); text(im,(80,113),"RADIO MOD",F("bahnschrift.ttf",11),AMBER,3); return im
P={"Sunset tower":sunset,"Carrier":carrier,"Radar":radar,"Night pass":night,"Beacon":beacon}
BAYER=[[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]]
def screen_colors(im):
    """The nearest colors the screen has, dithered so gradients stay smooth."""
    out=Image.new("RGB",im.size); a,b=im.load(),out.load()
    for y in range(H):
        for x in range(W):
            t=(BAYER[y%4][x%4]+.5)/16; r,g,l=a[x,y]
            q=lambda v,n:min(n,int(v*n/255+t)) if v>10 else int(v*n/255+.5)
            r,g,l=q(r,31),q(g,63),q(l,31); b[x,y]=(r<<3|r>>2,g<<2|g>>4,l<<3|l>>2)
    return out
if __name__=="__main__":
    folder=Path(__file__).resolve().parent/"pictures"; folder.mkdir(exist_ok=True)
    for name,draw in P.items(): screen_colors(draw()).save(folder/(name.lower().replace(" ","-")+".png"),optimize=True)
    for name,draw in PIXEL_PICTURES.items(): Image.fromarray(draw().rgb()).save(folder/(name.lower().replace(" ","-")+".png"),optimize=True)
