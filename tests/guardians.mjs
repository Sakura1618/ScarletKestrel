import assert from "node:assert/strict";
import {replay,slots,ty} from "./callbacks.mjs";

function check(opponent="E2",vehicles=true,options={}){
  return replay({frames:600,...options,scenario:t=>({
    army:[...slots(1,1,"GACNST",8,8),...slots(1,2,"GAPILE",11,9),...slots(1,3,"ADOG",9,10),
      ...slots(25,10,"E1",11,9),
      ...(t>=200?slots(3,60,"GGI",35,25).map(u=>({...u,deployed:t>=245&&t<415?1:0})):[])],
    contacts:[...(t<30?slots(4,500,opponent,42,32):[]),
      ...(vehicles&&t<390?slots(1,530,"HARV",39,25):[])]
  })});
}
const orders=r=>r.trace.filter(([,cmd,,v])=>cmd===9&&v===ty("GGI"));
const sample=check();
assert.equal(orders(sample).length,3);
assert(sample.trace.some(([t,c,,,ids])=>t<245&&c===20&&ids.includes(61n)));
assert(sample.trace.some(([t,c,target,,ids])=>c===3&&target===530n&&ids.includes(61n)&&t<390));
assert(!sample.trace.some(([t,c])=>t>=390&&c===3));
assert.deepEqual(sample,check("E2",true,{swap:true,covert:22,balance:13000}));
assert.equal(orders(check("E2",false)).length,0);
assert.equal(orders(check("INIT")).length,0);
assert.equal(orders(check("E1")).length,0);
assert.equal(check("E2",true,{standard:false}).trace.length,0);
console.log("Late Guardian GI deployment and targeting require a real visible vehicle.");
