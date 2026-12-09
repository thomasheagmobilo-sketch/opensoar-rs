#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k7_skylines (Paketbau, Export/Import, Key, Queue, Client-/Server-Empfang). Aufruf: gen_k7_skylines.py [anzahl]
import random, struct, sys
random.seed(7701); N=int(sys.argv[1]) if len(sys.argv)>1 else 2000
h=lambda x: struct.pack('>d',float(x)).hex()
def crc16(data):
    c=0
    for b in data:
        c^=b<<8
        for _ in range(8):
            c=((c<<1)^0x1021)&0xffff if c&0x8000 else (c<<1)&0xffff
    return c
def key():
    return random.choice([1,0xffffffffffffffff,0x8000000000000000,0x0100000000000000,random.getrandbits(64),random.getrandbits(64),random.getrandbits(32)]) or 1
def u32(): return random.choice([0,1,0xffffffff,0x80000000,86399999,random.getrandbits(32)])
def lat(): return random.choice([0.0,90.0,-90.0,360.0,89.9999999,random.uniform(-100,100),random.uniform(-90,90),random.randint(-90000000,90000000)/1e6])
def lon(): return random.choice([0.0,180.0,-180.0,-179.9999999,179.9999999,random.uniform(-400,400),random.uniform(-180,180),random.randint(-180000000,180000000)/1e6])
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
    return bytearray(struct.pack('>IHHQ',0x5df4b67b,0,ty,key() if k is None else k))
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
def op_server():
    ty=random.choice([1,1,3,3,3,4,6,8,8,8,9,11,11,11,12])
    if random.random()<0.1: ty=random.choice([2,5,7,10,13,0,99])
    p=hdr(ty)
    length=None
    if ty==1: p+=struct.pack('>HHI',random.getrandbits(16),0,0); p=p[:random.choice([24,24,24,random.randint(16,23)])]
    elif ty==3:
        fl=random.choice([0,1,0x10,0x11,0x7f,random.getrandbits(32)])
        p+=struct.pack('>II',fl,u32())+geo()+struct.pack('>IHHHhhH',0,random.getrandbits(16),random.getrandbits(16),random.getrandbits(16),random.randint(-32768,32767),random.randint(-32768,32767),random.getrandbits(16))
        if random.random()<0.1: p=p[:random.randint(16,47)]
    elif ty==4: p+=struct.pack('>II',random.choice([0,1,2,4,5,7]),0); p=p[:random.choice([24,24,24,random.randint(16,23)])]
    elif ty==6: p+=struct.pack('>II',u32(),0); p=p[:random.choice([24,24,24,random.randint(16,23)])]
    elif ty in (8,11):
        p+=struct.pack('>II',u32(),0)+geo()+geo()+struct.pack('>hhHh',random.randint(-32768,32767),random.randint(-32768,32767),random.getrandbits(16),0)
        r=random.random()
        if r<0.35: length=random.randint(16,47)
        elif r<0.45: p=p[:random.randint(16,31)]
    elif ty in (9,12): p+=u8s(random.choice([0,8,16,20]))
    else: p+=u8s(random.choice([0,8,16]))
    full=bytes(p)
    if length is not None:
        # CRC nur ueber die ersten `length` Byte; dahinter stehen Nutzdaten im Puffer
        q=bytearray(full); seal(q,length)
        if random.random()<0.08: q[5]^=1
        return f"server {length} "+bytes(q).hex()
    q=bytearray(full); seal(q)
    if random.random()<0.08: q[4]^=random.randint(1,255)
    if random.random()<0.1: q+=u8s(random.randint(1,12)); q2=bytearray(q); q2[4:6]=b'\0\0'; q[4:6]=struct.pack('>H',crc16(bytes(q2[:len(q2)]))); 
    if random.random()<0.04: q=q[:random.randint(1,15)]   # kuerzer als der Kopf (Server.cpp: length < sizeof(Header))
    return f"server {len(q)} "+bytes(q).hex()
def op_queue():
    t=[]; cur=random.choice([0,1000,86399000,4294950000,4294960000,random.getrandbits(32)]); L=random.choice([5,10,40,300,700])
    for _ in range(random.randint(1,L)):
        r=random.random()
        if r<0.45: cur=(cur+random.choice([1,100,24999,25000,25001,30000,60000]))
        elif r<0.55: cur=(cur-random.choice([1,25000,100000]))
        elif r<0.6: cur=random.getrandbits(32)
        cur&=0xffffffff
        t.append(f"P{cur:x}")
        r=random.random()
        if r<0.15: t.append("E")
        elif r<0.3: t.append("O")
    if random.random()<0.5: t.extend(["O"]*random.randint(1,300))
    t.append("E")
    return "queue "+" ".join(t)
def gen():
    r=random.random()
    if r<0.05: return f"ping {key():x} {random.getrandbits(16)}"
    if r<0.08: return f"ack {key():x} {random.getrandbits(16)} {u32():x}"
    if r<0.2: return f"fix {key():x} {u32():x} {u32():x} {h(lat())} {h(lon())} {h(track())} {h(spd())} {h(spd())} {alt()} {h(vario())} {enl():x}"
    if r<0.3:
        tm=random.choice([0.0,86399.999,0.001,43200.5,random.uniform(0,86400),random.uniform(0,86400),4294967.0])
        return f"tofix {key():x} {random.getrandbits(10):x} {h(tm)} {h(lat())} {h(lon())} {h(track())} {h(spd())} {h(spd())} {h(altf())} {h(altf())} {h(vario())} {h(vario())} {h(vario())} {enl():x}"
    if r<0.36: return f"thermalsub {random.choice([key(),0]):x} {u32():x} {h(lat())} {h(lon())} {alt()} {h(lat())} {h(lon())} {alt()} {h(random.choice([0.0,0.001953125,0.5/256,1.5/256,2.5/256,-0.5/256,-1.5/256,random.uniform(-100,100),random.uniform(-3,10)]))}"
    if r<0.38: return f"thermalreq {key():x}"
    if r<0.41: return f"trafficreq {key():x} {random.randint(0,1)} {random.randint(0,1)} {random.randint(0,1)}"
    if r<0.44: return f"namereq {key():x} {u32():x}"
    if r<0.5: return f"export {h(lat())} {h(lon())}"
    if r<0.55: return "import "+ang_bytes() if random.random()<0.7 else "import "+struct.pack('>II',random.getrandbits(32),random.getrandbits(32)).hex()
    if r<0.6: return f"key {random.choice([0,1,0x7fffffff,random.getrandbits(31)]):x} {random.choice([0,0x7fffffff,random.getrandbits(31)]):x}"
    if r<0.65: return op_queue()
    if r<0.82: return op_client()
    return op_server()
for _ in range(N): print(gen())
