#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k7_glue (TrackingGlue: SkyLines + LiveTrack24). Aufruf: gen_k7_glue.py [anzahl]
# Zeile = Operationen getrennt durch " ; ". Ops: S R Z N B Q W E T D (siehe drv_k7_glue.cpp)
import random, struct, sys
random.seed(7703); N=int(sys.argv[1]) if len(sys.argv)>1 else 2000
h=lambda x: struct.pack('>d',float(x)).hex()
hx=lambda b: b.hex() if b else "-"
def key(): return "%x"%random.choice([0,1,0xdeadbeef,random.getrandbits(32),random.getrandbits(64)])
pingable=[]
def settings(force=False):
    global key_m,key_c
    key_m=key(); key_c=key()
    sl=random.random()<0.8
    cl=random.choice(["1","0","u"])
    if force: sl=True; cl="1"; key_m="%x"%random.randint(1,2**64-1); key_c="%x"%random.randint(1,2**64-1)
    srv=random.choice([b"www.livetrack24.com",b"",b"test.local",b"srv\xc3\xa4.org"])
    user=random.choice([b"ab\x00cd",b"pilot",b"",b"M\xc3\xbcller a&b",b"u"*random.choice([5,70])])
    pw=random.choice([b"pw",b"",b"p w/%",b"x"])
    vn=random.choice([b"",b"D-1234",b"Duo Discus",b"v"*random.choice([10,70])])
    global pingable
    pingable=([0] if sl and int(key_m,16)!=0 else [])+([1] if cl=="1" and int(key_c,16)!=0 else [])
    return ["S",str(int(sl)),str(random.randint(0,1)),str(random.randint(0,1)),str(random.randint(0,1)),
            str(random.choice([0,1,5,60,300,3600])),key_m,cl,str(random.randint(0,1)),key_c,
            str(int(random.random()<0.7)),hx(srv),hx(user),hx(pw),str(random.choice([0,1,5,60,300])),
            str(random.choice([0,1,2,3,4,5,8,16,255])),hx(vn)]
def lat(): return random.choice([0.0,45.5,-33.3,90.0,-90.0,random.uniform(-90,90),0.0000004])
def lon(): return random.choice([0.0,8.25,-179.9999999,180.0,random.uniform(-180,180)])
state={}
def tick(t):
    m=0
    # Bits: 1 time,2 real,4 loc,8 gs,16 track,32 baro,64 gps,128 flying,256 circling
    for b in (1,2,4,8,16,32,64,128,256):
        if random.random()<(0.85 if b in (1,2,4,128) else 0.6): m|=b
    clock=t
    tm=random.choice([t%86400,86399.999,0.0,43200.5,t%86400+0.0004])
    y=random.choice([2026,2026,1999,0]); mo=random.randint(1,12); d=random.randint(1,28)
    hh=random.randint(0,23); mi=random.randint(0,59); ss=random.randint(0,59)
    return ["T",str(int(t*1e9)),"0","0","0",h(clock),h(tm),str(y),str(mo),str(d),str(hh),str(mi),str(ss),"%x"%m,
            h(lat()),h(lon()),h(random.choice([0,90,359.9,-10,720,random.uniform(0,360)])),
            h(random.choice([0,3.5,27.7777,100,random.uniform(0,80)])),
            h(random.choice([0,500,1234.5678,-100,random.uniform(0,5000)])),
            h(random.choice([0,520,random.uniform(0,5000)])),h(random.choice([0,510,random.uniform(0,5000)])),
            h(random.choice([0,t-60,t-20,t-5,t-300])),h(random.uniform(0,3000)),h(random.uniform(0,3000)),
            h(random.choice([0,t-60,t-20,t-5,t-300])),h(random.uniform(0,3000)),h(random.uniform(0,3000)),
            h(lat()),h(lon()),h(lat()),h(lon())]
def body():
    c=random.randint(0,9)
    if c<4: return b"OK"
    if c==4: return b"OK "+bytes(random.choice(b"0123456789") for _ in range(random.randint(1,8)))
    if c==5: return struct.pack(">I",random.getrandbits(32))
    if c==6: return b"NOK : bad"
    if c==7: return b""
    return b"junk"
