// Run only against a late industrial candidate, with its path as the first argument.
// Simulated contacts and our own production queue are supplied to the actual Wasm.
import assert from "node:assert/strict";
import {slots,replay,ty} from "../../../tests/callbacks.mjs";

function trial({once=false,funds=4800,miners=4,plants=2,danger=false,power=120,blocked=false,replace=false,...extra}={}) {
  const economy={82:funds,83:80+power,84:80,192:0};
  return replay({economy,frames:890,...extra,scenario:t=>{
    const rout=t>=110&&t<210 || (!once && t>=410&&t<490);
    if(blocked){
      economy[191]=Number(t>=420&&t<770);
      economy[192]=Number(t>=420&&t<770);
      economy[189]=economy[191]?ty(replace&&t>=444&&t<450?"GAPOWR":"GAWEAP"):0n;
    }
    return {
      army:[...slots(1,1,"GACNST",8,8),...slots(1,2,"GAPOWR",10,8),
            ...slots(1,3,"GAPILE",12,8),...slots(3,4,"GAREFN",11,10),
            ...slots(plants,10,"GAWEAP",9,16),...slots(miners,20,"CMIN",11,12),
            ...slots(1,25,"ADOG",14,14),...slots(rout?2:6,30,"MTNK",9,9)],
      contacts:danger&&t>=400?slots(1,500,"HTNK",16,14):[]
    };
  }});
}
const stages=r=>r.events.filter(([,e])=>e.startsWith("SK regroup "));
const orders=(r,kind,cmd=9)=>r.trace.filter(([,c,,k])=>c===cmd&&k===ty(kind)).map(x=>x[0]);
const ok=trial();
assert.equal(stages(ok).length,2);
assert(orders(ok,"GAWEAP")[0]>stages(ok)[1][0]);
for(const option of [{funds:1999},{miners:2},{once:true},{danger:true},{plants:4}])
  assert.deepEqual(orders(trial(option),"GAWEAP"),[]);
const short=trial({power:20});
assert.deepEqual(orders(short,"GAWEAP"),[]);
assert(orders(short,"GAPOWR").length>0);
const stuck=trial({blocked:true,terrain:{find:()=>[],get:()=>0}});
assert.equal(orders(stuck,"GAWEAP",11).length,1);
assert(!orders(stuck,"GAWEAP").some(t=>t>=770));
for(const settings of [{once:true},{replace:true}]) {
  const unrelated=trial({...settings,blocked:true,terrain:{find:()=>[],get:()=>0}});
  assert.equal(orders(unrelated,"GAWEAP",11).length,0,"unrelated ready order was cancelled");
}
assert.deepEqual(ok,trial({swap:true,covert:33,balance:76000}));
assert.equal(trial({standard:false}).trace.length,0);
console.log("Only a supplied ground force with two retreats can fund more capacity. A blocked extension is cancelled at most once.");
