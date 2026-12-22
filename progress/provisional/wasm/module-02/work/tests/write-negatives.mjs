import {parse,encode} from './compact.mjs';
import {readFile,writeFile} from 'node:fs/promises';
import {negatives} from './negative-fixtures.mjs';
const source=parse(await readFile(new URL('../fixtures/split.trc',import.meta.url),'utf8'));
await writeFile(new URL('./negative-vectors.trc',import.meta.url),encode({format:'trame.w1-negative-fixtures/1',authority:'development-only',base:'split.trc',fixtures:negatives(source),coverageFixtures:[{name:'impossible-arm',source:'!u1\nconst 1 1\nbr0 1 3\nret 0 0 0\nret 0 0 0\n',expected:'independent checker rejects globally dead zero outcome and unreachable return'},{name:'missing-binary-witness',sourceWitness:{input:2048,site:2,outcome:'nonzero'},binaryWitness:null,expected:'independent checker refuses to inherit source hit'}]}));
