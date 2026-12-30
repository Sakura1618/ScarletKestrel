// Exercise actual guest code with deliberately synthetic, seat-local information.
import assert from "node:assert/strict";
import {cell, slots, replay} from "./seat.mjs";

const base = () => [...slots(1,1,"GACNST",8,8),...slots(1,2,"GAPILE",9,10)];
const obj = (id,kind,x,y) => slots(1,id,kind,x,y)[0];
const test = (scenario,frames=240) => {
  const first=replay({scenario,frames});
  for(const override of [{covert:32,far:7,balance:1e6},{covert:1,far:70,swap:true},{balance:37,swap:true}]){
    const alt=replay({scenario,frames,...override});
    assert.deepEqual(alt.trace,first.trace);
    assert.deepEqual(alt.events,first.events);
    assert.deepEqual(alt.reads,first.reads);
  }
  return first;
};
const tag=(run,name) => run.events.filter(([,msg])=>msg.startsWith("SK "+name));
const route=t=>({
  army:[...base(),...slots(20,20,"E1",t<28?9:46,t<28?9:35)],
  contacts:t<16?[...slots(2,400,"E1",47,35),obj(500,"POST",33,26),obj(501,"GAPOWR",45,43)]:
    t<28?[obj(501,"GAPOWR",45,43),obj(502,"POST",28,41)]:
    t<100?[obj(510,"CMIN",19,20),obj(511,"MTNK",13,14)]:[]
});
const turn=test(route);
assert.deepEqual(tag(turn,"flank"), [[4,"SK flank 28 41 33 26 1"]]);
assert.equal(tag(turn,"diverted")[0]?.[0],16);
assert.equal(tag(turn,"breach")[0]?.[0],28);
const go=turn.trace.filter(([,cmd])=>cmd===0);
assert.deepEqual(go.slice(0,3).map(([t,,target])=>[t,target]),[
  [4,cell(28,41)],[16,cell(45,43)],[76,cell(13,14)]
]);
// At t=100 the previously observed raider disappears without further access.
assert(go.some(([t,,target])=>t>=100 && target===cell(50,52)));

const line=ready=>t=>({
  army:[...base(),...slots(20,20,"E1",t<16?9:39,t<16?9:29).map(
    u=>({...u,deployed:Number(t>=16&&t<196),ready}))],
  contacts:t<16?slots(2,400,"E1",47,35):[obj(500,"GAPOWR",40,32)]
});
const quiet=test(line(1),340);
assert.deepEqual(tag(quiet,"advance"),[[184,"SK advance 20 0"]]);
assert(quiet.trace.some(([t,c])=>t>=184 && c===20));
assert(quiet.trace.some(([t,c])=>t>=196 && t<316 && c===0));
assert.equal(tag(test(line(0),340),"advance").length,0);

const armor=test(t=>({
  army:[...base(),obj(3,"GAWEAP",10,10),obj(20,"MTNK",12,11),...slots(4,30,"MTNK",43,35)],
  contacts:t<16?[obj(401,"GAWEAP",46,36),obj(402,"MTNK",47,36)]:[]
}));
const march=armor.trace.find(([,cmd])=>cmd===4);
assert(march && march[4].length===4 && !march[4].includes(20n));
const fire=armor.trace.filter(([,c])=>c===3);
assert.equal(fire.length,1);
assert.equal(fire[0][2],402n);
assert.deepEqual(fire[0][4],[30n,31n,32n,33n]);
assert.equal(replay({scenario:route,standard:false,frames:300}).trace.length,0);
console.log("Tactical guest checks passed for diversion, lost sight, search, deployment, exit and armor focus.");
