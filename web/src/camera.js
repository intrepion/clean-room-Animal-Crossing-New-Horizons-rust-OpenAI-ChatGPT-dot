// Original cylindrical-ground perspective. Values describe our own camera, not a decoded commercial camera.
export const VIEWS=Object.freeze([
 Object.freeze({id:'island',label:'Island',pitch:52,distance:22,zoom:1,far:13}),
 Object.freeze({id:'vista',label:'Vista',pitch:31,distance:27,zoom:.90,far:8}),
 Object.freeze({id:'overhead',label:'Overhead',pitch:78,distance:24,zoom:.95,far:13})
]);
export const nextView=i=>(i+1)%VIEWS.length;
export function viewUnit(width,height){return Math.max(width/19,height/16);}
export function follow(current,target,elapsedMs) {
 const t=1-Math.exp(-Math.max(0,Math.min(100,elapsedMs))/116);
 const v=current+(target-current)*t;
 return Math.abs(v-target)<.0001?target:v;
}
export function project(x,z,y,cx,cz,width,height,view=VIEWS[0]){
 const u=viewUnit(width,height)*view.zoom,dx=x-cx,dz=z-cz;
 const pitch=view.pitch*Math.PI/180,sin=Math.sin(pitch),cos=Math.cos(pitch);
 const R=19,theta=Math.max(-1.1,Math.min(1.1,dz/R));
 const depth=R*Math.sin(theta),h=y+R*(Math.cos(theta)-1);
 const scale=view.distance/Math.max(view.distance*.45,view.distance-depth*cos-h*sin);
 return [width/2+dx*scale*u,height*.60+(depth*sin-h*cos)*scale*u,scale*view.zoom];
}
