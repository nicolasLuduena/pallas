"""Random mutation testing of pkg/network2: one change, one test run, change undone.

usage: mutate.py SEED START COUNT COPY
COPY is a throwaway copy of `blood/`; the repository's `test_data/` must lie next to it.
Killed mutants count only if the clean baseline passes, which is checked first.
Run it under `ulimit -v 8000000`: some mutants allocate without end.
"""
import re,glob,random,subprocess,sys,os
os.chdir(sys.argv[4])
seed,start,count=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3])
ops=[(r' < ',' <= '),(r' <= ',' < '),(r' > ',' >= '),(r' >= ',' > '),(r' == ',' != '),(r' != ',' == '),(r' && ',' || '),(r' \|\| ',' && '),
 (r' \+ 1\b',' + 0'),(r' - 1\b',' - 0'),(r' \+= ',' -= '),(r'\bif !','if '),(r'\bwhile !','while '),(r': true\b',': false'),(r': false\b',': true'),(r' = true\b',' = false'),(r' = false\b',' = true'),
 (r' is \.None\b',' is .Some(_)'),(r' \+ ',' - '),(r' - ',' + '),(r'\bcontinue$','break'),(r'\bbreak$','continue')]
stmt=re.compile(r'^\s+(?!let|if|while|for|match|return|fail|pub|priv|defer|else|\.|//|\})[a-z_][\w.]*(\(.*\)\??| (=|\+=|-=) .*[^{(\[,])$')
muts=[]
for f in sorted(glob.glob('pkg/network2/**/*.blood',recursive=True)):
    if f.endswith('_tests.blood') or f.endswith('package.blood'): continue
    for i,l in enumerate(open(f).read().split('\n')):
        code=l.split('//')[0].rstrip()
        if not code.strip(): continue
        for a,b in ops:
            for m in re.finditer(a,code): muts.append((f,i,code[:m.start()]+b+code[m.end():]))
        if stmt.match(code): muts.append((f,i,''))
        if re.match(r'^\s+if .*\{ ?(return|fail|continue)\b.*\}$',code): muts.append((f,i,''))
        if re.match(r'^\s+fail\b',code): pass
random.Random(seed).shuffle(muts)
b=subprocess.run(['blood','test','pkg/network2'],capture_output=True,text=True); assert 'failed=0 skipped=0 refused=0' in b.stdout+b.stderr, 'baseline'
print('total',len(muts),flush=True)
for n,(f,i,new) in enumerate(muts[start:start+count],start):
    src=open(f).read(); L=src.split('\n'); old=L[i]; L[i]=new
    open(f,'w').write('\n'.join(L))
    try:
        try: r=subprocess.run(['nice','blood','test','pkg/network2','--timeout','60'],capture_output=True,text=True,timeout=400); out=r.stdout+r.stderr
        except subprocess.TimeoutExpired: out='TIMEOUT'
        s=re.findall(r'listed=.*',out); s=s[-1] if s else out[-200:].replace('\n',' ')
        k='REFUSED' if 'refused=0' not in s and 'TIMEOUT' not in s else 'SURVIVED' if 'failed=0' in s and r.returncode==0 else 'killed'
        print(f'{n} {k} {f[13:]}:{i+1} | {old.strip()[:150]} => {new.strip()[:150]}',flush=True)
    finally: open(f,'w').write(src)
print('done',flush=True)
