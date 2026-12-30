// C116 optional policy. The host determines any surviving crew.
import {replay,slots} from "./callbacks.mjs";
import assert from "node:assert/strict";
function test(owned=true,target="NAWEAP",overrides={}){
  return replay({frames:490,economy:{192:0},...overrides,scenario:t=>({
    army:[...(t<95?slots(1,1,"YACNST",8,8):[]),...slots(1,2,"YAPOWR",9,6),
      ...slots(2,3,"YABRCK",10,10),...slots(1,5,"BRUTE",11,11),...slots(1,6,"YAREFN",13,10),
      ...slots(38,20,"INIT",22,26),
      ...(owned&&t>=118&&t<350?slots(1,80,"YENGINEER",29,25):[])],
    contacts:[...(t<38?slots(3,500,"E2",40,30):[]),
        ...(t>=118&&t<268?slots(1,540,target,34,30):[])]
  })});
}
const claims=r=>r.trace.filter(([,cmd])=>cmd===17);
const a=test();
assert(a.events.some(([,m])=>m.startsWith("SK field_engineer ")));
assert(claims(a).length>=1);
assert(claims(a).every(([t,,v,,ids])=>v===540n&&t>=118&&t<268&&ids.length===1&&ids[0]===80n));
assert.deepEqual(a,test(true,"NAWEAP",{covert:31,balance:15000,swap:true}));
assert(!claims(test(false)).length);
assert(!claims(test(true,"YAREFN")).length);
assert(!claims(test(true,"NALASR")).length);
assert(!claims(test(true,"NAWEAP",{economy:{192:1}})).length);
assert(!test(true,"NAWEAP",{standard:false}).trace.length);
console.log("Crew deployment requires a currently owned worker, a completed commitment and a live eligible target.");
