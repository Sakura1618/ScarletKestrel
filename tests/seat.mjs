// Standard ground opening regression. Fleet-first variants have a different opening.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import {bytes,replay,ty} from "./callbacks.mjs";
export {cell,slots,ty,replay} from "./callbacks.mjs";

for(const visible of [0,1,2,6]) {
  const a=replay({visible});
  for(const v of [{covert:16},{covert:3,far:12,balance:99999},{balance:2500},{swap:true}]){
    const b=replay({visible,...v});
    assert.deepEqual(b.trace,a.trace);
    assert.deepEqual(b.events,a.events);
  }
  const seen=tag=>a.events.some(([_,msg])=>msg.startsWith("SK "+tag));
  assert.equal(seen("line "),visible>=2);
  assert.equal(seen("regroup"),visible>=2);
  assert.equal(seen("withdraw"),visible>=2);
  assert.equal(seen("assembled"),visible>=2);
  assert.equal(a.trace.filter(v=>v[1]===9 && v[3]===ty("E1")).length,visible>=2?29:10);
  assert(a.trace.some(([t,c])=>t===4 && c===(visible>=2?0:4)));
  console.log({visible,orders:a.trace.length,events:a.events.length,consistent:true});
}
const refused=replay({standard:false});
assert.equal(refused.trace.length,0);
assert.equal(refused.reads.length,2);
console.log("Nonstandard seat inactive. SHA-256",createHash("sha256").update(bytes).digest("hex"));
