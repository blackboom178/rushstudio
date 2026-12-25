"""Lists string literals with "rustudio" in them (Rust sources), without comments or code."""
import re,sys,os
root=sys.argv[1]; pat=re.compile(r'rustudio',re.I)
def lits(s):
    i=0;n=len(s);line=1
    while i<n:
        c=s[i]
        if c=='\n': line+=1;i+=1;continue
        if s.startswith('//',i):
            j=s.find('\n',i); i=n if j<0 else j; continue
        if s.startswith('/*',i):
            d=1;j=i+2
            while j<n and d:
                if s.startswith('/*',j): d+=1;j+=2
                elif s.startswith('*/',j): d-=1;j+=2
                else:
                    if s[j]=='\n': line+=1
                    j+=1
            i=j;continue
        m=re.match(r'b?r(#*)"',s[i:i+12])
        if m and (i==0 or not (s[i-1].isalnum() or s[i-1]=='_')):
            end='"'+m.group(1); st=i+m.end(); j=s.find(end,st); 
            if j<0: j=n
            yield line,s[st:j]; line+=s.count('\n',i,j); i=j+len(end); continue
        if c=='"':
            j=i+1
            while j<n and s[j]!='"':
                j+=2 if s[j]=='\\' else 1
            yield line,s[i+1:j]; line+=s.count('\n',i,j); i=j+1; continue
        if c=="'":
            m=re.match(r"'(\\.[^']*|[^\\'])'",s[i:i+14])
            if m: i+=m.end(); continue
        i+=1
for d,ds,fs in os.walk(root):
    ds[:]=[x for x in ds if x not in('target','.git','vendor','node_modules')]
    for f in sorted(fs):
        if not f.endswith('.rs'): continue
        p=os.path.join(d,f); s=open(p,encoding='utf8').read()
        # tests at the end of the file
        t=[m.start() for m in re.finditer(r'\n#\[cfg\(test\)\]\s*\nmod ',s)]
        cut=s.count('\n',0,t[0])+1 if t else 10**9
        for ln,l in lits(s):
            if pat.search(l):
                print(('T ' if ln>cut or '/tests' in p else '  ')+os.path.relpath(p,root)+f':{ln}: '+' '.join(l.split())[:230])
