# Contours des lettres pour le logo en relief du lanceur (logo3d.ts) : dans le cadre 560 x 276 du logo a plat.
import sys, math, numpy as np
from PIL import Image, ImageFilter
import plume2 as P, logo as L
W,H=560,276
def cadre_plat():
    im=L.logo(.62,False,noir=13,bleu=17,halo=0,relief=0,marge=110); a=np.asarray(im)[...,3]>8
    y=np.nonzero(a.any(1))[0]; x=np.nonzero(a.any(0))[0]; w,h=x[-1]+1-x[0],y[-1]+1-y[0]; k=min((W-8)/w,(H-8)/h); rw,rh=round(w*k),round(h*k)
    M=int(110*.62*L.S)
    # unites du dessin -> pixels du cadre
    fx=lambda u:((u*.62*L.S+M)/L.S-x[0])*(rw/w)+(W-rw)//2
    fy=lambda v:((v*.62*L.S+M)/L.S-y[0])*(rh/h)+(H-rh)//2
    return fx,fy
def iso(a,niv):
    b=a>=niv; h,w=b.shape; c=b[:-1,:-1]*1+b[:-1,1:]*2+b[1:,1:]*4+b[1:,:-1]*8
    ys,xs=np.nonzero((c>0)&(c<15)); suite={}
    def haut(y,x): return ('h',y,x)
    def gauche(y,x): return ('v',y,x)
    # aretes : dessus, droite, dessous, gauche ; l'encre reste a gauche du trajet (vue ecran, y vers le bas)
    T={1:[(3,0)],2:[(0,1)],3:[(3,1)],4:[(1,2)],5:[(3,0),(1,2)],6:[(0,2)],7:[(3,2)],8:[(2,3)],9:[(2,0)],10:[(0,1),(2,3)],11:[(2,1)],12:[(1,3)],13:[(1,0)],14:[(0,3)]}
    for y,x in zip(ys.tolist(),xs.tolist()):
        ar=(haut(y,x),gauche(y,x+1),haut(y+1,x),gauche(y,x))
        for p,q in T[int(c[y,x])]: suite.setdefault(ar[p],[]).append(ar[q])
    def pt(e):
        t,y,x=e; v0=a[y,x]; v1=a[y,x+1] if t=='h' else a[y+1,x]; f=(niv-v0)/(v1-v0); return (x+f,y) if t=='h' else (x,y+f)
    boucles=[]
    while suite:
        d=next(iter(suite)); e=d; r=[]
        while e in suite:
            r.append(pt(e)); s=suite[e]; n=s.pop()
            if not s: del suite[e]
            e=n
            if e==d: break
        if len(r)>40: boucles.append(np.array(r))
    return boucles
def reechantillonne(p,pas):
    q=np.vstack([p,p[:1]]); s=np.concatenate([[0],np.cumsum(np.hypot(*np.diff(q,axis=0).T))]); n=max(12,round(s[-1]/pas)); t=np.arange(n)*s[-1]/n
    return np.stack([np.interp(t,s,q[:,i]) for i in (0,1)],1),s[-1]
def controle(q):
    p=q.copy()
    for _ in range(60): p+=q-(np.roll(p,1,0)+4*p+np.roll(p,-1,0))/6
    return p
def aire(p): x,y=p.T; return .5*np.sum(x*np.roll(y,-1)-np.roll(x,-1)*y)
def main(maxi=3240):
    k=2.0; M=int(110*k); brut=P.masque(k,M,False); a=np.asarray(brut.filter(ImageFilter.GaussianBlur(1.6*k)),float)/255
    fx,fy=cadre_plat(); bs=[np.stack([fx((b[:,0]+.5-M)/k),fy((b[:,1]+.5-M)/k)],1) for b in iso(a,.42)]
    bs=[b for b in bs if abs(aire(b))>3]
    if sum(aire(b) for b in bs)>0: bs=[b[::-1] for b in bs]          # contour exterieur : sens inverse des aiguilles, vu a l'ecran
    tour=sum(reechantillonne(b,1)[1] for b in bs); pas=max(1.2,tour/maxi*1.004); D='0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_'
    codes=[]; n=0; ecart=0; toutes=[]
    for b in bs:
        q,_=reechantillonne(b,pas); c=controle(q); n+=len(c); i=np.round(c*64).astype(int); toutes.append(q)
        s=''.join(D[(v>>12)&63]+D[(v>>6)&63]+D[v&63] for v in i[0])
        for d in np.diff(i,axis=0): s+=''.join(D[(v+2048)>>6]+D[(v+2048)&63] for v in d)
        codes.append(s)
    print(len(bs),'contours, tour',round(tour),'px, pas',round(pas,2),'px,',n,'points, aires',[round(aire(b)) for b in bs],file=sys.stderr)
    return codes,toutes
if __name__=='__main__':
    codes,t=main(); txt='.'.join(codes); open('sortie/contours.txt','w').write(txt); print(len(txt),'signes')
    f=Image.new('RGBA',(W*3,H*3),(9,8,16,255)); w=Image.open('sortie/eloise-wordmark.png').resize((W*3,H*3),Image.LANCZOS); f.alpha_composite(w)
    from PIL import ImageDraw
    d=ImageDraw.Draw(f)
    for q in t: d.line([tuple(v*3) for v in q]+[tuple(q[0]*3)],fill=(255,255,0,255),width=1)
    f.convert('RGB').save('sortie/contours.png')
