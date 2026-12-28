"""Bits saved by trick, with and without talon picks and discards. Written by the review of note 08. Run beside the .pkl files."""
import pickle,numpy as np
def load(*f):
    R=[]
    for i,x in enumerate(f):
        for r in pickle.load(open(x,"rb")): r["deal"]+=100000*i; R.append(r)
    return R
def soft(s,a):
    s=a*s; w=np.exp(s-s.max()); return w/w.sum()
def head(r):
    ok=((r["bits"][:,None]>>np.arange(4))&1).astype(bool); ok[~ok.any(1)]=True
    x=np.where(ok,r["ch"][r["cards"]],-np.inf); x=np.exp(x-x.max(1,keepdims=True)); return x/x.sum(1,keepdims=True)
def run(R,name):
    k=256; b={}
    ph=np.array([r["trick"] for r in R]); rows=[]
    c={}
    for r in R:
        c[r["contract"]]=c.get(r["contract"],0)+1
        un=(r["bits"]>>4&1).astype(bool);t=r["true"];hit=np.stack([(r["places"][:r["k"]]==j) for j in range(4)],2)
        u=hit.mean(0); f=lambda m:-np.log2((np.maximum(m,1e-4)/np.maximum(m,1e-4).sum(1,keepdims=True))[np.arange(len(t)),t])[un].sum()
        L=r["L"][:r["k"],:,0]
        w=lambda s,a:.95*np.tensordot(soft(s,a),hit,(0,0))+.05*u
        b0=f(u); rows.append([un.sum(),b0-f(head(r)),b0-f(w(L.sum(1),.25)),b0-f(w(L.sum(1),.5)),b0-f(w(L[:,[0,2,3]].sum(1),.25)),b0-f(w(L[:,[0,2,3]].sum(1),.5)),b0-f(w(L[:,[0,2,3]].sum(1),1)), r["declarer"]==0])
    A=np.array(rows,float); print(name,"contracts",c)
    print("cols: head, all.25, all.5, noDisc.25, noDisc.5, noDisc1")
    for lo,hi in ((1,2),(3,4),(5,6),(7,8),(9,12),(1,12)):
        s=(ph>=lo)&(ph<=hi); print(lo,hi,s.sum(),(A[s,1:7].sum(0)/A[s,0].sum()).round(3))
    for d in (1,0): s=A[:,7]==d; print("I declare" if d else "other declares",(A[s,1:7].sum(0)/A[s,0].sum()).round(3))
R=load("search.pkl","search2.pkl"); run(R,"agents")
S=load("strangers.pkl","strangers2.pkl"); run(S,"strangers"); 
P=pickle.load(open("plain2.pkl","rb")); print(len(P),len({r["deal"] for r in P}))
from collections import Counter
print("roles",Counter(r["role"] for r in R),Counter(r["role"] for r in S))
# strangers: rank by phases
for nm,ph in (("all",[0,1,2,3]),("no disc",[0,2,3])):
    print(nm,np.mean([(r["L"][:-1][:,ph,0].sum(1)>r["L"][-1][ph,0].sum()).mean() for r in S]))
