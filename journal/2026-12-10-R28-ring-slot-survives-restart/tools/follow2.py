import sys, os, subprocess
# usage: follow2.py WORKDIR : chains with a scan over the first heap hop; prints candidate slots and the ones whose page header is 0x4071
W=sys.argv[1]
ctl=os.path.join(os.path.dirname(os.path.abspath(__file__)),"ctl.py"); env=dict(os.environ,R21_DIR=W)
def run(*a): return subprocess.run(["python3",ctl,*a],env=env,capture_output=True,text=True).stdout.split()
def rb(a,n):
    o=run("peek",f"{a:x}",str(n))
    return bytes.fromhex(o[1]) if o and o[0]=="ok" and len(o)>1 else None
def r64(a):
    b=rb(a,8); return int.from_bytes(b,"little") if b else None
pid=int(run("pid")[0]); base=None
for l in open(f"/proc/{pid}/maps"):
    if l.rstrip().endswith("bin/discord-phoenix"): base=int(l.split("-")[0],16); break
print("pid",pid,"base %x"%base)
chains=[("A",0x18ae00a8,[(None,5248,0),(None,6440,16)]),("B",0x18afde98,[(None,None,None)])]
def check(P):
    h=r64(P-8)
    return h==0x4071
# chain A: static -> X0 ; X0[i] -> Y ; Y+5248 -> Z ; Z+6440 -> P+16
X0=r64(base+0x18ae00a8); sz=r64(X0-8)&~7; print("A X0 %x chunk size %#x"%(X0,sz))
data=rb(X0,sz-8)
for i in range(0,len(data)-7,8):
    Y=int.from_bytes(data[i:i+8],"little")
    if Y<0x10000: continue
    Z=r64(Y+5248)
    if not Z or Z<0x10000: continue
    p=r64(Z+6440)
    if not p: continue
    P=p-16
    if check(P): print("A hit X0+%d -> page %x slot %x"%(i,P,P+0x3fdc))
# chain B: static -> X0 ; X0[i] -> Y+128 ; Y+392 -> Z ; Z+16 -> P
X0=r64(base+0x18afde98); sz=r64(X0-8)&~7; print("B X0 %x chunk size %#x"%(X0,sz))
data=rb(X0,sz-8)
for i in range(0,len(data)-7,8):
    y=int.from_bytes(data[i:i+8],"little")
    if y<0x10000: continue
    Y=y-128
    Z=r64(Y+392)
    if not Z or Z<0x10000: continue
    P=r64(Z+16)
    if P and check(P): print("B hit X0+%d -> page %x slot %x"%(i,P,P+0x3fdc))
