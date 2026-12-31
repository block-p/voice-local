import {createHash} from 'node:crypto';
import {brotliCompressSync,constants,gzipSync} from 'node:zlib';
import {readFileSync,writeFileSync,mkdirSync,statSync,existsSync} from 'node:fs';
import {dirname} from 'node:path';
const files=['index.html','styles.css','sw.js','rune/app.js','rune/app_bg.wasm',
 'formatter/formatter.js','formatter/formatter_bg.wasm',
 'runtime/tinyasr.wasm','runtime/tinyasr-relaxed.wasm'];
// Keep the module and its WASM on the same release, even across cached reloads.
const hash=createHash('sha256');
for(const file of ['rune/app.js','rune/app_bg.wasm'])hash.update(readFileSync('public/'+file));
const release=hash.digest('hex').slice(0,12);
const styleRelease=createHash('sha256').update(readFileSync('public/styles.css')).digest('hex').slice(0,12);
const formatterRelease=createHash('sha256').update(readFileSync('public/formatter/formatter.js')).update(readFileSync('public/formatter/formatter_bg.wasm')).digest('hex').slice(0,12);
const runtimeHash=createHash('sha256');
for(const file of ['runtime/tinyasr.wasm','runtime/tinyasr-relaxed.wasm','runtime/models/silero_vad.onnx.gz','runtime/models/tinypar.tpar.gz','runtime/models/tinylid.bin.gz'])runtimeHash.update(readFileSync('public/'+file));
const assetRelease=runtimeHash.digest('hex').slice(0,12);
for(const file of ['public/index.html','public/sw.js']){
 const before=readFileSync(file,'utf8');
 let after=before
  .replace(/(rune\/app(?:_bg\.wasm|\.js)\?v=)[a-f0-9]+/g,(_,prefix)=>prefix+release)
  .replace(/(formatter\/formatter(?:_bg\.wasm|\.js)\?v=)[a-f0-9]+/g,(_,prefix)=>prefix+formatterRelease)
  .replace(/(styles\.css\?v=)[a-f0-9]+/g,(_,prefix)=>prefix+styleRelease)
  .replace(/voice-local-assets-v[a-f0-9]+/g,'voice-local-assets-v'+assetRelease);
 if(file.endsWith('sw.js')){
  const version=createHash('sha256').update('shell-v2').update(readFileSync('public/index.html')).update(readFileSync('public/styles.css')).digest('hex').slice(0,12);
  after=after.replace(/voice-local-shell-v[a-f0-9]+/,'voice-local-shell-v'+version);
 }
 if(before!==after)writeFileSync(file,after);
}
for(const path of files){
 const file='public/'+path, out='target/encoded/'+path;
 mkdirSync(dirname(out),{recursive:true});
 if(['.br','.gz'].every(ext=>existsSync(out+ext)&&statSync(out+ext).mtimeMs>statSync(file).mtimeMs))continue;
 const bytes=readFileSync(file);
 writeFileSync(out+'.gz',gzipSync(bytes,{level:9}));
 const br=brotliCompressSync(bytes,{params:{[constants.BROTLI_PARAM_QUALITY]:11,[constants.BROTLI_PARAM_LGWIN]:24}});
 writeFileSync(out+'.br',br);
 console.log(path,bytes.length,'->',br.length);
}
