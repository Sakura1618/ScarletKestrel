// Invoke the submitted Wasm, providing only the seat's own legal observation stream.
import assert from "node:assert/strict";
import {cell, slots, ty, replay} from "./seat.mjs";
const trees=[
  ["AMCV","GACNST","GAPOWR","GAPILE","MTNK","E1","GAWEAP","GAYARD","CARRIER"],
  ["SMCV","NACNST","NAPOWR","NAHAND","HTNK","E2","NAWEAP","NAYARD","DRED"],
  ["PCV","YACNST","YAPOWR","YABRCK","LTNK","INIT","YAWEAP","YAYARD","BSUB"]
];
function paired(params) {
  const a=replay(params);
  for(const overrides of [{covert:61,far:5,balance:90000},{swap:true,covert:7,far:30,balance:22}]) {
    assert.deepEqual(replay({...params,...overrides}),a);
  }
  const denied=replay({...params,standard:false});
  assert.equal(denied.trace.length,0);
  assert.equal(denied.reads.length,2);
  return a;
}
for(const [side,[mcv,yard,power,barracks,tank,rifle,factory,dock,ship]] of trees.entries()) {
  const initial=paired({
    frames:36,economy:{192:0},
    scenario:t=>({army:slots(1,1,t<6?mcv:yard,8,8),contacts:[]})
  });
  assert(initial.trace.some(([,cmd,,v,units])=>cmd===6 && v===0n && units.includes(1n)));
  assert(initial.trace.some(([,c,,v])=>c===9 && v===ty(power)));
  assert(initial.events.some(([,msg])=>msg==="SK side "+side));
  for(const enemy of trees) {
    const fixture=t=>({
      army:[...slots(1,1,yard,8,8),...slots(1,2,power,8,10),...slots(1,3,barracks,10,8),
            ...slots(1,4,factory,12,8),...slots(16,20,tank,37,30)],
      contacts:t<28?slots(1,401,enemy[4],40,32):t>=112?slots(1,412,enemy[4],40,33):[]
    });
    const r=paired({scenario:fixture,frames:172});
    const commands=r.trace.filter(([,cmd])=>cmd===3);
    assert(commands.some(([t,,target])=>t<28 && target===401n));
    assert(!commands.some(([t])=>t>=28&&t<112),"contact vanished");
    assert(commands.some(([t,,target])=>t>=112 && target===412n),"fresh contact token");
    const rifleTeam=t=>({
      army:[...slots(1,1,yard,8,8),...slots(1,2,barracks,9,12),...slots(42,25,rifle,33,25)],
      contacts:t<16?slots(3,401,enemy[5],35,26):[]
    });
    const line=paired({scenario:rifleTeam,frames:88});
    assert(line.events.some(([,m])=>m.startsWith("SK line ")));
    if(side!==0) assert(!line.trace.some(([,cmd])=>cmd===20),"basic rifle cannot deploy");
  }
  const shore=t=>({army:[...slots(1,1,yard,8,8), ...slots(1,8,dock,16,14),...slots(1,9,ship,23,22)],
    contacts:t>=80&&t<160?slots(1,450,trees[(side+1)%3][1],36,27):[]});
  const coast=paired({frames:225,scenario:shore, terrain:{
    find:conditions=>conditions.some(c=>c[0]===178)?[cell(25,25),cell(28,28)]:[],
    get:(_,key)=>{assert.equal(key,96);return 1;}
  }});
  assert(coast.trace.some(([,c,v,,ids])=>c===3 && v===450n && ids.includes(9n)));
}
console.log("Nine visibility pairings, all three MCV and power trees, non-deployer infantry and naval attack contracts passed.");
