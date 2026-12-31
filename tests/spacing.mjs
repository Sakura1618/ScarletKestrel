// Experimental C140. A close vehicle after an actual screening position.
import {replay,slots} from "./callbacks.mjs";
import assert from "node:assert/strict";
const sample=(powered=false,near=true,overrides={})=>replay({
  frames:192,...overrides,scenario:t=>({
    army:[...slots(1,1,"NACNST",8,8),...slots(1,2,"NAHAND",10,12),
          ...slots(1,3,"DOG",11,11),...slots(32,20,"E2",26,27)],
    contacts:[...slots(3,520,"E2",38,28),...slots(1,540,"NALASR",37,30),
              ...(powered?slots(1,545,"NAPOWR",43,33):[]),
              ...(t>=28&&t<80?slots(1,560,"HTNK",near?28:50,29):[])]
  })});
const scatter=r=>r.trace.filter(([,cmd])=>cmd===23);
const full=sample();
const wave=scatter(full);
assert(wave.length>0);
assert(wave.every(([t,,,,ids])=>t>=28&&t<80&&ids.every(id=>id>=20n&&id<52n)));
assert.deepEqual(full,sample(false,true,{covert:22,swap:true,balance:13000}));
assert.equal(scatter(sample(true)).length,0);
assert.equal(scatter(sample(false,false)).length,0);
assert.equal(sample(false,true,{standard:false}).trace.length,0);
console.log("A close, currently visible vehicle is required to scatter a covered Soviet column.");
