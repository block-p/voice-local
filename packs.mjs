// Prepare the two Wi-Fi packs. Keep recognizer input byte-for-byte identical.
import {readFileSync,writeFileSync,existsSync,mkdirSync} from "node:fs";
import {gunzipSync,brotliCompressSync,brotliDecompressSync,constants} from "node:zlib";
import {execFileSync} from "node:child_process";
mkdirSync("public/packs",{recursive:true});
mkdirSync("target/encoded/packs",{recursive:true});
const sizes={};
for (const file of ["en-ru-uk.tzf","fa.tzf"]) {
  const src="target/"+file;
  if(!existsSync(src+".gz")){
    const url="https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/"+file+".gz";
    execFileSync("curl",["-fsSL","--retry","2","-o",src+".gz",url]);
  }
  const gzip=readFileSync(src+".gz"), raw=gunzipSync(gzip);
  if(raw.toString("ascii",0,3)!=="TZF")throw Error("Unexpected pack format");
  const dest="target/encoded/packs/"+file;
  let br=existsSync(src+".br") ? readFileSync(src+".br") : null;
  if(!br || !brotliDecompressSync(br).equals(raw)){
    br=brotliCompressSync(raw,{params:{[constants.BROTLI_PARAM_QUALITY]:11,[constants.BROTLI_PARAM_LGWIN]:24}});
  }
  writeFileSync("public/packs/"+file,raw);
  writeFileSync(dest+".gz",gzip);
  writeFileSync(dest+".br",br);
  sizes[file]={decoded:raw.length,br:br.length,gzip:gzip.length};
  console.log(file,sizes[file]);
}
writeFileSync("public/packs/sizes.json",JSON.stringify(sizes));
