import {replay,slots,ty} from "./callbacks.mjs";
import assert from "node:assert/strict";
function test(power=false,allowFactory=true,options={}){
  return replay({frames:660,economy:{204:0},...options,scenario:t=>({
    army:[...slots(1,1,"NACNST",8,8),...slots(1,2,"NAHAND",10,12),
          ...slots(1,3,"DOG",11,11),...slots(36,20,"E2",15,18),
          ...slots(1,4,"NAREFN",8,13),...slots(1,5,"HARV",10,15),
          ...(t>240&&allowFactory?slots(1,6,"NAWEAP",15,12):[]),
          ...(t>320&&allowFactory?slots(1,7,"DRON",30,25):[])],
    contacts:[...slots(3,500,"E2",39,30),...slots(1,550,"NALASR",34,29),
              ...(power?slots(1,555,"NAPOWR",35,27):[]),
              ...(t>350&&t<540?slots(1,565,"HTNK",37,30):[])]
  })});
}
const build=r=>r.trace.filter(([,cmd,,val])=>cmd===9&&val===ty("DRON"));
const a=test();
assert.deepEqual(a,test(false,true,{covert:13,far:20,balance:90000,swap:true}));
assert.equal(build(a).length,3);
assert(build(a).every(([t])=>t>240));
const attacks=a.trace.filter(([,cmd,,,ids])=>cmd===3&&ids.includes(7n));
assert(attacks.length);
assert(attacks.every(([t,,target])=>t>350&&t<540&&target===565n));
assert.equal(build(test(true)).length,0);
assert.equal(build(test(false,false)).length,0);
assert.equal(test(false,true,{standard:false}).trace.length,0);
console.log("The screened approach requires a real factory before mechanical support and fresh targets for the drones.");
