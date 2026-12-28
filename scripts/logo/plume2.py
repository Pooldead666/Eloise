# Logo Eloise : lettres gothiques (Old English) tracees a la plume large, puis habillees rose / noir / bleu.
# Dessin original du projet : aucun caractere d'une police existante.
import math, sys
from PIL import Image, ImageDraw, ImageFilter, ImageChops
import numpy as np
ANG=math.radians(41); N=104; F=2
def plume(w,t):
    c,s=math.cos(ANG),math.sin(ANG); u=(c*w/2,s*w/2); v=(-s*t/2,c*t/2)
    return [(u[0]+v[0],u[1]+v[1]),(u[0]-v[0],u[1]-v[1]),(-u[0]-v[0],-u[1]-v[1]),(-u[0]+v[0],-u[1]+v[1])]
def enveloppe(p):
    p=sorted(set(p))
    if len(p)<3: return p
    def moitie(q):
        h=[]
        for c in q:
            while len(h)>1 and (h[-1][0]-h[-2][0])*(c[1]-h[-2][1])-(h[-1][1]-h[-2][1])*(c[0]-h[-2][0])<=0: h.pop()
            h.append(c)
        return h[:-1]
    return moitie(p)+moitie(p[::-1])
def C(p0,p1,p2,p3,n=60):
    r=[]
    for i in range(n+1):
        t=i/n; a,b,c,d=(1-t)**3,3*t*(1-t)**2,3*t*t*(1-t),t**3
        r.append((a*p0[0]+b*p1[0]+c*p2[0]+d*p3[0], a*p0[1]+b*p1[1]+c*p2[1]+d*p3[1]))
    return r
T=(math.cos(ANG),math.sin(ANG))                       # la direction ou la plume ne laisse qu'un cheveu
def fil(x,y,l,w=17): return ([(x,y),(x+T[0]*l,y+T[1]*l)],w,14)
def pied(x): return [([(x-12,80),(x+48,20)],N*.93,F),(C((x+48,20),(x+82,42),(x+100,62),(x+122,100)),(N*.93,N*.44,N*.2,5),F)]
def bord(x,y,x2): return y+(x2-x)*math.tan(ANG)        # la ligne du bec de plume qui passe par (x,y), en x2
DEMI=7/math.cos(ANG)                                    # demi-epaisseur d'un filet, a la verticale
def E():
    return [(C((262,744),(118,704),(30,560),(30,380))+C((30,380),(30,190),(126,38),(296,26)),N,F),
            (C((296,26),(372,24),(440,78),(484,160)),(N,5),F),
            (C((226,722),(292,636),(376,640),(432,706)),N,F),([(432,706),(500,636)],N,F),
            (C((497,634),(528,606),(536,566),(516,524)),(40,20,4),F),
            ([(196,618),(196,132)],27,14),([(262,606),(262,104)],N*.72,F),
            (C((120,398),(226,350),(318,430),(420,384)),N*.76,F),([(404,412),(464,348)],N*.92,F),
            (C((450,398),(458,440),(458,456),(450,490)),(24,3),8),(C((450,362),(458,326),(458,306),(450,272)),(24,3),8),
            (C((36,474),(0,480),(-26,498),(-44,530)),(46,3),6),(C((36,300),(0,292),(-26,272),(-44,240)),(46,3),6)]
def l():
    x=52
    return [([(x,704),(x,80)],N,F),(C((x,704),(x-34,762),(x+14,806),(x+92,814)),(N,4),F),(C((x-6,668),(x-52,690),(x-78,662),(x-90,616)),(N*.8,3),F)]+pied(x)
def o():
    h=bord(168,434,52); b=bord(108,22,236)
    return [([(52,h),(52,80)],N,F),([(40,92),(108,22)],N,F),fil(108,22+DEMI,170),([(236,368),(236,b)],N,F),fil(52,h-DEMI,154),([(168,434),(236,366)],N,F)]
def i():
    x=52
    return [([(x,340),(x,80)],N,F),([(x-44,398),(x+12,340)],N*.9,F),([(x-24,566),(x+42,498)],N*.92,F)]+pied(x)
def s():
    h=bord(156,430,60); b=bord(88,22,214)
    return [([(60,h),(60,308)],N,F),([(60,308),(214,186)],N,F),([(214,186),(214,b)],N,F),fil(60,h-DEMI,128),([(156,430),(226,358)],N*.95,F),
            (C((222,354),(248,332),(250,304),(238,268)),(56,26,3),F),([(14,96),(88,22)],N*.96,F),fil(88,22+DEMI,168)]
def e():
    h=bord(166,434,52); q=bord(236,362,72)
    return [([(52,h),(52,80)],N,F),([(40,92),(108,22)],N,F),fil(52,h-DEMI,152),([(166,434),(236,362)],N*.95,F),fil(72,q+DEMI,212),
            (C((108,22),(176,40),(222,84),(258,146)),(N,N*.5,N*.24,5),F)]
MOT=[(E,0),(l,592),(o,784),(i,1098),(s,1284),(e,1580)]; LARG=1900
def ornement(cx,y):
    r=[([(cx-34,y+34),(cx+34,y-34)],96,F)]
    for g in (-1,1):
        r.append(('poly',[(cx+g*96,y),(cx+g*190,y+20),(cx+g*760,y+3),(cx+g*930,y+44),(cx+g*770,y-5),(cx+g*190,y-20)]))
        r.append(('poly',[(cx+g*150,y+34),(cx+g*176,y+8),(cx+g*202,y+34),(cx+g*176,y+60)])); r.append(('poly',[(cx+g*150,y-34),(cx+g*176,y-60),(cx+g*202,y-34),(cx+g*176,y-8)]))
    return r
def tracer(d,traits,ox,oy,k):
    for tr in traits:
        if tr[0]=='poly': d.polygon([(ox+x*k,oy-y*k) for x,y in tr[1]],fill=255); continue
        pts,w,t=tr; n=len(pts)-1
        for q in range(n):
            a,b=pts[q],pts[q+1]
            wa,wb=(float(np.interp(z/n*(len(w)-1),range(len(w)),w)) for z in (q,q+1)) if isinstance(w,tuple) else (w,w)
            d.polygon([(ox+x*k,oy-y*k) for x,y in enveloppe([(a[0]+x,a[1]+y) for x,y in plume(wa,t)]+[(b[0]+x,b[1]+y) for x,y in plume(wb,t)])],fill=255)
def masque(k,marge,orn=False,mot=MOT,larg=LARG):
    bas=170 if orn else 40; h=870
    im=Image.new('L',(int(larg*k+2*marge),int((h+bas)*k+2*marge)),0); d=ImageDraw.Draw(im); oy=im.size[1]-marge-bas*k
    for f,x in mot: tracer(d,f(),marge+(x+50)*k,oy,k)
    if orn: tracer(d,ornement(larg/2,-112),marge,oy,k)
    return im
if __name__=='__main__':
    im=masque(1,60,True); f=Image.new('L',im.size,255); f.paste(0,mask=im); f.save('essai2.png'); print(im.size, im.getbbox())
