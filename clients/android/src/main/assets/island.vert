#version 300 es
precision highp float;
layout(location=0) in vec3 position;
layout(location=1) in vec3 color;
uniform vec4 camera[4];
out vec3 tint;
void main(){
    vec4 view=camera[0],lens=camera[1],offset=camera[2],basis=camera[3];
    float c=basis.x,s=basis.y;
    vec3 p=vec3(c*position.x+s*position.z,position.y,-s*position.x+c*position.z)+offset.xyz;
    float theta=clamp((p.z-view.y)/19.0,-1.1,1.1);
    float depth=mix(19.0*sin(theta),p.z-view.y,offset.w);
    float h=p.y+19.0*(cos(theta)-1.0)*(1.0-offset.w);
    float d=lens.z,w=d-depth*lens.y-h*lens.x;
    float nearPlane=d*.32,farPlane=d*3.3;
    float z=farPlane/(farPlane-nearPlane)*w-farPlane*nearPlane/(farPlane-nearPlane);
    // GLES clip depth is -w..w, while the original wgpu camera uses 0..w.
    gl_Position=vec4((p.x-view.x)*view.z,-.2*w-(depth*lens.x-h*lens.y)*view.w,2.0*z-w,w);
    tint=color*lens.w;
}
