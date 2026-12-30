import {replay,slots} from "./callbacks.mjs";
import assert from "node:assert/strict";

function play(kind="INIT",oil=false,options={}) {
  return replay({frames:700,...options,scenario:t=>({
    army:[...slots(1,1,"NACNST",8,8),...slots(1,2,"NAHAND",11,9),...slots(1,3,"DOG",10,9),
          ...slots(40,30,"E2",22,22),
          ...(oil&&t>=110?slots(1,25,"CAOILD",13,12):[]),
          ...(t>=370?slots(2,80,"SENGINEER",32,30):[])],
    contacts:[...(t<40?slots(2,570,kind,39,31):[]),...slots(1,533,"YAREFN",34,28),
      ...(t>=400&&t<545?slots(1,556,"YAWEAP",40,30):[])],
    neutral:oil&&t<110?slots(1,511,"CAOILD",13,12):[]
  })});
}
const teams=r=>r.events.filter(([,s])=>s.startsWith("SK detach "));
for(const kind of ["INIT","BRUTE"]) {
  const basic=play(kind);
  assert.deepEqual(basic,play(kind,false,{balance:51000,covert:25,swap:true}));
  assert.equal(teams(basic).length,2);
  assert(teams(basic)[0][1].startsWith("SK detach 1 48 "));
  const claims=basic.trace.filter(([,c])=>c===17);
  assert(claims.length>0);
  assert(claims.every(([t,,target])=>t>=400&&t<545&&target===556n));
  const bonus=play(kind,true);
  assert.equal(teams(bonus).length,3);
  assert(teams(bonus)[0][1].startsWith("SK detach 1 38 "));
}
assert.equal(teams(play("E2")).length,0);
assert.equal(teams(play("E1")).length,0);
assert.equal(teams(play("INIT",false,{economy:{82:50}})).length,0);
assert.equal(play("BRUTE",true,{standard:false}).trace.length,0);
console.log("Soviet engineers react to observed fighters and owned oil, respect funds and lose vanished targets.");
