"""Relevé pour src/codegen/const_names.rs (lot 4i) : constructeurs constants, membres statiques constants et énumérations
d'un SDK Flutter et de paquets. Usage : OUT=table.txt python3 scripts/const_names.py <dossiers lib, Flutter d'abord, puis
les paquets, puis sky_engine/lib/ui et sky_engine/lib/core>. Une classe déjà déclarée par un dossier précédent est ignorée."""
import os, re, sys, glob, collections

def strip(src):
    # retire commentaires et textes (remplacés par des espaces), garde les accolades du code
    out=[]; i=0; n=len(src)
    while i<n:
        c=src[i]
        if src.startswith('//',i):
            j=src.find('\n',i); j=n if j<0 else j; out.append(' '*(j-i)); i=j; continue
        if src.startswith('/*',i):
            j=src.find('*/',i+2); j=n if j<0 else j+2; out.append(re.sub(r'[^\n]',' ',src[i:j])); i=j; continue
        if c in '\'"':
            raw = i>0 and src[i-1]=='r'
            q = src[i:i+3] if src[i:i+3] in ("'''",'"""') else c
            j=i+len(q)
            while j<n and not src.startswith(q,j):
                if src[j]=='\\' and not raw: j+=2; continue
                j+=1
            j=min(n,j+len(q)); out.append('"'+re.sub(r'[^\n]',' ',src[i+1:j-1])+'"' if j-i>=2 else src[i:j]); i=j; continue
        out.append(c); i+=1
    return ''.join(out)

const_ctors=set(); other_ctors=set(); static_consts=set(); static_other=collections.Counter(); static_const_count=collections.Counter(); enums=set()
decl=re.compile(r'\b(?:(?:abstract|base|final|sealed|interface|mixin)\s+)*(class|enum|mixin|extension\s+type)\s+([A-Za-z_]\w*)')
def scan(path):
    src=strip(open(path,encoding='utf-8',errors='replace').read())
    # pile des déclarations : (nom, genre, profondeur)
    stack=[]; depth=0; i=0; pending=None
    for m in re.finditer(r'[{}]|' + decl.pattern, src):
        pass
    tokens=[(m.start(),m) for m in re.finditer(r'[{}]', src)]
    decls=[(m.start(),m) for m in decl.finditer(src)]
    # parcours ligne par ligne avec la profondeur
    pos=0; depth=0; stack=[]
    events=sorted([(p,'b',m) for p,m in tokens]+[(p,'d',m) for p,m in decls], key=lambda e:e[0])
    body_ranges=[]
    for p,kind,m in events:
        if kind=='d':
            if pending is None: pending=(m.group(2), m.group(1), depth)
        else:
            if m.group(0)=='{':
                depth+=1
                if pending and pending[2]==depth-1:
                    stack.append((pending[0],pending[1],depth,p)); pending=None
            else:
                if stack and stack[-1][2]==depth:
                    name,k,d,start=stack.pop(); body_ranges.append((name,k,start,p))
                depth-=1
    for name,k,start,end in body_ranges:
        if name.startswith('_') or name in earlier: continue
        here.add(name)
        body=src[start+1:end]
        # seulement le niveau 1 du corps
        lvl=[]; d=0
        for ch in body:
            if ch=='{': d+=1; lvl.append(' '); continue
            if ch=='}': d-=1; lvl.append(' '); continue
            lvl.append(ch if d==0 else ' ')
        top=''.join(lvl)
        if k=='enum':
            enums.add(name)
        for m in re.finditer(r'(?m)^[ \t]*(?:external\s+)?(const\s+)?(factory\s+)?(?:const\s+)?' + re.escape(name) + r'(\.[a-zA-Z]\w*)?\s*\(', top):
            full = name + (m.group(3) or '')
            if m.group(3) and m.group(3)[1:].startswith('_'): continue
            prev = top[:m.start()].rstrip()
            if prev and prev[-1] not in ';{})' and not m.group(1): continue
            if 'const' in m.group(0): const_ctors.add(full)
            else: other_ctors.add(full)
        for m in re.finditer(r'\bstatic\s+(const|final|[A-Za-z<>?, ]+)\b[^;=(]*?\b([a-zA-Z]\w*)\s*=(?!>)', top):
            if m.group(1)=='const': static_consts.add(name+'.'+m.group(2)); static_const_count[name]+=1
            else: static_other[name]+=1
        for m in re.finditer(r'\bstatic\s+const\b', top): pass

roots=sys.argv[1:]
earlier=set()
for r in roots:
    here=set()
    for path in glob.glob(r+'/**/*.dart', recursive=True):
        scan(path)
    earlier|=here
ctors=sorted(c for c in const_ctors if c not in other_ctors)
allconst=sorted(c for c,n in static_const_count.items() if n>=40 and static_other[c]==0)
statics=sorted(s for s in static_consts if s.split('.')[0] not in allconst)
print('CTORS', len(ctors)); print('STATICS', len(statics)); print('ENUMS', len(enums)); print('ALLCONST', allconst)
open(os.environ['OUT'],'w').write('\n'.join(['#ctors']+ctors+['#statics']+statics+['#enums']+sorted(enums)+['#allconst']+allconst)+'\n')
