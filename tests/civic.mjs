// Verify C100's pre-commitment observation boundary with the actual guest.
import assert from "node:assert/strict";
import {slots,replay} from "./callbacks.mjs";
const scenario=(kind="CAARMY01",neutral=false,settings={})=>replay({
  frames:320,...settings,scenario:t=>{
    const building=t>=40&&t<108?slots(1,511,kind,34,31):[];
    return {army:[...slots(1,1,"YACNST",8,8),...slots(1,2,"YABRCK",10,8),
      ...slots(1,3,"BRUTE",12,9),...slots(t<160?32:35,20,"INIT",10,8)],
      contacts:[...slots(2,500,"E2",38,29),...(!neutral?building:[])],
      neutral:neutral?building:[]};
  }
});
const entry=(record,tag)=>record.events.find(([,msg])=>msg.startsWith("SK "+tag+" "));
const guarded=scenario();
assert.deepEqual(guarded,scenario("CAARMY01",false,{swap:true,covert:17,balance:78000}));
assert(entry(guarded,"sheltered"));
assert(entry(guarded,"muster"));
assert(entry(guarded,"assault")[0]<160);
for(const open of [scenario("CAARMY01",true),scenario("NALASR"),scenario("CAOILD"),scenario("NAWALL")]) {
  assert(!entry(open,"sheltered"));
  assert(!entry(open,"muster"));
  assert(entry(open,"assault")[0]>=160);
}
assert.equal(scenario("CAARMY01",false,{standard:false}).trace.length,0);
console.log("Only a visible, hostile occupiable building switches the first infantry formation.");
