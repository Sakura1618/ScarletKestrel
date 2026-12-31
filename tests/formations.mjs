// Feed only normal player observations into an independent copy of the real guest.
import assert from "node:assert/strict";
import {replay,slots} from "./callbacks.mjs";

const log=(r,name)=>r.events.filter(([,m])=>m.startsWith("SK "+name+" "));
const first=(r,name)=>log(r,name)[0]?.[0];
const wave=(r)=>first(r,"assault");
const shifted={covert:27,balance:96000,swap:true};
function column(cover,power,industry,options={}) {
  return replay({frames:305,...options,scenario:t=>({
    army:[...slots(1,1,"NACNST",8,8),...slots(1,2,"NAHAND",12,9),
          ...slots(1,3,"DOG",11,13),...slots(t<72?15:t<150?22:31,30,"E2",14,12)],
    contacts:[...slots(4,500,"E2",41,32),...slots(+cover,510,"NALASR",37,29),
              ...slots(+power,520,"NAPOWR",44,31),...slots(+industry,530,"NAREFN",43,35)]
  })});
}
const protectedSite=column(true,false,true);
assert.deepEqual(protectedSite,column(true,false,true,shifted));
assert.equal(log(protectedSite,"protected_factory").length,1);
assert(wave(protectedSite)>=150);
for(const result of [column(true,true,true),column(false,false,true)]){
  assert.equal(log(result,"protected_factory").length,0);
  assert(wave(result)<150);
}
const bare=column(true,false,false);
assert.equal(log(bare,"protected_factory").length,0);
assert(wave(bare)>=150);
assert.equal(column(true,false,true,{standard:false}).trace.length,0);

function town({building="CAARMY01",neutral=false,miners=false,plant=false,gun=false,foes=4,firstSeen=0,...options}={}) {
  return replay({frames:360,...options,scenario:t=>{
    const site=t<140?slots(1,560,building,38,32):[];
    const ready=t>=firstSeen&&t<170;
    return {
      army:[...slots(1,1,"YACNST",8,8),...slots(1,2,"YABRCK",11,8),...slots(1,3,"BRUTE",10,12),
            ...slots(t<73?14:t<115?25:t<144?26:t<225?31:46,30,"INIT",14,11)],
      contacts:[...slots(foes,500,"E2",44,34),...(!neutral?site:[]),
                ...slots(+(miners&&ready),563,"HARV",41,29),...slots(+(plant&&ready),566,"NAWEAP",44,30),
                ...slots(+(gun&&ready),569,"NALASR",35,32)],
      neutral:neutral?site:[]
    };
  }});
}
const ordinary=town(),mine=town({miners:true}),industrial=town({plant:true,gun:true});
const decisions=r=>log(r,"defended_economy").map(([,m])=>m.split(" ").slice(2).map(Number));
assert(wave(ordinary)<144);
assert.deepEqual(decisions(ordinary),[[25,0,0]]);
for(const r of [mine,industrial]) assert.deepEqual(decisions(r),[[25,1,0]]);
assert(wave(mine)>=144);
assert.equal(log(mine,"muster").length,1);
assert(wave(industrial)>=115&&wave(industrial)<144);
assert.equal(log(industrial,"factory_raid").length,1);
assert.equal(log(industrial,"muster").length,0);
assert.deepEqual(industrial,town({plant:true,gun:true,...shifted}));
const both=town({miners:true,plant:true,gun:true});
assert.equal(log(both,"factory_raid").length,0);
assert(wave(both)>=144);
assert.deepEqual(mine,town({miners:true,...shifted}));
assert.deepEqual(decisions(town({miners:true,firstSeen:125})),[[25,0,0]]);
assert.deepEqual(decisions(town({plant:true})),[[25,0,0]]);
const mass=town({foes:35});
assert.deepEqual(decisions(mass),[[25,0,44]]);
assert(wave(mass)>=225);
for(const r of [town({neutral:true}),town({building:"NAWALL"}),town({building:"CAOILD"})]) {
  assert.equal(log(r,"sheltered").length,0);
  assert.deepEqual(decisions(r),[]);
}
assert.equal(town({miners:true,standard:false}).trace.length,0);
console.log("Soviet and Yuri formations respond once to visible screens, occupied towns, industrial assets and troop strength.");
