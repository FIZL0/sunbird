import sys, os, struct, subprocess, numpy as np
# usage: graph.py WORKDIR SNAP SLOT BINLO BINHI  -> reverse BFS from the chunk holding SLOT to the binary's data
W,SNAP,slot,bl,bh=sys.argv[1],sys.argv[2],int(sys.argv[3],16),int(sys.argv[4],16),int(sys.argv[5],16)
ctl=os.path.join(os.path.dirname(os.path.abspath(__file__)),"ctl.py"); env=dict(os.environ,R21_DIR=W)
def peek(a,n):
    o=subprocess.run(["python3",ctl,"peek",f"{a:x}",str(n)],env=env,capture_output=True,text=True).stdout.split()
    return bytes.fromhex(o[1]) if o and o[0]=="ok" else b""
idx=[tuple(int(x,16) if i==0 else int(x) for i,x in enumerate(l.split())) for l in open(f"{W}/{SNAP}.bin.idx")]
mm=np.memmap(f"{W}/{SNAP}.bin",dtype=np.uint8,mode="r")
# heap = region containing slot
for a,l,o in idx:
    if a<=slot<a+l: hb,hl,ho=a,l,o
buf=mm[ho:ho+hl]
starts=[];sizes=[];p=0
while p+16<=hl:
    sz=struct.unpack_from("<Q",buf,p+8)[0]&~7
    if sz<16 or p+sz>hl: break
    starts.append(hb+p+16); sizes.append(sz-16); p+=sz
starts=np.array(starts,dtype=np.uint64); sizes=np.array(sizes,dtype=np.uint64)
print("chunks",len(starts),"walked to",hex(hb+p),"of",hex(hb+hl))
hend=hb+p
def chunk_of(addrs):
    i=np.searchsorted(starts,addrs,side="right").astype(np.int64)-1
    ok=(i>=0)&(addrs<np.uint64(hend))
    ok&=(addrs-starts[np.clip(i,0,None)])<sizes[np.clip(i,0,None)]+np.uint64(16)
    return i,ok
edges={}  # dst chunk -> list of (src_addr or ('bin',addr))
def scan(b,a,tag):
    arr=np.frombuffer(b[:len(b)&~7],dtype=np.uint64)
    m=(arr>=np.uint64(hb))&(arr<np.uint64(hend))
    ii=np.nonzero(m)[0]
    ci,ok=chunk_of(arr[ii])
    for k,c,g in zip(ii,ci,ok):
        if g: edges.setdefault(int(c),[]).append((a+8*int(k),int(arr[k]),tag))
scan(bytes(buf),hb,"heap")
for a,l,o in idx:
    if a==hb: continue
    scan(bytes(mm[o:o+l]),a,"anon")
a=bl
while a<bh:
    b=peek(a,min(0x40000,bh-a)); 
    if not b: print("peek fail"); break
    scan(b,a,"bin"); a+=len(b)
print("dst chunks with sources",len(edges))
tc,_=chunk_of(np.array([slot],dtype=np.uint64)); tc=int(tc[0])
print("target chunk",tc,hex(int(starts[tc])))
# reverse BFS
from collections import deque
prev={tc:None}; dq=deque([tc]); found=[]
while dq:
    c=dq.popleft()
    for src,val,tag in edges.get(c,[]):
        if tag=="bin":
            found.append((c,src,val)); continue
        if tag=="anon": continue
        sc,ok=chunk_of(np.array([src],dtype=np.uint64))
        sc=int(sc[0])
        if sc not in prev:
            prev[sc]=(c,src,val); dq.append(sc)
print("binary-rooted paths:",len(found))
def path(c,src,val):
    hops=[(src,val,c)]
    cur=c
    while prev[cur] is not None:
        pc,s,v=prev[cur]
        hops.append((s,v,pc)); cur=pc
    return hops
shown=0
for c,src,val in sorted(found,key=lambda f:len(path(*f)))[:5]:
    h=path(c,src,val)
    print("BIN %x -> chunk@%x"%(src,int(starts[c])), "depth",len(h))
    for s,v,pc in h:
        sc=chunk_of(np.array([s],dtype=np.uint64))[0][0]
        print("   src %x (chunk user %x +%#x) holds %x (target chunk user %x, target+%#x)"%(s,int(starts[sc]) if s>=hb else 0,(s-int(starts[sc])) if s>=hb else 0,v,int(starts[pc]),v-int(starts[pc])))
print("slot offset in its chunk:",hex(slot-int(starts[tc])))
import json
BASE=int(sys.argv[6],16)
out=[]
for c,src,val in found:
    h=path(c,src,val)
    if len(h)>4: continue
    steps=[]
    for k,(s,v,pc) in enumerate(h):
        sc=int(chunk_of(np.array([s],dtype=np.uint64))[0][0]) if s>=hb else -1
        steps.append({"src_off_in_chunk":(s-int(starts[sc])) if sc>=0 else s-BASE,"dst_delta":v-int(starts[pc])})
    out.append(steps)
json.dump({"slot_off_in_chunk":slot-int(starts[tc]),"chunk_size":int(sizes[tc]),"chains":out},open(os.path.join(W,"chains.json"),"w"))
print("chains saved",len(out))
