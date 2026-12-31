// A supply decision based on a sampled threat must still be justified at sale time.
import assert from "node:assert/strict";
import {contact as scenario,sales} from "./column-fixture.mjs";

const contact=(when,options={},ore=2,base={})=>scenario(when,options,ore,base);

const solid=contact(()=>2);
assert.equal(sales(solid).length,1);
const [[issued,,,,actors]]=sales(solid);
assert.deepEqual(actors,[1n]);
assert(issued>48);
assert.equal(sales(contact(()=>1)).length,0);
assert.equal(sales(contact(()=>2,{},0)).length,0);
assert.equal(sales(contact(()=>2,{},1)).length,0);
assert.equal(sales(contact(t=>t<issued?2:1)).length,0);
const interrupted=sales(contact(t=>t===issued?1:2));
assert.equal(interrupted.length,1);
assert(interrupted[0][0]>=issued+48);
for(const change of [{83:30},{82:7000},{192:1}])
  assert.equal(sales(contact(()=>2,{economy:{82:600,192:0,...change}})).length,0);
for(const settings of [{miners:0},{barracks:1},{front:false},{refinery:false}])
  assert.equal(sales(contact(()=>2,{},2,settings)).length,0);
assert.deepEqual(solid,contact(()=>2,{covert:9,balance:50000,swap:true}));
assert.equal(contact(()=>2,{standard:false}).trace.length,0);
console.log("Emergency funding requires uninterrupted visible armor through the sale, valid production and low funds.");
