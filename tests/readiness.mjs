import {replay,slots} from "./callbacks.mjs";
import assert from "node:assert/strict";

function sample(reveal,other="INIT",extra={}) {
  return replay({frames:280,...extra,scenario:t=>({
    army:[...slots(1,1,"YACNST",8,8),...slots(1,2,"YABRCK",11,8),
          ...slots(1,3,"BRUTE",11,10),...slots(t<48?15:t<125?21:28,20,"INIT",12,9)],
    contacts:[...slots(3,500,other,42,31),...(t>=reveal&&t<125?slots(1,566,"YAWEAP",39,36):[])]
  })});
}
const messages=(r,key)=>r.events.filter(([,msg])=>msg.startsWith("SK "+key+" "));
const timing=r=>messages(r,"assault")[0][0];
const fast=sample(24),slow=sample(400),late=sample(85);
assert.deepEqual(fast,sample(24,"INIT",{balance:40000,covert:22,swap:true}));
assert.equal(messages(fast,"production_read").length,1);
assert(timing(fast)<125);
assert(timing(slow)>=125);
assert.equal(timing(late),timing(slow));
assert.equal(messages(late,"production_read").length,1);
assert.equal(messages(sample(24,"E1"),"production_read").length,0);
assert.equal(messages(sample(24,"E2"),"production_read").length,0);
assert.equal(sample(24,"INIT",{standard:false}).trace.length,0);
console.log("The smaller and larger groups use only industry visible by readiness and commit once.");
