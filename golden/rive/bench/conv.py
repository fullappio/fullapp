import sys
out=[]
for l in open(sys.argv[1]).read().split('\n'):
    if not l.strip() or l.startswith('#'): continue
    f=l.split('|')
    if len(f)>9:
        ms=round(float(f[9])*1000); step=int(f[10]) if len(f)>10 else 16
        last=ms-step*((ms-1)//step) if ms>0 else 0
        f=f[:9]+['%.3f'%((ms-last)/1000),'%.3f'%(ms/1000),'%d'%step]
    out.append('|'.join(f))
open(sys.argv[2],'w').write('\n'.join(out)+'\n')
