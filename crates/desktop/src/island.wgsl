// Original rolling-ground perspective shared conceptually with the browser.
struct Camera{view:vec4<f32>, lens:vec4<f32>, offset:vec4<f32>, basis:vec4<f32>}
@group(0) @binding(0) var<uniform> camera:Camera;
struct Out{@builtin(position) p:vec4<f32>, @location(0) color:vec3<f32>}
@vertex fn vs(@location(0) position:vec3<f32>,@location(1) color:vec3<f32>)->Out{
 let c=camera.basis.x;let s=camera.basis.y;
 let local=vec3<f32>(c*position.x+s*position.z,position.y,-s*position.x+c*position.z);
 let p=local+camera.offset.xyz;
 let theta=clamp((p.z-camera.view.y)/19.,-1.1,1.1);
 let depth=mix(19.*sin(theta),p.z-camera.view.y,camera.offset.w);let h=p.y+19.*(cos(theta)-1.)*(1.0-camera.offset.w);
 let d=camera.lens.z;let w=d-depth*camera.lens.y-h*camera.lens.x;
 let near=d*.32;let far=d*3.3;let z=far/(far-near)*w-far*near/(far-near);
 var out:Out;out.p=vec4<f32>((p.x-camera.view.x)*camera.view.z,-.2*w-(depth*camera.lens.x-h*camera.lens.y)*camera.view.w,z,w);out.color=color*camera.lens.w;return out;
}
@fragment fn fs(input:Out)->@location(0) vec4<f32>{return vec4<f32>(input.color,1.);}
