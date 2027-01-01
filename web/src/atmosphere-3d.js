// Original daylight and forecast parameters. No image assets, timers, or simulation effects.
const daylight=[.60,.87,1,.79];
const fogColors=[[.25,.36,.51],[.75,.72,.67],[.66,.84,.82],[.70,.58,.66]];
const forecast=[1,.88,.74,.91];
const hazeLevels=[.30,.45,.66,.54];
export function islandAtmosphere(phase,weather){
 const base=fogColors[phase]??fogColors[2],cloud=weather===2?[.43,.55,.65]:[.73,.82,.87];
 const skyBlend=[0,.25,.55,.36][weather]??0;
 return {ambient:(daylight[phase]??1)*(forecast[weather]??1),
  fog:base.map((v,i)=>v*(1-skyBlend)+cloud[i]*skyBlend),
  haze:hazeLevels[weather]??hazeLevels[0],skyBlend};
}
