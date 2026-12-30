// Optional C90 bridgehead engineer tests.
import assert from "node:assert/strict";
import {slots,ty,replay} from "./seat.mjs";

function run(side="E2",overrides={}){
  return replay({frames:780,...overrides,scenario:t=>({
    army:[...slots(1,1,"NACNST",8,8),...slots(1,2,"NAHAND",10,10),
          ...slots(1,3,"DOG",11,11),...slots(40,20,"E2",30,29),
          ...(t>=300?slots(2,80,"SENGINEER",37,34):[])],
    contacts:[...(t<35?slots(3,500,side,39,30):[]),
      ...slots(1,520,"YAREFN",38,34),...slots(1,525,"NALASR",38,35),
      ...(t>=295&&t<430?slots(1,530,"NAWEAP",40,35):[]),
      ...(t>=640?slots(1,536,"NACNST",40,36):[])]
  })});
}
const first=run();
const orders=data=>data.trace.filter(([,cmd])=>cmd===17);
const trained=data=>data.trace.filter(([,cmd,,v])=>cmd===9&&v===ty("SENGINEER"));
assert.equal(trained(first).length,2);
const claims=orders(first);
assert(claims.some(([, ,id])=>id===530n));
assert(claims.some(([, ,id])=>id===536n));
assert(claims.every(([t,,id,,units])=>[530n,536n].includes(id)&&units.length===1&&
    (id===530n?t>=295&&t<430:t>=640)));
assert.deepEqual(first,run("E2",{covert:12,swap:true,balance:50000}));
assert.equal(trained(run("E1")).length,0);
assert.equal(trained(run("E2",{economy:{82:100}})).length,0);
assert.equal(run("E2",{standard:false}).trace.length,0);
console.log("Engineers only target eligible, visible structures and avoid the mobile refinery.");
