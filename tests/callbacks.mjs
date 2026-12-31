// Independent callback-level contract check. A fixed stream of legal observations,
// not a second game simulator. See SDK sys.rs for the query and order layouts.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { basename } from "node:path";
import { createHash } from "node:crypto";

// Opt-in experimental policies have distinct contracts. Only these dedicated
// scripts default to a pinned historical module. Explicit CLI paths take priority.
const references = {
  "reserves.mjs":["m3-c148-reserves-s1-02-20261231T023745605974Z","3c1c0392843307cb92cf9260d0c554c6db5dc7c713ff6dc8c70cf2a133b14db1"],
  "spacing.mjs":["m3-c140-treads-s1-02-20261231T013813346408Z","7ca6f56233c1f2acecc70631ce3bf66547ddd7c13fe1fa36792b655407705c7e"],
  "motor.mjs":["m3-c144-motor-s1-02-20261231T015811750786Z","92c69fb97af221c733528c489d93b254a62d9d51a666ebb091e720022c6dcc8e"],
  "crew.mjs":["m3-c116-crew-20261230T230733979380Z","e8a55c24daffb0e4d3de4a48fac2aad300dff1ae7315bf1b0973ae0eb890abb8"],
  "guardians.mjs":["m3-c106-guardians-20261230T223031720047Z","05b35c769f721805f99f11f00498d51ad2a9b557766448385bc65dae57f9f342"],
  "airborne.mjs":["m3-c56-para-01-20261230T193850882444Z","f17359f3ab046ba3313af1680c67e8fba069d3efba14541c57975e103707a308"],
  "patrol.mjs":["m3-c82-patrol-s1-01-20261230T210518469863Z","032928898a58e53568ecad2c236ca7b351538f16f34ae8bf6a9832610e4d9de9"],
  "engineers.mjs":["m3-c90-escort-20261230T212213097958Z","021220edf4a15c76309afe5832a5a5361aa17381b2885b2aa952427cf2fe969f"],
  "civic.mjs":["m3-c100-civic-20261230T220357052710Z","67ae5df2bf5ce980aa14f9b597d67c0e9e930ff074ce7b88e02ddde9b1e5dd3e"],
};
const reference = process.argv[2] ? undefined : references[basename(process.argv[1]??"")];
export const bytes = readFileSync(process.argv[2] ?? (reference
  ? `runs/${reference[0]}/ScarletKestrel.wasm` : "lab/Bots/ScarletKestrel.wasm"));
if(reference){
  assert.equal(createHash("sha256").update(bytes).digest("hex"),reference[1]);
  console.log("Historical experiment",reference[0],reference[1]);
}
const module = new WebAssembly.Module(bytes);
const capabilities = WebAssembly.Module.imports(module).map(d => {
  assert.equal(d.module,"vera:sim@1.0");
  assert.equal(d.kind,"function");
  return d.name;
});
assert.deepEqual(capabilities.sort(), ["find","frame","get","log","lookup","order"]);
const house = (1n<<47n)|1n, globalRef = 4n<<48n;
const cell = (x,y) => 2n<<48n | BigInt(x)<<16n | BigInt(y);
const names = ["AMCV","GACNST","GAPOWR","GAPILE","GAREFN","GAWEAP","CMIN","ADOG","MTNK","FV","E1","POST",
  "SMCV","NACNST","NAPOWR","NAHAND","NAREFN","NAWEAP","HARV","DOG","HTNK","HTK","E2",
  "PCV","YACNST","YAPOWR","YABRCK","YAREFN","YAWEAP","SMIN","BRUTE","LTNK","YTNK","INIT","ENGINEER","SENGINEER","YENGINEER","GAYARD","DEST","AMRADR","NAYARD","HYD","SUB","SQD","DLPH","AEGIS","LCRF","SAPC","NARADR","YAYARD","BSUB","NAPSIS",
  "JUMPJET","GATECH","CARRIER","NATECH","DRED","YHVR","YATECH","SHAD","ZEP","DISK","SHK","YURI","GGI","ROBO","DRON","CAOS","SREF","V3","TELE","GHOST","BORIS","VIRUS","CAOILD","CATHOSP","CAMACH","CAAIRP","CAPOWR","GAPILL","NALASR","YAGGUN","BFRT","GAOREP","APOC","NANRCT","MIND","NACLON","NABNKR","NATBNK","TESLA","NAFLAK","NAWALL","GAWALL","GASPYSAT","ATESLA"];
