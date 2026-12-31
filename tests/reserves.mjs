// Experimental C148. All state is synthetic and limited to a normal player.
import assert from "node:assert/strict";
import {contact,sales} from "./column-fixture.mjs";
const solid=contact(()=>2);
assert.equal(sales(solid).length,1);
assert.deepEqual(sales(solid)[0][4],[1n]);
assert.equal(sales(contact(()=>1)).length,0);
assert.equal(sales(contact(()=>2,{},false)).length,0);
assert.equal(sales(contact(()=>2,{economy:{82:7000,192:0}})).length,0);
assert.equal(sales(contact(t=>t<66?2:1)).length,0);
const reset=contact(t=>t>64&&t<100?1:2);
assert.equal(sales(reset).length,1);
assert(sales(reset)[0][0]>=184);
assert.deepEqual(solid,contact(()=>2,{covert:44,balance:11000,swap:true}));
assert.equal(contact(()=>2,{standard:false}).trace.length,0);
console.log("Sustained observed armor and supply checks are required for the one-way sale.");
