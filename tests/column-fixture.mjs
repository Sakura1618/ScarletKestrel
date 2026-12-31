import {slots,replay} from "./callbacks.mjs";

export function contact(when,extra={},ore=true,{miners=1,barracks=2,front=true,refinery=true}={}) {
  return replay({frames:390,economy:{82:600,192:0},...extra,scenario:t=>({
    army:[...slots(1,1,"NACNST",8,8),...slots(1,2,"NAPOWR",11,9),
      ...slots(barracks,3,"NAHAND",11,13),...slots(1,5,"NAREFN",10,15),...slots(miners,6,"HARV",8,15),
      ...slots(1,7,"DOG",12,16),...slots(35,30,"E2",16,18)],
    contacts:[...slots(2,530,"E2",37,28),...slots(+front,540,"NALASR",32,29),
      ...slots(+refinery,545,"NAREFN",38,32),...slots(when(t),550,"HTNK",35,27),
      ...slots(Number(ore),557,"HARV",34,30)]
  })});
}
export const sales=x=>x.trace.filter(([,cmd])=>cmd===13);
