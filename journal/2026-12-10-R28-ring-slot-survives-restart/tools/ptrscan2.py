import sys, struct, subprocess, os, numpy as np
# usage: ptrscan2.py WORKDIR SNAP SLOT BACKHEX  (snap name e.g. p1d)
W, SNAP, slot, back = sys.argv[1], sys.argv[2], int(sys.argv[3],16), int(sys.argv[4],16)
ctl=os.path.join(os.path.dirname(os.path.abspath(__file__)),"ctl.py")
env=dict(os.environ,R21_DIR=W)
def peek(a,n):
    out=subprocess.run(["python3",ctl,"peek",f"{a:x}",str(n)],env=env,capture_output=True,text=True).stdout.split()
    return bytes.fromhex(out[1]) if out and out[0]=="ok" else b""
idx=[tuple(int(x,16) if i==0 else int(x) for i,x in enumerate(l.split())) for l in open(f"{W}/{SNAP}.bin.idx")]
mm=np.memmap(f"{W}/{SNAP}.bin",dtype=np.uint8,mode="r")
d=None
for a,l,o in idx:
    if a<=slot<a+l: d=bytes(mm[o+slot-a-0x80:o+slot-a+0x80]); base=a; break
print("slot in region base %x, offset %#x"%(base,slot-base))
print("around slot (slot at +0x80):")
for i in range(0,0x100,16): print(f"{slot-0x80+i:x}", d[i:i+16].hex(' ',4))
lo,hi=slot-back,slot+4
hits=[]
def scan(buf,a):
    arr=np.frombuffer(buf[:len(buf)&~7],dtype=np.uint64)
    for i in np.nonzero((arr>=lo)&(arr<hi))[0]: hits.append((a+8*int(i),int(arr[i])))
for a,l,o in idx:
    # snapshot regions are 8-aligned
    scan(bytes(mm[o:o+l]),a)
bs=int(sys.argv[5],16); be=int(sys.argv[6],16)
a=bs
while a<be:
    b=peek(a,min(0x40000,be-a))
    if not b: print("peek fail",hex(a)); break
    scan(b,a); a+=len(b)
print("pointers into [slot-%#x, slot]:"%back,len(hits))
for ad,v in hits[:80]:
    reg="binary" if bs<=ad<be else "snap"
    print(f"{ad:x} ({reg}) -> {v:x} (slot-{slot-v:#x})")
