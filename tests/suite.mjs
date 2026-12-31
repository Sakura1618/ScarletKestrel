// Run independent guests so that one fixture cannot retain another's globals.
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";

const options=process.argv.slice(2);
const history=options.includes("--history");
const files=options.filter(v=>v!=="--history");
assert(files.length<=1,"optional module path and --history");
const modulePath=files[0]??"lab/Bots/ScarletKestrel.wasm";
const id=createHash("sha256").update(readFileSync(modulePath)).digest("hex");
function exercise(name,guest){
  const args=["tests/"+name+".mjs",...(guest?[guest]:[])];
  const result=spawnSync(process.execPath,args,{encoding:"utf8",windowsHide:true});
  if(result.error)throw result.error;
  if(result.status!==0){
    console.error(result.stdout,result.stderr);
    throw new Error("Failed "+name);
  }
  const info=result.stdout.trim().split(/\r?\n/);
  if(!guest)assert(info[0].startsWith("Historical experiment "));
  console.log(guest?"current":"historical",name,info.at(-1));
}
console.log("Candidate",id);
for(const name of ["seat","tactics","countries","oil","retire","sea","sappers","readiness","funding","formations","pressure","extension","industry"])exercise(name,modulePath);
if(history)for(const name of ["airborne","patrol","engineers","civic","guardians","crew","spacing","motor","reserves"])exercise(name);