def crc16(data):
    c=0
    for b in data:
        c^=b<<8
        for _ in range(8):
            c=((c<<1)^0x1021)&0xffff if c&0x8000 else (c<<1)&0xffff
    return c
def key64():
    return random.choice([1,0xffffffffffffffff,0x8000000000000000,0x0100000000000000,random.getrandbits(64),random.getrandbits(64),random.getrandbits(32)]) or 1
def u32(): return random.choice([0,1,0xffffffff,0x80000000,86399999,random.getrandbits(32)])
def lat_(): return random.choice([0.0,90.0,-90.0,360.0,89.9999999,random.uniform(-100,100),random.uniform(-90,90),random.randint(-90000000,90000000)/1e6])
def lon_(): return random.choice([0.0,180.0,-180.0,-179.9999999,179.9999999,random.uniform(-400,400),random.uniform(-180,180),random.randint(-180000000,180000000)/1e6])
def track(): return random.choice([0.0,359.9999,-0.5,360.0,720.5,-720.5,random.uniform(-720,720)])
def spd(): return random.choice([0.0,4095.0,4095.9375,random.uniform(0,4095),random.randint(0,65535)/16.0])
def alt(): return random.choice([0,-1,32767,32768,-32768,65535,random.randint(-70000,70000)])
def altf(): return random.choice([0.0,32767.9,-32768.9,random.uniform(-40000,70000),random.uniform(-500,6000)])
def vario(): return random.choice([0.0,127.99,-128.0,-0.001,random.uniform(-250,250),random.uniform(-6,6)])
def enl(): return random.choice([0,65535,65536,70000,random.randint(0,1000)])
def ang_bytes(): return struct.pack('>ii',random.randint(-90000000,90000000),random.randint(-180000000,180000000)).hex()

def seal(pkt,length=None):
    """pkt: bytearray mit crc=0; length: CRC ueber die ersten length Byte"""
    n=len(pkt) if length is None else length
    c=crc16(bytes(pkt[:n]))
    pkt[4:6]=struct.pack('>H',c)
    return pkt
def hdr(ty,k=None):
    return bytearray(struct.pack('>IHHQ',0x5df4b67b,0,ty,key64() if k is None else k))
def bad(pkt):
    if random.random()<0.08: pkt[4]^=random.randint(1,255)
    return pkt
def geo(): return struct.pack('>ii',random.randint(-90000000,90000000),random.randint(-180000000,180000000))
def traffic(): return struct.pack('>II',random.getrandbits(32),random.getrandbits(32))+geo()+struct.pack('>hHI',random.randint(-32768,32767),0,0)
def u8s(n): return bytes(random.getrandbits(8) for _ in range(n))
def name_bytes():
    c=random.randint(0,6)
    if c==0: return b""
    if c==1: return "Müller äöü".encode()[:random.randint(0,12)]
    if c==2: return bytes(random.choice([0x41,0x42,0x00,0x7f]) for _ in range(random.randint(1,10)))
    if c==3: return bytes([0xc3,0xa4,0xff,0x41])
    if c==4: return bytes([0xe2,0x82])
    if c==5: return "Pilot Ünal".encode()
    return bytes(random.getrandbits(8) for _ in range(random.randint(1,20)))

