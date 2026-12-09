import struct, math
D=0.0174532925199432958
THR=4.0*D
M_PI=3.14159265358979323846; M2=2*M_PI
def asdelta(v):
    while v<=-M_PI: v+=M2
    while v>M_PI: v-=M2
    return v
def step(s,dprev,dnext):
    x=asdelta(dnext*D-dprev*D)/1.0
    lim=50.0*D
    x=max(-lim,min(lim,x))
    return (1.0-0.3)*s+0.3*x
def nxt(x,k):
    i=struct.unpack('<q',struct.pack('<d',x))[0]+k
    return struct.unpack('<d',struct.pack('<q',i))[0]
def tracks(N=250):
    """Track in Grad je Schritt: 4 Grad/s bis zum Ende, im letzten Schritt ist die
    geglaettete Drehrate bitgenau gleich der Schwelle 4 Grad (Grenzfall >= gegen >)."""
    d=[4.0*(n-N) for n in range(N)]
    s=0.0
    for n in range(1,N): s=step(s,d[n-1],d[n])
    prev=d[-1]; tp=prev*D
    for k in range(-3000,3000):
        x=nxt(THR,k)
        c=(tp+x)/D
        if step(s,prev,c)==THR: return d+[c]
    raise SystemExit("kein Treffer")
