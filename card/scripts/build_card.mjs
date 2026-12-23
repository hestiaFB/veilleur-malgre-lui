import {build} from 'esbuild';
import {readFileSync,writeFileSync} from 'node:fs';
import {gzipSync,constants} from 'node:zlib';
import {haCardBuild} from './ha-card-build.mjs';
// Built straight into the integration, which serves the card on every dashboard.
const card='../custom_components/hestia_keeper/frontend/hestia-keeper-card.js';
const {version}=JSON.parse(readFileSync('package.json','utf8'));
await build({entryPoints:['src/card.js'],bundle:true,...haCardBuild,target:'es2022',minify:true,outfile:card,legalComments:'none',define:{VERSION:JSON.stringify(version)}});
writeFileSync(card+'.gz',gzipSync(readFileSync(card),{level:constants.Z_BEST_COMPRESSION}));
