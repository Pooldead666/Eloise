# Fabrique le logo d'Eloise et ses declinaisons (rose, noir, bleu).  python logo.py <dossier de sortie>
import math, sys, os, zlib, numpy as np
from PIL import Image, ImageFilter
import plume2 as P
S=2                                                     # dessine deux fois plus grand, puis reduit : bords nets
def disque(m,r):
    H,W=m.shape; y,x=np.ogrid[-min(H//2,int(r)+2):min(H//2,int(r)+2)+1, -min(W//2,int(r)+2):min(W//2,int(r)+2)+1]
    d=(x*x+y*y<=r*r).astype(np.float32); n=np.zeros((H,W),np.float32); n[:d.shape[0],:d.shape[1]]=d
    n=np.roll(n,(-(d.shape[0]//2),-(d.shape[1]//2)),(0,1))
    return np.fft.irfft2(np.fft.rfft2(m.astype(np.float32))*np.fft.rfft2(n),s=(H,W))>.5
def flou(a,r): return np.asarray(Image.fromarray((np.clip(a,0,1)*255).astype('uint8')).filter(ImageFilter.GaussianBlur(r)),np.float32)/255
def degrade(h,arrets):
    y=np.linspace(0,1,h); xs=[a for a,_ in arrets]; cs=np.array([c for _,c in arrets],float)
    return np.stack([np.interp(y,xs,cs[:,i]) for i in range(3)],1)
ROSE=[(0,(255,228,243)),(.26,(255,158,212)),(.505,(255,74,168)),(.52,(190,0,102)),(.74,(255,32,146)),(1,(255,140,204))]
CIEL=[(0,(150,232,255)),(.5,(36,168,255)),(1,(0,98,255))]
def logo(k,orn=True,mot=P.MOT,larg=P.LARG,noir=15,bleu=13,halo=1.0,relief=16,marge=190,arrets=ROSE):
    k*=S; M=int(marge*k); brut=P.masque(k,M,orn,mot,larg)
    m=np.asarray(brut.filter(ImageFilter.GaussianBlur(1.6*k)),np.float32)/255>.42; H,W=m.shape
    n=disque(m,noir*k); b=disque(m,(noir+bleu)*k); out=np.zeros((H,W,4),np.float32)
    def poser(c,al):
        al=np.clip(np.asarray(al,np.float32),0,1)[...,None]; c=np.broadcast_to(np.asarray(c,np.float32),(H,W,3)); a0=out[...,3:].copy(); a=al+a0*(1-al)
        out[...,:3]=np.where(a>1e-6,(c*al+out[...,:3]*a0*(1-al))/np.maximum(a,1e-6),0); out[...,3:]=a
    if halo: poser((0,112,255),flou(b,44*k)*.8*halo); poser((255,30,150),flou(m,24*k)*.5*halo)
    if relief:
        ext=b.copy()
        for q in range(1,int(relief*k)+1): ext[q:,q:]|=b[:-q,:-q]
        poser((3,30,104),ext)
    ys=np.nonzero(m.any(1))[0]; haut,basm=ys[0],ys[-1]
    if orn: basm=int(H-M-130*k)
    def nappe(ar):
        d=degrade(max(2,basm-haut),ar); g=np.empty((H,3)); g[:haut]=d[0]; g[basm:]=d[-1]; g[haut:haut+len(d)]=d; return np.broadcast_to(g[:,None,:],(H,W,3))
    poser(nappe(CIEL),b); poser((7,5,13),n)
    s=flou(m,4.5*k); q=max(1,int(3.5*k)); e=np.roll(s,(q,q),(0,1))-np.roll(s,(-q,-q),(0,1))
    poser(np.clip(nappe(arrets)+np.clip(-e,0,1)[...,None]*165-np.clip(e,0,1)[...,None]*np.array([150,125,90]),0,255),m)
    pre=np.dstack([out[...,:3]*out[...,3:],out[...,3:]*255]); h2,w2=H//S,W//S
    pre=pre[:h2*S,:w2*S].reshape(h2,S,w2,S,4).mean((1,3)); a=pre[...,3:]/255
    return Image.fromarray(np.dstack([np.where(a>1e-4,pre[...,:3]/np.maximum(a,1e-4),0),pre[...,3:]]).round().clip(0,255).astype('uint8'),'RGBA')
def serre(im,seuil=8):
    a=np.asarray(im)[...,3]>seuil; y=np.nonzero(a.any(1))[0]; x=np.nonzero(a.any(0))[0]; return im.crop((x[0],y[0],x[-1]+1,y[-1]+1))
def cadre(im,W,H,bord=0):
    k=min((W-2*bord)/im.width,(H-2*bord)/im.height); q=im.convert('RGBa').resize((round(im.width*k),round(im.height*k)),Image.LANCZOS).convert('RGBA'); f=Image.new('RGBA',(W,H),(0,0,0,0)); f.alpha_composite(q,((W-q.width)//2,(H-q.height)//2)); return f
def icone(t=512):
    e=serre(logo(.62,False,[(P.E,0)],640,noir=20,bleu=22,halo=.0,relief=14,marge=110))
    k=t/512; g=Image.new('RGBA',(t,t),(0,0,0,0)); y,x=np.mgrid[0:t*2,0:t*2]/(2*t)
    r=.2; dx=np.maximum(np.abs(x-.5)-(.5-.02-r),0); dy=np.maximum(np.abs(y-.5)-(.5-.02-r),0); d=np.hypot(dx,dy)-r
    f=np.zeros((2*t,2*t,4)); base=np.array([9,8,18]); lu=np.exp(-(((x-.3)**2+(y-.25)**2)/.10))[...,None]*np.array([58,6,40])+np.exp(-(((x-.8)**2+(y-.85)**2)/.12))[...,None]*np.array([0,28,78])
    f[...,:3]=np.clip(base+lu,0,255); f[...,3]=np.where(d<0,255,0); lis=(d<0)&(d>-.028); p=((x+y)/2)[...,None]
    f[lis,:3]=(np.array([255,46,152])*(1-p)+np.array([24,160,255])*p)[lis]
    pre=f.copy(); pre[...,:3]*=f[...,3:]/255; pre=pre.reshape(t,2,t,2,4).mean((1,3)); a=pre[...,3:]/255
    g=Image.fromarray(np.dstack([np.where(a>1e-4,pre[...,:3]/np.maximum(a,1e-4),0),pre[...,3:]]).round().clip(0,255).astype('uint8'),'RGBA')
    c=cadre(e,int(t*.86),int(t*.80)); g.alpha_composite(c,((t-c.width)//2,(t-c.height)//2)); return g
if __name__=='__main__':
    d=sys.argv[1]; os.makedirs(d,exist_ok=True)
    grand=serre(logo(.80,True),3); grand.save(d+'/eloise-logo.png',optimize=True)
    mot=serre(logo(.62,False,noir=13,bleu=17,halo=0,relief=0,marge=110)); mot.save(d+'/eloise-mot-grand.png')
    cadre(mot,560,276,4).save(d+'/eloise-wordmark.png',optimize=True)
    petit=cadre(mot,320,156,1); a=np.asarray(petit).astype(np.uint32); al=a[...,3:]; pm=np.dstack([(a[...,:3]*al+127)//255,al]).astype('uint8')
    open(d+'/eloise_logo.rgba.zlib','wb').write(zlib.compress(pm.tobytes(),9))
    ic=icone(512); ic.save(d+'/eloise-icone.png',optimize=True); ic.save(d+'/icon.ico',sizes=[(z,z) for z in (16,32,48,64,128,256)])
    f=Image.new('RGBA',(1500,1300),(9,8,16,255)); a=grand.copy(); a.thumbnail((1420,860)); f.alpha_composite(a,((1500-a.width)//2,10)); x=30
    for h in (150,80,53,32,21): q=cadre(mot,round(mot.width*h/mot.height)+2,h); f.alpha_composite(q,(x,900)); x+=q.width+36
    x=30
    for t in (200,64,48,32,16): f.alpha_composite(ic.resize((t,t),Image.LANCZOS),(x,1080)); x+=t+30
    f.convert('RGB').save(d+'/apercu.png')
    for n in sorted(os.listdir(d)): print(n,os.path.getsize(d+'/'+n))
