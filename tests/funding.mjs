import {replay,slots,ty} from "./callbacks.mjs";
import assert from "node:assert/strict";

const trial=(cancel,show=true,options={})=>replay({frames:280,...options,
  economy:{189:cancel?ty("YAWEAP"):0n,192:1},
  scenario:t=>({
    army:[...slots(1,1,"YACNST",8,8),...slots(1,2,"YABRCK",10,10),
      ...slots(1,3,"BRUTE",9,10),...slots(1,4,"YAREFN",11,13)],
    contacts:t<50?slots(3,500,"E2",39,29):[],
    neutral:show?slots(1,560,"CAOILD",15,11):[]
  })
});
const ordered=(r,name)=>r.trace.filter(([,c,,v])=>c===9&&v===ty(name)).map(row=>row[0]);
const before=trial(false),after=trial(true);
for (const r of [before,after]) assert.equal(ordered(r,"YENGINEER").length,1);
assert(after.events.some(([,m])=>m.startsWith("SK replan ")));
assert(!before.events.some(([,m])=>m.startsWith("SK replan ")));
assert(ordered(after,"YENGINEER")[0]<ordered(before,"YENGINEER")[0]);
assert(ordered(before,"INIT").filter(t=>t<ordered(before,"YENGINEER")[0]).length>=16);
assert.equal(ordered(trial(true,false),"YENGINEER").length,0);
assert.deepEqual(after,trial(true,true,{covert:16,swap:true,balance:999999}));
assert.equal(trial(true,true,{standard:false}).trace.length,0);
console.log("Oil funding responds to an actual queue cancellation and never trains for an unseen well.");
