import assert from "node:assert/strict";
import {slots,ty,replay} from "./seat.mjs";

function test(far,overrides={},pressure=true) {
  return replay({frames:410,...overrides,scenario:t=>{
    const position=far?41:15;
    const revealed=t<130 || t>=260&&t<350;
    const lost=t>=130 && t<260;
    return {
      army:[...slots(1,1,"GACNST",8,8), ...slots(1,2,"GAPILE",9,12),
          ...slots(1,3,"ADOG",10,12), ...slots(1,4,"GAREFN",11,9),
          ...(t>=61&&t<350?slots(1,10,"ENGINEER",11,11):[]),
          ...(!far&&t>=350?slots(1,12,"CAOILD",position,10):[])],
      contacts:lost?slots(1,530,"CAOILD",position,10):pressure&&t<35?slots(2,560,"INIT",40,32):[],
      neutral:revealed?slots(1,t<130?412:444,"CAOILD",position,10):[]
    };
  }});
}

const first=test(false);
const claims=first.trace.filter(([,c])=>c===17);
assert.deepEqual(claims.map(([t,,id])=>[t,id]),[[101,412n],[281,444n]]);
assert(claims.every(r=>r[4].length===1 && r[4][0]===10n));
assert(first.events.some(([,msg])=>msg.startsWith("SK wells 1 ")));
assert.equal(first.trace.filter(([,cmd,,v])=>cmd===9&&v===ty("ENGINEER")).length,1);
assert.deepEqual(first,test(false,{swap:true,covert:14,balance:43000,far:0}));
assert.equal(test(true).trace.filter(([,c])=>c===17).length,0);
const quiet=test(false,{},false);
assert(!quiet.trace.some(([,c,,v])=>c===17||(c===9&&v===ty("ENGINEER"))));
assert.equal(test(false,{standard:false}).trace.length,0);
console.log("Visible neutral well, loss, ownership change, new token and distant target checks passed.");
