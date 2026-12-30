import {replay,slots,cell} from "./seat.mjs";
import assert from "node:assert/strict";
const scenario=t=>({
  army:[...slots(1,1,"GACNST",8,8),...slots(1,2,"GAPILE",10,9), ...slots(1,3,"AMRADR",7,10),
        ...slots(20,20,"E1",8,7)],
  contacts:t<25?slots(3,500,"E2",34,27):[]
});
const sample=(airborne,options={})=>replay({airborne,scenario,frames:362,...options});
const ready=t=>t>=180 && t<295;
const on=sample(ready);
assert.deepEqual(on,sample(ready,{swap:true,covert:40,far:17,balance:900000}));
const orders=r=>r.trace.filter(([,c])=>c===19);
assert.equal(orders(on).length,1);
assert.equal(orders(on)[0][0],244);
assert.equal(orders(on)[0][2],cell(50,38));
assert.equal(orders(sample(()=>false)).length,0);
assert.equal(orders(sample(ready,{standard:false})).length,0);
console.log("Only the eligible seat can use a ready American paradrop.");
