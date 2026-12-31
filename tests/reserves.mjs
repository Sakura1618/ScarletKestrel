// Experimental C148. All state is synthetic and limited to a normal player.
import assert from "node:assert/strict";
import {slots,replay} from "./callbacks.mjs";

function contact(when,extra={},ore=true) {
  return replay({frames:390,economy:{82:600,192:0},...extra,scenario:t=>({
    army:[...slots(1,1,"NACNST",8,8),...slots(1,2,"NAPOWR",11,9),
      ...slots(2,3,"NAHAND",11,13),...slots(1,5,"NAREFN",10,15),...slots(1,6,"HARV",8,15),
      ...slots(1,7,"DOG",12,16),...slots(35,30,"E2",16,18)],
    contacts:[...slots(2,530,"E2",37,28),...slots(1,540,"NALASR",32,29),
      ...slots(1,545,"NAREFN",38,32),...slots(when(t),550,"HTNK",35,27),
      ...(ore?slots(1,557,"HARV",34,30):[])]
  })});
}
const sales=x=>x.trace.filter(([,cmd])=>cmd===13);
const solid=contact(()=>2);
assert.equal(sales(solid).length,1);
assert.deepEqual(sales(solid)[0][4],[1n]);
assert.equal(sales(contact(()=>1)).length,0);
assert.equal(sales(contact(()=>2,{},false)).length,0);
assert.equal(sales(contact(()=>2,{economy:{82:7000,192:0}})).length,0);
assert.equal(sales(contact(t=>t<66?2:1)).length,0);
const reset=contact(t=>t>64&&t<100?1:2);
assert.equal(sales(reset).length,1);
assert(sales(reset)[0][0]>=184);
assert.deepEqual(solid,contact(()=>2,{covert:44,balance:11000,swap:true}));
assert.equal(contact(()=>2,{standard:false}).trace.length,0);
console.log("Sustained observed armor and supply checks are required for the one-way sale.");
