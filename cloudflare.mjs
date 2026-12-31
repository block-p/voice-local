// Build the Cloudflare Pages bundle. Pages limits each static asset to 25 MiB,
// so language packs over the limit are split into precompressed Brotli parts.
// The browser reassembles them through the normal /packs/<name> download flow.
import {brotliCompressSync,brotliDecompressSync,constants} from 'node:zlib';
import {cpSync,existsSync,mkdirSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from 'node:fs';
import {join,relative} from 'node:path';

export const PUBLIC = 'public';
export const OUT = 'target/cloudflare';
// Cloudflare serves /index.html as a 308 redirect to "/", so a "/index.html"
// rule in _headers never matches the real "/" request. Its edge compressor then
// Brotli-compresses the file a second time and the browser shows binary noise.
// Ship plain HTML at "/" and let Cloudflare compress it once.
const PRECOMPRESS = [
  'styles.css','sw.js',
  'rune/app.js','rune/app_bg.wasm',
  'formatter/formatter.js','formatter/formatter_bg.wasm',
  'runtime/tinyasr.wasm','runtime/tinyasr-relaxed.wasm',
];
const BROTLI = {params:{[constants.BROTLI_PARAM_QUALITY]:11,[constants.BROTLI_PARAM_LGWIN]:24}};

function brotliFor(rel){
  const src=join(PUBLIC,rel), bytes=readFileSync(src);
  const cached=join('target/encoded',rel+'.br');
  if(existsSync(cached) && statSync(cached).mtimeMs>=statSync(src).mtimeMs){
    const br=readFileSync(cached);
    if(brotliDecompressSync(br).equals(bytes))return br;
  }
  return brotliCompressSync(bytes,BROTLI);
}

export function buildCloudflare(out=OUT){
  rmSync(out,{recursive:true,force:true});
  mkdirSync(out,{recursive:true});
  const sizes=JSON.parse(readFileSync(PUBLIC+'/packs/sizes.json','utf8'));
  const maxPart=20*1024*1024, maxFile=25*1024*1024;
  const split=new Set(Object.entries(sizes)
    .filter(([file])=>{
      const src=join(PUBLIC,'packs',file);
      return existsSync(src) && statSync(src).size>maxFile;
    })
    .map(([file])=>file));
  cpSync(PUBLIC,out,{recursive:true,filter:src=>{
    const rel=relative(PUBLIC,src).replaceAll('\\','/');
    if(rel==='CNAME' || rel==='.nojekyll')return false;
    if(rel.startsWith('packs/') && split.has(rel.slice(6)))return false;
    return true;
  }});
  const headers=[];
  // Pages re-compresses WASM with a much weaker setting; ship our q11 Brotli
  // files and let Pages decode them for clients that don't accept br.
  for(const rel of PRECOMPRESS){
    const br=brotliFor(rel);
    writeFileSync(join(out,rel),br);
    headers.push(`/${rel}`,`  Content-Encoding: br`);
  }
  writeFileSync(join(out,'404.html'),'<!doctype html>\n<meta charset="utf-8">\n<title>Not found</title>\n<p>404 · <a href="/">Voice local</a></p>\n');
  for(const file of split){
    const raw=readFileSync(join(PUBLIC,'packs',file));
    const count=Math.ceil(raw.length/maxPart), parts=[];
    let wire=0;
    for(let i=0;i<count;i++){
      const start=Math.floor(i*raw.length/count), end=Math.floor((i+1)*raw.length/count);
      const part=raw.subarray(start,end);
      const br=brotliCompressSync(part,{params:{[constants.BROTLI_PARAM_QUALITY]:11,[constants.BROTLI_PARAM_LGWIN]:24}});
      if(br.length>maxFile)throw new Error(`${file} part ${i} exceeds 25 MiB`);
      const name=`${file}.p${i}`;
      writeFileSync(join(out,'packs',name),br);
      parts.push(name);
      wire+=br.length;
      console.log(`${file} part ${i}`,part.length,'->',br.length);
    }
    sizes[file]={...sizes[file],br:wire,parts};
    for(const part of parts){
      headers.push(`/packs/${part}`,`  Content-Encoding: br`,`  Content-Type: application/octet-stream`,`  Cache-Control: public, max-age=31536000, immutable`);
    }
  }
  writeFileSync(join(out,'packs','sizes.json'),JSON.stringify(sizes));
  headers.push('/packs/sizes.json','  Cache-Control: no-cache');
  writeFileSync(join(out,'_headers'),headers.join('\n')+'\n');
  let largest=0, files=0;
  for(const dir of [out]){
    for(const entry of readdirSync(dir,{withFileTypes:true,recursive:true})){
      if(!entry.isFile())continue;
      files++;
      largest=Math.max(largest,statSync(join(entry.parentPath??entry.path,entry.name)).size);
    }
  }
  if(largest>maxFile)throw new Error(`Largest asset is ${largest} bytes, over the 25 MiB limit`);
  if(files>20000)throw new Error(`${files} assets, over the Pages 20,000 file limit`);
  console.log(`Cloudflare bundle: ${files} files, largest ${largest} bytes -> ${out}`);
  return {out,files,largest,split:[...split]};
}

if(import.meta.url===`file://${process.argv[1]}`)buildCloudflare();
