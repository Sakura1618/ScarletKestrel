// C161 and later. Pass the expected additional mixed-column reserve after the guest.
import assert from "node:assert/strict";
import {replay,slots,ty} from "../../../tests/callbacks.mjs";

const trees=[
  ["GACNST","GAPOWR","GAPILE","GAREFN","GAWEAP","CMIN","ADOG","MTNK"],
  ["NACNST","NAPOWR","NAHAND","NAREFN","NAWEAP","HARV","DOG","HTNK"],
  ["YACNST","YAPOWR","YABRCK","YAREFN","YAWEAP","SMIN","BRUTE","LTNK"],
];
const buffer=Number(process.argv[3]??1000);
assert(Number.isInteger(buffer)&&buffer>=0&&buffer<=2000);
function trial(side,cash,combined,extra={},form="both") {
  const [yard,power,post,ref,plant,miner,scout,tank]=trees[side];
  const result=replay({...extra,frames:486,economy:{82:cash,83:200,84:80,192:0},scenario:t=>{
    const rout=t>=110&&t<210 || t>=410;
    return {
      army:[...slots(1,1,yard,8,8),...slots(1,2,power,10,8),...slots(1,3,post,12,8),
            ...slots(form==="driving"?0:3,4,ref,11,10),...slots(2,10,plant,9,16),
            ...slots(form==="deployed"?0:4,20,miner,11,12),
            ...slots(1,25,scout,14,14),...slots(rout?2:6,30,tank,9,9)],
      contacts:combined&&t<30?slots(1,510,"HARV",41,29):[]
    };
  }});
  assert.equal(result.events.some(([,s])=>s.startsWith("SK combine ")),combined);
  const regroup=result.events.filter(([,s])=>s.startsWith("SK regroup "));
  assert.equal(regroup.length,2);
  const queued=result.trace.filter(([,order,,kind])=>order===9&&kind===ty(plant));
  assert(queued.every(([t])=>t>regroup[1][0]));
  return {result,extraFactory:queued.length>0};
}
for(let side=0;side<3;side++){
  for(const combined of [false,true]){
    const threshold=3000+(combined?buffer:0);
    assert(!trial(side,threshold-1,combined).extraFactory);
    const at=trial(side,threshold,combined);
    assert.equal(at.extraFactory,side!==2);
    assert.equal(trial(side,16000,combined).extraFactory,side!==2);
    assert.deepEqual(at,trial(side,threshold,combined,{swap:true,balance:38000,covert:11}));
    if(side===2) for(const form of ["driving","deployed"]) assert(!trial(side,16000,combined,{},form).extraFactory);
  }
}
console.log("Third factory funds are checked separately for mixed and armored columns. Both slave-miner forms retain the original production plan.");