def op_client():
    ty=random.choice([2,2,5,5,5,5,7,7,7,7,10,10,10,13,13,13,13])
    if random.random()<0.12: ty=random.choice([1,3,4,6,8,9,11,12,0,14,255])
    p=hdr(ty)
    if ty==2:
        p+=struct.pack('>HHI',random.getrandbits(16),0,random.choice([0,1]))
        if random.random()<0.2: p=p[:random.randint(16,23)]
    elif ty in (5,10,13):
        n=random.choice([0,1,2,3,5,255,random.randint(0,6)]) if ty!=5 else random.choice([0,1,2,3,random.randint(0,6)])
        if n>20 and random.random()<0.5: n=3
        body=b"".join((traffic() if ty==5 else (struct.pack('>II',random.getrandbits(32),0)+geo()+geo()+struct.pack('>hhHh',random.randint(-32768,32767),random.randint(-32768,32767),random.getrandbits(16),0))) for _ in range(min(n,8)))
        n=min(n,8) if random.random()<0.9 else n
        p+=struct.pack('>HBBI',0,0,n,0)+body
        r=random.random()
        if r<0.1: p=p[:random.randint(16,max(16,len(p)-1))]
        elif r<0.17: p+=u8s(random.randint(1,30))
    elif ty==7:
        nm=name_bytes(); ln=len(nm) if random.random()<0.85 else random.choice([0,len(nm)+1,max(0,len(nm)-1),255])
        p+=struct.pack('>IIIB3sII',random.getrandbits(32),random.choice([0,1]),random.getrandbits(32),ln,b'\0\0\0',0,0)+nm
        if random.random()<0.05: p=p[:random.randint(16,39)]
    else:
        p+=u8s(random.choice([0,8,16,32]))
    bad(seal(p))
    return "client "+bytes(p).hex()
def datagram():
    r=random.random()
    if r<0.85:
        return op_client().split()[1]
    return random.choice(["-","00","ffff0000","5900","0102030405060708090a0b0c0d0e0f1011121314151617"])
def bulk(ty,n=8):
    """gueltiges, CRC-richtiges Wellen-/Thermik-Antwortpaket mit 8 Eintraegen (ty 10 oder 13)"""
    body=b"".join(struct.pack('>II',random.getrandbits(32),0)+geo()+geo()+struct.pack('>hhHh',random.randint(-32768,32767),random.randint(-32768,32767),random.getrandbits(16),0) for _ in range(n))
    p=hdr(ty)+struct.pack('>HBBI',0,0,n,0)+body
    return bytes(seal(p)).hex()
def named(uid):
    nm=random.choice([b"Pilot",b"M\xc3\xbcller",b"x"])
    u=bytes(seal(hdr(7)+struct.pack('>IIIB3sII',uid,0,0,len(nm),b'\0\0\0',0,0)+nm)).hex()
    t=bytes(seal(hdr(5)+struct.pack('>HBBI',0,0,1,0)+struct.pack('>II',uid,random.getrandbits(32))+geo()+struct.pack('>hHI',random.randint(-32768,32767),0,0))).hex()
    return u,t

def sset(interval=None,lt=None):
    """Einstellungen mit gesetzten Schluesseln (force); interval = SkyLines-Sendeintervall"""
    o=settings(True)
    if interval is not None: o[5]=str(interval)
    return o
def tickx(t,mask=255,tm=None,ct=0.0,ca=0.0,cte=0.0,et=0.0,ea=0.0,ete=0.0):
    """Tick mit festen Zeitfeldern (Zeit = Uhr = t) und steuerbaren Thermikdaten"""
    tm=t if tm is None else tm
    ts=int(random.randint(0,23)),random.randint(0,59),random.randint(0,59)
    return ["T",str(int(t*1e9)),"0","0","0",h(t),h(tm),"2026","5","17",str(ts[0]),str(ts[1]),str(ts[2]),"%x"%mask,
            h(45.5),h(8.25),h(90),h(27.5),h(1000),h(1020),h(1010),h(ct),h(ca),h(cte),h(et),h(ea),h(ete),
            h(45.25),h(8.5),h(45.75),h(8.75)]
def line(ops): return " ; ".join(" ".join(o) for o in ops)
def sc_cloud_interval():
    ops=[sset(random.choice([1,5,60]))]
    ops+= [["R","0"],["R","1"],["N","2"]]
    t=1000.0
    for _ in range(14):
        t+=random.choice([0.5,1,29.5,30,59,59.5,59.75,59.999,60,60.001,60.25,61,120])
        ops.append(tickx(t))
    ops.append(["D"]); return line(ops)
