// Probe for the optional single construction-yard sale in C80.
import assert from "node:assert/strict";
import {slots,replay} from "./seat.mjs";

function scenario(kind="E2",count=4,economy=true,contact=37,standard=true){
  return replay({standard,economy:{192:0},frames:610,scenario:t=>({
    army:[...slots(1,1,"YACNST",8,8),...slots(1,2,"YAPOWR",9,6),
          ...slots(2,3,"YABRCK",10,10),...slots(1,5,"BRUTE",11,11),
          ...(economy?slots(1,6,"YAREFN",13,10):[])],
    contacts:slots(count,500,kind,contact,contact),
  })}).trace.filter(([,c])=>c===13);
}
const orders=scenario();
assert.equal(orders.length,1);
assert.deepEqual(orders[0].slice(2),[0n,0n,[1n]]);
for(const d of [["E1"],["INIT"],["E2",1],["E2",4,false],["E2",4,true,15],["E2",4,true,37,false]]) {
  assert.deepEqual(scenario(...d),[]);
}
console.log("A single ordinary sale requires a self-owned yard, economy and distant pressure.");