const ty = name => 1n<<48n | BigInt(names.indexOf(name)+1);
const slots = (count, base, kind, x, y) =>
  Array.from({length:count},(_,k)=>({handle:BigInt(base+k),kind,pos:cell(x+k%3,y+Math.floor(k/3))}));

export { cell, slots, ty };
export function replay({ visible=2, covert=0, far=32, balance=0, standard=true, swap=false,
                         frames=172, scenario=null, economy={}, terrain=null, airborne=null }) {
  const trace=[], events=[], reads=[];
  const invisible=slots(covert,700,"E1",far,45);
  let t=0, army=[], contacts=[], neutral=[], inst;
  const view=()=>new DataView(inst.exports.memory.buffer);
  const text=(p,n)=>new TextDecoder().decode(new Uint8Array(inst.exports.memory.buffer,p,n));
  const api={
    frame(){return t;},
    log(p,n){events.push([t,text(p,n)]);},
    lookup(k,p,n,dest){
      if(k===7) {
        assert(airborne);
        assert.equal(text(p,n),"AmericanParaDropSpecial");
        view().setInt32(dest,3,true);
        return 0;
      }
      assert.equal(k,0);
      const key=text(p,n);
      if(/^CA[A-Z0-9]+$/.test(key) && !names.includes(key)) names.push(key);
      const idx=names.indexOf(key);
      assert(idx>=0);
      view().setInt32(dest,idx+1,true);
      return 0;
    },
    get(id,key,p){
      const w=view();
      const val=(v,code=0)=>{w.setBigInt64(p,BigInt(v),true);return code;};
      reads.push([t,id,key]);
      if(id===globalRef) {assert.equal(key,240);return val(house);}
      if(id===9000n && airborne) {
        assert([0,148].includes(key));
        return val(key===0?1n<<48n|7n<<32n|3n:Number(airborne(t)));
      }
      if(id===house){
        if(key===188) return standard?val(0,3):val(15);
        const own={82:7000,83:200,84:80,87:0,189:0,191:0,192:1,193:0,195:0,196:0,199:0,200:0,203:0,204:1,207:0,208:0,...economy};
        assert(Object.hasOwn(own,key),"unexpected private field "+key);
        return val(own[key]);
      }
      if((id>>48n)===3n){
        assert.equal(key,9);
        const idx=Number(id&0xffffffffn);
        assert([0,1].includes(idx));
        return val(Boolean(idx)===swap?cell(8,8):cell(50,38));
      }
      if((id>>48n)===2n && terrain) return val(terrain.get(id,key));
      if((id>>48n)===1n) {assert.equal(key,100);return val(1);}
      assert(!invisible.some(x=>x.handle===id),"queried a hidden unit");
      assert.notEqual(id,house+1n,"queried other house with "+balance+" credits");
      const ally=army.find(x=>x.handle===id);
      const passive=neutral.find(x=>x.handle===id);
      const actor=ally ?? passive ?? contacts.find(x=>x.handle===id);
      assert(actor,"queried a stale or hidden reference");
      if(!ally) assert([156,32,9,2,0,3].includes(key),"private enemy field "+key);
      const type=/^(GA|NA|YA|CA)/.test(actor.kind) || actor.kind==="POST"?3:["E1","E2","INIT","BRUTE","ADOG","DOG"].includes(actor.kind)?0:1;
      const fields={0:ty(actor.kind),2:type,3:actor.hp??125,5:actor.percent??100,9:actor.pos,12:actor.mission??5,17:actor.load??0,32:ally?0:passive?3:2,
                    156:1,182:actor.ready??1,183:actor.deployed??0};
      assert(Object.hasOwn(fields,key));
      return val(fields[key]);
    },
    find(q,len,out,cap,res){
      const w=view(), i32=p=>w.getInt32(p,true), i64=p=>w.getBigInt64(p,true);
      const scope=i32(q), owner=i64(q+32), viewer=i64(q+40), count=i32(q+56);
      if(scope===8) {
        assert.equal(owner,house); assert(airborne);
        w.setBigInt64(out,9000n,true);w.setInt32(res,1,true);w.setBigInt64(res+8,0n,true);return 0;
      }
      assert.equal(viewer,house);
      assert.equal(len,64+16*count);
      const clauses=[];
      for(let i=0;i<count;i++){
        const at=q+64+16*i;
        clauses.push([i32(at+4),w.getUint8(at+1),i64(at+8)]);
      }
      let found;
      if(scope===0 && owner===house){
        assert.deepEqual(clauses,[[239,0,1n]]);
        found=army.map(x=>x.handle);
      } else if(scope===0 && clauses.some(x=>x[0]===32&&x[2]===3n)){
        assert.equal(owner,0n);
        assert([0n,50n].includes(clauses[4][2]));
        assert.deepEqual(clauses,[[239,0,1n],[156,0,1n],[32,0,3n],[2,0,3n],[5,4,clauses[4][2]]]);
        found=neutral.map(x=>x.handle);
      } else if(scope===0){
        assert.equal(owner,0n);
        assert.deepEqual(clauses,[[239,0,1n],[156,0,1n],[32,0,2n],[5,4,0n]]);
        found=contacts.map(x=>x.handle);
      } else {
        assert.equal(scope,2);
        assert.deepEqual(clauses[0],[96,0,1n],"unexplored cell query");
        found=terrain?terrain.find(clauses):clauses.some(c=>c[0]===174)?[cell(12,10)]:[];
      }
      found=found.slice(0,cap);
      found.forEach((id,k)=>w.setBigInt64(out+8*k,id,true));
      w.setInt32(res,found.length,true);
      w.setBigInt64(res+8,0n,true);
      return 0;
    },
    order(issuer,p,len){
      assert.equal(issuer,house);
      const w=view(), command=w.getInt32(p,true), n=w.getInt32(p+4,true);
      assert.equal(len,24+8*n);
      const target=w.getBigInt64(p+8,true), kind=w.getBigInt64(p+16,true);
      const ids=Array.from({length:n},(_,i)=>w.getBigInt64(p+24+8*i,true));
      assert(ids.every(id=>army.some(x=>id===x.handle)));
      assert([0,3,4,6,7,9,11,12,13,14,17,18,19,20,23,26,27].includes(command));
      if(command===13) {
        assert.equal(ids.length,1);
        assert(army.some(u=>u.handle===ids[0] && ["YACNST","GACNST","NACNST"].includes(u.kind)));
      }
      if(command===3 || command===18) assert(contacts.some(x=>x.handle===target));
      if(command===19) {
        assert(airborne && airborne(t),"attempted to use an uncharged power");
        assert.equal(kind,1n<<48n|7n<<32n|3n);
      }
      if(command===17) assert([...contacts,...neutral].some(x=>x.handle===target));
      trace.push([t,command,target,kind,ids]);
      return 0;
    },
  };
  inst=new WebAssembly.Instance(module,{"vera:sim@1.0":api});
  inst.exports.on_scenario_start();
  for(t=0;t<=frames;t++){
    const active=t>=4&&t<16;
    contacts=active?slots(visible,500,"E1",45,35):[];
    const distance=t>=16&&t<64;
    const force=t<16?20:t<40?2:t<64?5:20;
    army=[...slots(1,1,"GACNST",8,8), ...slots(1,2,"GAPILE",9,10),
          ...slots(1,3,"ADOG",8,10), ...slots(force,20,"E1",distance?28:8,10)];
    if(visible<2) army.push(...slots(6,100,"MTNK",9,9));
    if(scenario) ({army,contacts,neutral=[]}=scenario(t));
    inst.exports.on_frame();
  }
  return {trace,events,reads};
}
