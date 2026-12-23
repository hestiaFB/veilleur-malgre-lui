// Every French text of the tab and every scene's title has its English and German words, and no word is left over.
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {build} from 'esbuild';

const read=path=>readFileSync(new URL(path,import.meta.url),'utf8');
const {outputFiles}=await build({entryPoints:[new URL('../words.ts',import.meta.url).pathname],format:'esm',write:false});
const {EN,DE}=await import('data:text/javascript;base64,'+Buffer.from(outputFiles[0].contents).toString('base64'));
const texts=new Set([...read('../panel.ts').matchAll(/\bt\('([^']+)'/g),...read('../../jeu/assets/scenes.ron').matchAll(/titre: "([^"]+)"/g)].map(m=>m[1]));

for(const [name,words] of [['English',EN],['German',DE]])test(name,()=>{
 assert.deepEqual([...texts].filter(x=>!words[x]),[]);
 assert.deepEqual(Object.keys(words).filter(x=>!texts.has(x)),[]);
});
