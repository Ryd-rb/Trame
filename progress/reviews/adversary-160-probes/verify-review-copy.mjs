import {createHash} from 'node:crypto';
import {readFileSync,readdirSync,lstatSync} from 'node:fs';
import {join,relative} from 'node:path';
const root=process.cwd();
const expected=new Map();
function digestTree(path){const rows=[]; function walk(dir){for(const name of readdirSync(dir).sort()){const p=join(dir,name),s=lstatSync(p);if(s.isDirectory())walk(p);else{if(!s.isFile())throw Error('non-file '+p);rows.push([relative(path,p).replaceAll('\\','/'),createHash('sha256').update(readFileSync(p)).digest('hex')]);}}}walk(path);return createHash('sha256').update(JSON.stringify(rows)).digest('hex');}
const parent=join(root,'../..');
for(const name of readdirSync(join(root,'implementation')).sort()){
 const local=digestTree(join(root,'implementation',name));
 const original=digestTree(join(parent,'implementation',name));
 if(local!==original)throw Error('changed source '+name);
 console.log(name+' '+local);
}
const actual=digestTree(join(root,'implementation/adversary'));
if(actual!=='efd20ea8031fc9dfeeabc9f983e641fb8ae12cd17dd3e96f5ce0acc2e9ad6980')throw Error('submission drift');
