// Exercise the shipped Wasm with legal per-seat inputs. These are capability
// checks, independent from actual commissioning and flight tallies in matches.
import assert from "node:assert/strict";
import {cell,slots,ty,replay} from "./callbacks.mjs";

function coast(tree,enemy,range,options={}) {
  const [yard,dock,heavy,basic,miner,sub]=[
    ["GACNST","GAYARD","CARRIER","DEST","CMIN",false],
    ["NACNST","NAYARD","DRED","SUB","HARV",false],
    ["YACNST","YAYARD","BSUB",null,"SMIN",true],
  ][tree];
  return replay({frames:390,economy:{208:0},terrain:{
    find(q) {
      if(q.some(c=>c[0]===178)) {
        assert.deepEqual(q,[[96,0,1n],[178,0,1n],[226,0,0n]]);
        return [cell(18,20),cell(13,20),cell(23,20),cell(26,21)];
      }
      return [];
    },
    get(id,key) {assert.equal(key,96);return 1;}
  }, scenario:t=>({
    army:[...slots(1,1,yard,8,8),...slots(1,2,dock,10,14),...slots(1,3,heavy,20,20),
          ...(!sub && t>=52?slots(1,4,basic,20,21):[]),...slots(2,6,miner,8,12)],
    contacts:t<130?slots(1,510,enemy,20+range,20):t>=270?slots(1,599,enemy,20+range,20):[]
  }),...options});
}
for(const side of [0,1,2]) {
  const eligible=coast(side,"BSUB",6);
  assert.deepEqual(eligible,coast(side,"BSUB",6,{covert:28,swap:true,balance:45000}));
  assert.equal(coast(side,"BSUB",6,{standard:false}).trace.length,0);
  const shots=eligible.trace.filter(([,cmd])=>cmd===3);
  assert(shots.some(([t,,target])=>t<130 && target===510n));
  assert(shots.some(([t,,target])=>t>=270 && target===599n));
  assert(!shots.some(([t])=>t>=130 && t<270),"must not target a vanished submarine");
  assert(shots.every(([,,, ,actors])=>actors.length===1 && actors[0]===(side===2?3n:4n)));
  if(side!==2){
    const escort=ty(side===0?"DEST":"SUB");
    const queue=eligible.trace.filter(([,cmd,,kind])=>cmd===9&&kind===escort);
    assert.equal(queue.length,1);
    assert(queue[0][0]>4,"the order requires a sighting");
    assert(!coast(side,"NAPOWR",14).trace.some(([,cmd,,kind])=>cmd===9&&kind===escort));
  }
}
for(const side of [1,2]) {
  const close=coast(side,"NAPOWR",4);
  assert(!close.trace.some(([,cmd])=>cmd===3));
  assert(close.trace.some(([,cmd,target,,ids])=>cmd===0 && target===cell(13,20)&&ids.includes(3n)));
  const far=coast(side,"NAPOWR",12);
  assert(far.trace.some(([,cmd,,,ids])=>cmd===3&&ids.includes(3n)));
  assert(!far.trace.some(([,cmd,,,ids])=>cmd===3&&ids.includes(4n)));
}
for(const foreign of ["DLPH","SQD","SUB"]) {
  assert(!coast(0,foreign,6).trace.some(([,cmd,,,ids])=>cmd===3&&ids.includes(3n)));
}
assert(!coast(2,"LCRF",8).trace.some(([,cmd])=>cmd===3));
assert(coast(2,"LCRF",7).trace.some(([,cmd])=>cmd===3));
console.log("Three naval trees, escort demand, torpedo and missile envelopes, fresh targets and revealed water verified.");

function siege(hp,disappear=false) {
  return replay({frames:1250,terrain:{
    find:q=>q.some(c=>c[0]===178)?[cell(24,25),cell(24,21),cell(28,22)]:[],
    get:(p,k)=>{assert.equal(k,96);return 1;}
  },scenario:t=>({
    army:[...slots(1,1,"YACNST",8,8),...slots(1,2,"BSUB",20,20)],
    contacts:disappear&&t>=500&&t<620?[]:slots(1,t<620||!disappear?510:520,"NAYARD",24,20).map(o=>({...o,hp:hp(t)}))
  })}).events.filter(([,m])=>m.startsWith("SK angle "));
}
assert.equal(siege(t=>1500-t).length,0);
assert.equal(siege(()=>1500,true).length,0);
assert.equal(siege(()=>1500).length,1);
console.log("The Boomer changes angle after sustained lack of progress. Lost vision clears the sample.");
