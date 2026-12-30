// Optional C82 evidence: no target reference survives loss of sight.
import {slots,ty,replay} from "./seat.mjs";
import assert from "node:assert/strict";
const run=(enemy,overrides={},build=true)=>replay({frames:370,...overrides,scenario:t=>({
  army:[...slots(1,1,"GACNST",8,8),...slots(1,2,"GAPILE",11,8),
        ...slots(1,3,"ADOG",11,7),...slots(1,4,"GAREFN",10,9),
        ...(build?slots(1,5,"AMRADR",8,12):[]),
        ...(build&&t>=100?slots(2,8,"JUMPJET",30,31):[])],
  contacts:t<35?slots(3,500,enemy,34,32):t>=105&&t<180?slots(1,540,"NAPOWR",37,35):
           t>=270?slots(1,558,"NAPOWR",36,34):[]
})});
const jets=p=>p.trace.filter(([,c,,v])=>c===9&&v===ty("JUMPJET"));
const first=run("E2");
assert.equal(jets(first).length,6);
const hits=first.trace.filter(([,c,,,ids])=>c===3&&ids.includes(8n));
assert(hits.some(([, ,v])=>v===540n));
assert(hits.some(([, ,v])=>v===558n));
assert(!hits.some(([t])=>t>=180&&t<270));
assert.deepEqual(first,run("E2",{swap:true,covert:20,balance:45000}));
assert.equal(jets(run("E1")).length,0);
assert.equal(jets(run("INIT")).length,0);
assert.equal(jets(run("E2",{},false)).length,0);
assert.equal(run("E2",{standard:false}).trace.length,0);
console.log("Visible conscript contact, radar prerequisite, fresh targets and hidden-state checks passed.");
