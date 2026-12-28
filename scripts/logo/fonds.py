# Fonds du lanceur, entierement dessines par ce programme : une ville la nuit, noire, neons roses et bleus, et son reflet dans l'eau.
# python fonds.py <dossier de sortie>
import sys, math, numpy as np
from PIL import Image, ImageDraw, ImageFilter
ROSE,BLEU,CLAIR=np.array([1.,.10,.40]),np.array([.03,.24,1.]),np.array([1.,.72,.88])
def flou(im,r): return im.filter(ImageFilter.GaussianBlur(r))
def tab(im): return np.asarray(im,float)/255
def large(a,r):
    # flou a virgule : en 8 bits, le bord du halo se voit
    h,w=a.shape[:2]; n=max(1,int(3*r/4)); g=np.exp(-.5*(np.arange(-n,n+1)/(r/4))**2); g/=g.sum(); o=[]
    for i in range(3):
        q=np.asarray(Image.fromarray(a[...,i].astype(np.float32)).resize((w//4,h//4),Image.BOX))
        for _ in range(2): q=np.apply_along_axis(lambda l:np.convolve(l,g,'same'),0,q).T
        o.append(np.asarray(Image.fromarray(q.astype(np.float32)).resize((w,h),Image.BICUBIC)))
    return np.stack(o,-1)
def palmier(d,x,y,h,pench,r,s):
    pts=[(x+pench*h*t*t,y-h*t) for t in np.linspace(0,1,40)]
    e=[h*.017*(1-.5*i/39)+h*.0022*(i%2) for i in range(40)]; d.polygon([(x-q,y) for (x,y),q in zip(pts,e)]+[(x+q,y) for (x,y),q in zip(pts[::-1],e[::-1])],fill=s)
    cx,cy=pts[-1]
    for a in np.linspace(-200,20,13):
        a=math.radians(a+r.uniform(-7,7)); L=h*r.uniform(.30,.40); q=[]
        for t in np.linspace(0,1,26): q.append((cx+math.cos(a)*L*t,cy+math.sin(a)*L*t+L*.75*t*t))
        for i in range(1,26):
            (x0,y0),(x1,y1)=q[i-1],q[i]; d.line([x0,y0,x1,y1],fill=s,width=max(2,int(h*.007)))
            n=math.atan2(y1-y0,x1-x0); l=h*.085*math.sin(math.pi*min(1,.12+i/26*.86))
            for c in (1,-1): d.line([x1,y1,x1+math.cos(n+c*.95)*l,y1+math.sin(n+c*.95)*l+l*.55],fill=s,width=max(1,int(h*.005)))
def ville(W,H,foyer,horizon,graine,palmiers,haut):
    r=np.random.default_rng(graine); k=2; w,h=W*k,H*k; hy=int(h*horizon); yy,xx=np.mgrid[0:h,0:w].astype(np.float32); X=xx/w; Y=yy/h
    c=np.zeros((h,w,3),np.float32)+np.array([.0035,.003,.007],np.float32)
    # le ciel : noir, une lueur bleue large, une lueur rose plus basse derriere les tours
    dx=(X-foyer)*w/h; dy=(Y-horizon)
    c+=np.exp(-((dx*.80)**2+(dy*2.0)**2)*3.6)[...,None]*BLEU*.21
    c+=np.exp(-((dx*.95)**2+(dy*3.0)**2)*4.5)[...,None]*ROSE*.42
    petit=Image.fromarray((r.random((9,16))*255).astype(np.uint8)).resize((w,h),Image.BICUBIC); c*=(.72+.56*tab(petit))[...,None]
    for plan,(clarte,taille,dens) in enumerate([(.030,.62,.10),(.012,1.,.20)]):
        corps=Image.new('L',(w,h),0); d=ImageDraw.Draw(corps); fen=Image.new('RGB',(w,h),0); f=ImageDraw.Draw(fen); neon=Image.new('RGB',(w,h),0); n=ImageDraw.Draw(neon); x=-20
        while x<w:
            l=int(r.uniform(.016,.040)*w*(.8+.2*taille)); env=math.exp(-((x/w-foyer)/.24)**2); t=int(h*haut*taille*(.10+.34*env*r.uniform(.45,1.12)+.03*r.random())); y=hy-t
            d.rectangle([x,y,x+l,hy],fill=255)
            if r.random()<.35 and t>h*.12: g=int(l*.22); d.rectangle([x+g,y-int(t*.07),x+l-g,y],fill=255)
            if r.random()<.30 and t>h*.16: d.line([x+l//2,y-int(t*.16),x+l//2,y],fill=255,width=3)
            pas=max(7,int(h*.0078)); g=max(3,int(pas*.42))
            for a in range(x+pas,x+l-pas,pas):
                for b in range(y+pas,hy-pas//2,int(pas*1.35)):
                    if r.random()<dens: v=r.random()**2*.9+.1; col=ROSE if r.random()<.46 else BLEU*1.0 if r.random()<.62 else CLAIR; f.rectangle([a,b,a+g,b+int(g*1.2)],fill=tuple(int(255*min(1,q*v+.03)) for q in col))
            if plan and env>.25 and r.random()<.55:
                col=tuple(int(255*q) for q in (ROSE if r.random()<.55 else BLEU)); e=max(3,int(h*.0032)); m=r.random()
                if m<.45: n.line([x+3,y+2,x+l-3,y+2],fill=col,width=e)
                elif m<.8: a=x+l-int(l*.16); n.line([a,y+int(t*.08),a,y+int(t*r.uniform(.35,.8))],fill=col,width=e)
                else: n.rectangle([x+int(l*.2),y+int(t*.10),x+int(l*.8),y+int(t*.10)+int(l*.42)],outline=col,width=e)
            x+=l+int(r.uniform(-.004,.010)*w)
        m=tab(corps)[...,None]; brume=np.exp(-np.clip(hy-yy,0,None)/(h*.10))[...,None]*np.exp(-((X-foyer)/.34)**2)[...,None]
        c=c*(1-m)+m*(np.array([.35,.30,1.])*clarte*.20+ROSE*brume*clarte*3.2+BLEU*brume*clarte*1.4)
        fe=tab(fen); c+=fe**2.0*(.55 if plan else .22)+tab(flou(fen,h*.004))**1.6*.35
        ne=tab(neon); c+=ne**2.*1.5+ne*.12+large(ne,h*.007)*.75+large(ne,h*.024)*.75+large(ne,h*.06)*.9
    # l'eau : le reflet, etire et brise par les vagues
    prof=np.clip((yy-hy)/(h-hy),0,1); src=np.clip(hy-(yy-hy)*.80,0,h-1); onde=np.sin(yy*.085*(1.35-prof)+3*np.sin(X*9+yy*.012))+.6*np.sin(yy*.21*(1.2-.8*prof)+X*31)
    sx=np.clip(xx+onde*(2+26*prof),0,w-1); src=np.clip(src+onde*(1+7*prof),0,hy-1); ref=c[src.astype(int),sx.astype(int)]
    ref=np.stack([tab(flou(Image.fromarray((np.clip(ref[...,i],0,1)**.5*255).astype(np.uint8)),h*.0035))**2 for i in range(3)],-1)
    eau=ref*(.50-.40*prof[...,None])*(.70+.30*np.sign(onde)*np.minimum(1,np.abs(onde)))[...,None]+np.array([.0008,.001,.003])
    c=np.where((yy>=hy)[...,None],eau,c); c+=np.exp(-((yy-hy)/(h*.0022))**2)[...,None]*np.exp(-((X-foyer)/.22)**2)[...,None]*ROSE*.45
    ombre=Image.new('L',(w,h),0); d=ImageDraw.Draw(ombre)
    for a,b,t,p in palmiers: palmier(d,a*w,b*h,t*h,p,r,255)
    m=tab(ombre)[...,None]; bord=np.clip(m[...,0]-np.roll(tab(flou(ombre,h*.0012)),int(h*.0022),1),0,1)[...,None]
    c=c*(1-m)+m*np.array([.0035,.003,.008])+bord*m*ROSE*.07
    halo=large(np.clip(c,0,1),h*.022); c=c+halo*.55
    c*=(1-.62*np.clip(1-X/foyer,0,1)**1.2)[...,None]                       # la gauche reste sombre : le texte de la page s'y lit
    c=1-np.exp(-np.clip(c-.0028,0,None)*1.9); im=Image.fromarray((np.clip(c,0,1)**(1/2.2)*255).astype(np.uint8)).resize((W,H),Image.LANCZOS)
    a=np.asarray(im,float)+r.normal(0,1.5,(H,W,1)); return Image.fromarray(np.clip(a,0,255).astype(np.uint8))
if __name__=='__main__':
    o=sys.argv[1]
    ville(1600,900,.73,.60,7,[(.955,1.03,.74,-.10),(.885,1.04,.52,.07)],1.0).save(o+'/cinema-stage.jpg',quality=88,optimize=True,progressive=True)
    ville(1280,420,.78,.66,21,[(.97,1.06,.92,-.08)],1.15).save(o+'/hero-banner.jpg',quality=88,optimize=True,progressive=True)
