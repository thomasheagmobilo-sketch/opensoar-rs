#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k7_lt24 (LiveTrack24: Session-ID, URLs, Antwort-Auswertung). Aufruf: gen_k7_lt24.py [anzahl]
import random, struct, sys
random.seed(7702); N=int(sys.argv[1]) if len(sys.argv)>1 else 2000
h=lambda x: struct.pack('>d',float(x)).hex()
hx=lambda b: b.hex() if b else "-"
def u32(): return random.choice([0,1,0xffffffff,0x80000000,0x00ffffff,0x01000000,random.getrandbits(32)])
def text(maxn=12):
    c=random.randint(0,7)
    if c==0: return b""
    if c==1: return "Müller äöü ß".encode()[:random.randint(1,14)]
    if c==2: return b"a b&c=d/e?f#g%h+i"
    if c==3: return bytes(random.choice(b"AZaz09-._~ !*'();:@&=+$,/?#[]%") for _ in range(random.randint(1,20)))
    if c==4: return bytes(random.randint(1,255) for _ in range(random.randint(1,10)))
    if c==5: return b"x"*random.choice([300,500,1000,1023,1024,1100,2100])
    if c==6: return b"\n\t\r \x7f\x80\xff"
    return bytes(random.choice(b"abcXYZ019") for _ in range(random.randint(1,12)))
def ne(): return text() or b"u"
def server():
    c=random.randint(0,5)
    if c==0: return b"www.livetrack24.com"
    if c==1: return b""
    if c==2: return "srvä.example.org".encode()
    if c==3: return b"h"*random.choice([254,255,256,300])
    if c==4: return text(30)
    return b"test.local:8080"
def lat(): return random.choice([1e308,-1e308,0.0,-0.0,90.0,-90.0,22.3,-0.0000004,0.0000005,0.0000015,0.1234565,random.uniform(-90,90),random.uniform(-90,90),random.uniform(-720,720)])
def lon(): return random.choice([1.7e308,-1e308,0.0,180.0,-180.0,40.2,-179.9999999,random.uniform(-180,180),random.uniform(-180,180),random.uniform(-720,720)])
def body():
    c=random.randint(0,9)
    if c<3: return b"OK"+bytes(random.choice(b"abc \n") for _ in range(random.randint(0,6)))
    if c==3: return b"NOK : "+text(20)
    if c==4: return b"NOK : "
    if c==5: return b"NOK :"
    if c==6: return b"nok : x"
    if c==7: return b""
    if c==8: return b"O"
    return text(15)
def ubody():
    c=random.randint(0,13)
    if c==0: return b"42"
    if c==1: return b"0"
    if c==2: return b"   17abc"
    if c==3: return b"-1"
    if c==4: return b"+5"
    if c==5: return b"4294967296"
    if c==6: return b"4294967295"
    if c==7: return b"18446744073709551615"
    if c==8: return b"18446744073709551616"
    if c==9: return b"99999999999999999999999"
    if c==10: return b"\t\n\v\f\r 8"
    if c==11: return b"12\x0034"
    if c==12: return random.choice([b"",b"abc",b" ",b"-",b"+x",b"0x10",b"\x0017"])
    return str(random.getrandbits(random.choice([8,16,31,32,33,63,64]))).encode()
def gen():
    r=random.random()
    if r<0.08: return f"sid {u32():x}"
    if r<0.15: return f"sidu {u32():x} {u32():x}"
    if r<0.3: return f"login {hx(server())} {hx(ne())} {hx(ne())} {hx(ubody())}"
    if r<0.5: return f"start {hx(server())} {u32():x} {hx(text())} {hx(text())} {random.choice([1,2,4,8,16,64,16385,17101,0,255])} {hx(text())} {hx(body())}"
    if r<0.85:
        ts=random.choice([0,1,999999,1000000,1241422845123456,-1,-999999,-1000001,random.randint(-10**15,10**16),random.randint(0,2*10**15)])
        return (f"pos {hx(server())} {u32():x} {random.choice([0,1,321,4294967295,random.getrandbits(32)])} {h(lat())} {h(lon())} "
                f"{random.choice([0,23,2147483647,2147483648,4294967295,random.getrandbits(32)])} {random.choice([0,40,2147483648,4294967295,random.randint(0,300)])} "
                f"{h(random.choice([0.0,160.0,359.9999,360.0,-0.5,-360.0,720.7,random.uniform(-720,720)]))} {ts} {hx(body())}")
    return f"end {hx(server())} {u32():x} {random.choice([0,453,4294967295,random.getrandbits(32)])} {hx(body())}"
for _ in range(N): print(gen())
