struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};
@vertex fn vs(@location(0) position: vec3<f32>, @location(1) color: vec3<f32>) -> Vertex {
    return Vertex(vec4<f32>(position, 1.0), color);
}
@fragment fn fs(vertex: Vertex) -> @location(0) vec4<f32> {
    return vec4<f32>(vertex.color, 1.0);
}
