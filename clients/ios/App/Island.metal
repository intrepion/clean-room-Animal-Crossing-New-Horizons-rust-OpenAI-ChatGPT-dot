#include <metal_stdlib>
using namespace metal;

// Same original native 24-byte vertex and 64-byte camera packet as Rust/WGPU.
struct Vertex { packed_float3 position; packed_float3 color; };
struct Camera { float4 view; float4 lens; float4 offset; float4 basis; };
struct Out { float4 position [[position]]; float3 tint; };
vertex Out islandVertex(uint index [[vertex_id]],
                        device const Vertex *vertices [[buffer(0)]],
                        constant Camera &camera [[buffer(1)]]) {
    float3 position=float3(vertices[index].position);
    float3 color=float3(vertices[index].color);
    float c=camera.basis.x,s=camera.basis.y;
    float3 p=float3(c*position.x+s*position.z,position.y,-s*position.x+c*position.z)+camera.offset.xyz;
    float theta=clamp((p.z-camera.view.y)/19.0,-1.1,1.1);
    float depth=mix(19.0*sin(theta),p.z-camera.view.y,camera.offset.w);
    float h=p.y+19.0*(cos(theta)-1.0)*(1.0-camera.offset.w);
    float d=camera.lens.z,w=d-depth*camera.lens.y-h*camera.lens.x;
    float nearPlane=d*.32,farPlane=d*3.3;
    float z=farPlane/(farPlane-nearPlane)*w-farPlane*nearPlane/(farPlane-nearPlane);
    Out out;
    out.position=float4((p.x-camera.view.x)*camera.view.z,-.2*w-(depth*camera.lens.x-h*camera.lens.y)*camera.view.w,z,w);
    out.tint=color*camera.lens.w;
    return out;
}
fragment float4 islandFragment(Out in [[stage_in]]) { return float4(in.tint,1.0); }
