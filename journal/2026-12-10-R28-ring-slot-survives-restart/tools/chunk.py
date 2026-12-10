import sys, struct, numpy as np
# usage: chunk.py WORKDIR SNAP SLOT : walk glibc heap chunks to the one holding SLOT
W,SNAP,slot=sys.argv[1],sys.argv[2],int(sys.argv[3],16)
idx=[tuple(int(x,16) if i==0 else int(x) for i,x in enumerate(l.split())) for l in open(f"{W}/{SNAP}.bin.idx")]
mm=np.memmap(f"{W}/{SNAP}.bin",dtype=np.uint8,mode="r")
for a,l,o in idx:
    if a<=slot<a+l: base,ln,off=a,l,o
buf=mm[off:off+ln]
p=0; n=0
while p+16<=ln:
    sz=struct.unpack_from("<Q",buf,p+8)[0]&~7
    if sz<16 or p+sz>ln: print("bad chunk at",hex(base+p),hex(sz)); break
    if p<=slot-base<p+sz:
        print("chunk hdr %x size %#x user %x..%x, slot at user+%#x"%(base+p,sz,base+p+16,base+p+sz,slot-(base+p+16)))
        print("prev size field/ size field raw", struct.unpack_from("<QQ",buf,p))
        break
    p+=sz; n+=1
print("chunks walked",n)
