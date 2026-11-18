"""Writes Rive files (format 7.0) for test cases: objects as (typeKey, [(key, value)]) with typed values."""
import struct, zlib
def var(v):
    assert v>=0, v
    out=b''
    while True:
        b=v&0x7f; v>>=7
        if v: out+=bytes([b|0x80])
        else: return out+bytes([b])
class U(int): pass
class D(float): pass
class C(int): pass
class B(int): pass
class BY(bytes): pass
def enc(v):
    if isinstance(v,BY): return var(len(v))+bytes(v)
    if isinstance(v,str): b=v.encode(); return var(len(b))+b
    if isinstance(v,C): return struct.pack('<I',v)
    if isinstance(v,B): return bytes([1 if v else 0])
    if isinstance(v,float): return struct.pack('<f',v)
    if isinstance(v,int): return var(v)
    raise TypeError(v)
def riv(objects):
    out=b'RIVE'+var(7)+var(0)+var(1)+var(0)
    for kind,props in objects:
        out+=var(kind)
        for k,v in props: out+=var(k)+enc(v)
        out+=var(0)
    return out
def varbytes(ints): return BY(b''.join(var(i) for i in ints))
def png(w,h,f):
    raw=b''.join(b'\x00'+b''.join(bytes(f(x,y)) for x in range(w)) for y in range(h))
    def chunk(t,d): return struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d)&0xffffffff)
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b'')
def pattern(x,y):
    c=((x//8)+(y//8))%2
    return (min(255,x*4), min(255,y*5), 200 if c else 60, 255)
