// Browser-native decompression for the speech, paragraph and language detectors.
import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {gunzipSync,brotliCompressSync,constants} from "node:zlib";
const dir="runtime/models/";
mkdirSync("target/encoded/"+dir,{recursive:true});
for(const name of ["silero_vad.onnx","tinypar.tpar","tinylid.bin"]){
 const file=dir+name;
 const gz=readFileSync("public/"+file+".gz"), bytes=gunzipSync(gz);
 const compressed=brotliCompressSync(bytes,{params:{[constants.BROTLI_PARAM_QUALITY]:11}});
 writeFileSync("public/"+file,bytes);
 writeFileSync("target/encoded/"+file+".br",compressed);
 writeFileSync("target/encoded/"+file+".gz",gz);
 console.log(name,gz.length,compressed.length);
}
