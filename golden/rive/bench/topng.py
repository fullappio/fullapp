import sys,zlib,struct,os
def png(path,w,h,data):
  raw=b''.join(b'\x00'+data[y*w*4:(y+1)*w*4] for y in range(h))
  def chunk(t,d): return struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d)&0xffffffff)
  open(path,'wb').write(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))
src,dst=sys.argv[1],sys.argv[2]
os.makedirs(dst,exist_ok=True)
for f in os.listdir(src):
  if f.endswith('.rgba'):
    n=f[:-5]; w,h=map(int,open(os.path.join(src,n+'.size')).read().split())
    png(os.path.join(dst,n+'.png'),w,h,open(os.path.join(src,f),'rb').read())
