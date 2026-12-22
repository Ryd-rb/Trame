// Test IPC only. Production source and request parsing uses trame_wire::compact.
export function parse(text){
  if(text.startsWith('!u1\n')||text.startsWith('!u1\r\n')){
    const lines=text.replaceAll('\r\n','\n').split('\n');lines.shift();if(lines.at(-1)==='')lines.pop();
    return {format:'um.program/1',profile:'UM16',code:lines.map(l=>l.trim().split(/[ \t]+/).map((v,i)=>i?Number(v):v))};
  }
  if(!text.startsWith('!1 '))throw Error('compact header');let p=3;
  const ws=()=>{const start=p;while(/[ \t\r\n]/.test(text[p]??'!'))p++;return p>start;};
  function value(depth=0){
    if(depth>128)throw Error('depth');ws();const c=text[p++];
    if(c==='['||c==='('){const array=c==='[',end=array?']':')',out=array?[]:Object.create(null);ws();
      while(text[p]!==end){if(p>=text.length)throw Error('unterminated');const v=value(depth+1);
        if(array)out.push(v);else{if(typeof v!=='string'||Object.hasOwn(out,v)||!ws())throw Error('map key');out[v]=value(depth+1);}
        if(!ws()&&text[p]!==end)throw Error('separator');
      }p++;return out;
    }
    if(c==="'"){let out='';while(p<text.length){let ch=text[p++];if(ch==="'")return out;if(ch==='\\'){
      ch=text[p++];if(ch==='u'){if(text[p++]!=='{')throw Error('scalar');const start=p;while(text[p]!=='}'&&p<text.length)p++;const h=text.slice(start,p++);if(!/^[a-fA-F0-9]{1,6}$/.test(h))throw Error('scalar');const v=Number.parseInt(h,16);if(v>0x10ffff||v>=0xd800&&v<=0xdfff)throw Error('scalar');out+=String.fromCodePoint(v);}
      else{const esc={n:'\n',r:'\r',t:'\t',"'":"'",'\\':'\\'};if(!Object.hasOwn(esc,ch))throw Error('escape');out+=esc[ch];}
    }else{if(ch<' '||ch==='\x7f')throw Error('control');out+=ch;}}throw Error('quote');}
    let token=c;while(p<text.length&&!/[ \t\r\n\]\)]/.test(text[p]))token+=text[p++];
    if(token==='+')return true;if(token==='-')return false;if(token==='~')return null;
    if(/^(0|[1-9][0-9]*)$/.test(token)){const n=Number(token);if(!Number.isSafeInteger(n))throw Error('test IPC integer precision');return n;}
    if(!/^[A-Za-z_.$/@][A-Za-z0-9_.$/@:+-]*$/.test(token))throw Error('token');return token;
  }
  const out=value();ws();if(p!==text.length)throw Error('suffix');return out;
}
export function encode(v){
  function body(v){
    if(v===null)return '~';if(typeof v==='boolean')return v?'+':'-';
    if(typeof v==='number'){if(!Number.isSafeInteger(v)||v<0)throw Error('unsigned');return String(v);}
    if(typeof v==='string'){if(/^[A-Za-z_.$/@][A-Za-z0-9_.$/@:+-]*$/.test(v))return v;
      return "'"+[...v].map(c=>({'\\':'\\\\',"'":"\\'",'\n':'\\n','\t':'\\t','\r':'\\r'}[c]??(c<' '||c==='\x7f'?'\\u{'+c.codePointAt(0).toString(16)+'}':c))).join('')+"'";}
    if(Array.isArray(v))return '['+v.map(body).join(' ')+']';
    return '('+Object.keys(v).sort().map(k=>body(k)+' '+body(v[k])).join(' ')+')';
  }
  return '!1 '+body(v);
}
