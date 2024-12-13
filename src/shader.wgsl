const sun = vec3<f32>(500, 300, 100);

struct CameraUniform {
    // view_pos: vec4<f32>,
    view_proj: mat4x4<f32>,
}

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) normal: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) position: vec3<f32>,
};

@vertex
fn vs_main(
    model: VertexInput,
) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = camera.view_proj * vec4<f32>(model.position, 1.0);
    out.color = model.color;
    out.normal = model.normal;
    out.position = model.position;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    var object_color = in.color;
    var light_color = vec3<f32>(0.9, 0.8, 0.7);
    
    // We don't need (or want) much ambient light, so this is fine
    var ambient_strength = 0.2;
    var ambient_color = light_color * ambient_strength;

    var normal = normalize(in.normal);
    var light_dir = normalize(sun - in.position);
    
    var diffuse_strength = max(dot(normal, light_dir), 0.0);
    var diffuse_color = light_color * diffuse_strength;

    return vec4<f32>((ambient_color + diffuse_color) * object_color.xyz, 1.0);
}
