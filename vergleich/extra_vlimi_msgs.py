import sys,re,collections,os
c=collections.Counter()
for l in sys.stdin:
    m=re.search(r'(?:^| )es([0-9a-f]*) ',l)
    if m:
        t=bytes.fromhex(m.group(1)).decode('latin1'); c[re.sub(re.escape(os.environ.get('VGL_TMP','/Volumes/Arbeit/bau/tmp'))+r'/\w+','W',t)]+=1
for k,v in sorted(c.items()): print(v,k)
