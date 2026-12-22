import json, pathlib, re, hashlib
root=pathlib.Path('.')
def compact(s):
 if s.startswith('!u1\n'):
  return dict(format='um.program/1',profile='UM16',code=[[w if i==0 else int(w) for i,w in enumerate(line.split())] for line in s[4:].splitlines()])
 header=s[:4]; assert header in ('!1 ','!s1 ','!w1 ') or s.startswith('!1 ')
 i=3 if s.startswith('!1 ') else 4
 def space():
  nonlocal i
  while i<len(s) and s[i] in ' \t\r\n': i+=1
 def val():
  nonlocal i
  space(); c=s[i]; i+=1
  if c in '([':
   end=')' if c=='(' else ']'; out={} if c=='(' else []
   space()
   while s[i]!=end:
    a=val()
    if c=='(': assert isinstance(a,str) and a not in out; out[a]=val()
    else: out.append(a)
    space()
   i+=1; return out
  if c=="'":
   out=''
   while s[i]!="'":
    ch=s[i]; i+=1
    if ch=='\\':
     ch=s[i]; i+=1
     if ch=='u':
      assert s[i]=='{'; j=s.index('}',i); ch=chr(int(s[i+1:j],16)); i=j+1
     else: ch={'n':'\n','r':'\r','t':'\t',"'":"'",'\\':'\\'}[ch]
    out+=ch
   i+=1; return out
  start=i-1
  while i<len(s) and s[i] not in ' \t\r\n)]': i+=1
  tok=s[start:i]
  if tok=='+': return True
  if tok=='-': return False
  if tok=='~': return None
  return int(tok) if re.fullmatch('[0-9]+',tok) else tok
 out=val(); space(); assert i==len(s)
 if header=='!s1 ': out.update(format='trame.systems/1',profile='UM-S')
 if header=='!w1 ': out.update(format='trame.web-app/1',profile='web-app/1')
 return out
vectors=root/'implementation/wire/vectors'
roles={p.stem:p for p in vectors.iterdir()}
for role in ('source','preopt','postopt','target'): roles[role]=roles['split']
def rebind(v):
 if isinstance(v,dict):
  if set(v)=={'name','bytes','sha256'} and v['name'] in roles:
   b=roles[v['name']].read_bytes(); return dict(name=v['name'],bytes=len(b),sha256=hashlib.sha256(b).hexdigest())
  return {k:rebind(x) for k,x in v.items()}
 if isinstance(v,list): return [rebind(x) for x in v]
 return v
sources={}
for name in ['objective','contract','expected','replay']: sources[name]=root/f'design/examples/split/{name}.json'
for name in ['split','put']: sources[name]=root/f'design/examples/{"split" if name=="split" else "systems"}/{name}.trame'
for name in ['isa','mutations']: sources[name]=root/f'design/fixtures/{name}.json'
for p in (root/'design/examples/exchange').glob('*.json'): sources.setdefault(p.stem,p)
for p in vectors.iterdir():
 expected=rebind(json.loads(sources[p.stem].read_text(encoding='utf-8')))
 actual=compact(p.read_text(encoding='utf-8'))
 assert actual==expected, p
 print('equivalent with exact compact reference rebinding:',p.name)
assert compact((root/'implementation/wire/um1.schema.trc').read_text(encoding='utf-8'))==json.loads((root/'design/interfaces/um1.schema.json').read_text(encoding='utf-8'))
print('schema: exact structural equivalence')