def sc_pro_tick():
    ops=[sset(1)]+[["R","0"],["R","1"],["N","1"]]
    t=1000.0
    for _ in range(random.choice([7,8,9,10,16,17,18,24,25,26])):
        t+=random.choice([26,30,40]); ops.append(tickx(t))
    ops.append(["N",random.choice(["2","0","3"])])
    for _ in range(4):
        t+=30; ops.append(tickx(t))
    ops.append(["D"]); return line(ops)
def sc_thermal():
    ops=[sset(random.choice([1,5]))]+[["R","0"],["R","1"],["N","2"]]
    t=1000.0; cs=100.0
    for _ in range(14):
        dur=random.choice([29.0,29.5,29.75,29.999,30.0,30.001,30.25,31.0,60.0])
        g=random.choice([99.0,99.5,99.999,100.0,100.001,100.5,101.0,400.0])
        gt=random.choice([99.0,99.999,100.0,100.001,101.0,400.0,g])
        cs+=random.choice([40.0,100.0,200.0]); ce=cs+dur
        t=max(t+random.choice([1,5,30]),ce+random.choice([0,1,5]))
        ops.append(tickx(t,mask=random.choice([255,255,255,255|256]),ct=cs,ca=500.0,cte=450.0,et=ce,ea=500.0+g,ete=450.0+gt))
    ops.append(["D"]); return line(ops)
def sc_wave_grenze():
    ops=[sset()]+[["R","0"]]
    for ty in (10,13):
        for n in [8]*8+[1,1,3,5,8,1,2,7,1]:
            ops.append(["E",bulk(ty,n)]); ops.append(["D"])
    return line(ops)
lines=[]
for i in range(N):
    if i%40 in (3,23): lines.append(random.choice([sc_cloud_interval,sc_pro_tick])()); continue
    if i%40 in (11,31): lines.append(random.choice([sc_thermal,sc_thermal,sc_wave_grenze])()); continue
    if i%40==19:
        # Verkehr eines schon bekannten Piloten + erneutes SetSettings bei offenen Clients
        ops=[settings(True)]; uid=random.getrandbits(32); u,t=named(uid)
        ops.append(["E",t]); ops.append(["E",u]); ops.append(["E",t]); ops.append(settings(True))
        ops.append(["Z","0"]); ops.append(["R","1"]); ops.append(["R","0"]); ops.append(settings(True))
        tt=1000.0
        for _ in range(3):
            tt+=5; ops.append(tick(tt))
        ops.append(["D"])
        lines.append(" ; ".join(" ".join(o) for o in ops)); continue
    if i%40==7:
        ops=[settings()]
        t=1000.0
        for _ in range(12):
            ops.append(["E",bulk(random.choice([10,13]))]); ops.append(["E",bulk(10)]); ops.append(["E",bulk(13)])
            t+=1; ops.append(tick(t))
        ops.append(["D"])
        lines.append(" ; ".join(" ".join(o) for o in ops)); continue
    ops=[]; pingable=[]
    if random.random()<0.9: ops.append(settings())
    t=random.choice([1000.0,5000.5,86000.0,1e5])
    nticks=random.randint(1,12)
    for i in range(nticks):
        if random.random()<0.4: ops.append(["N",str(random.randint(0,3))])
        if random.random()<0.3: ops.append(["B",str(random.randint(0,1))])
        for _ in range(random.randint(0,2)):
            if random.random()<0.6: ops.append(["Q","%x"%random.getrandbits(32)])
            if random.random()<0.7: ops.append(["W",hx(body())])
        if random.random()<0.3: ops.append([random.choice(["R","Z"]),str(random.randint(0,1))])
        if 0 in pingable and random.random()<0.3: ops.append(["E",datagram()])   # Empfang nur mit gesetztem Schluessel (Client.cpp: assert(key != 0))
        if pingable and random.random()<0.2: ops.append(["P",str(random.choice(pingable)),str(random.choice([0,1,65535,random.randint(0,65535)]))])
        t+=random.choice([1,1,5,10,30,61,120,3700])
        ops.append(tick(t))
        if random.random()<0.25: ops.append(["D"])
    ops.append(["D"])
    lines.append(" ; ".join(" ".join(o) for o in ops))
print("\n".join(lines))
