// Probe for the single construction-yard sale trial.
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
for(const d of [["E1"],["E2",1],["E2",4,false],["E2",4,true,15],["E2",4,true,37,false]]) {
  assert.deepEqual(scenario(...d),[]);
}
console.log("A single ordinary sale requires a self-owned yard, economy and distant pressure.");

// Sale must not exhaust a finite early-game training allocation.
const base=[...slots(1,1,"NACNST",8,8),...slots(1,2,"NAPOWR",9,6),
  ...slots(2,3,"NAHAND",10,10),...slots(1,5,"DOG",11,11),
  ...slots(2,6,"NAREFN",13,10),...slots(2,8,"HARV",17,14)];
const sustained=replay({frames:910,economy:{192:0},scenario:t=>({
  army:t<70?base:base.slice(1), contacts:t<72?slots(5,501,"E1",36,32):[]})});
assert.equal(sustained.trace.filter(([,cmd])=>cmd===13).length,1);
assert(sustained.events.some(([,msg])=>msg.startsWith("SK replacements 120 ")));
console.log("Existing Soviet barracks remain funded past 110 orders when the yard is gone.");

const yuri=[...slots(1,1,"YACNST",8,8),...slots(1,2,"YAPOWR",9,6),
  ...slots(2,3,"YABRCK",10,10),...slots(1,5,"BRUTE",11,11),
  ...slots(1,6,"YAREFN",13,10)];
const resupply=replay({frames:920,economy:{192:0},scenario:t=>({
  army:t<70?yuri:yuri.slice(1),contacts:t<72?slots(4,501,"E2",36,32):[]})});
assert.equal(resupply.trace.filter(([,cmd])=>cmd===13).length,1);
assert(resupply.events.some(([,msg])=>msg.startsWith("SK replacements 90 ")));
console.log("Yuri can replace losses beyond the initial 86-order allocation after the one-way sale.");
