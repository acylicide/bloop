#import bevy_sprite::mesh2d_vertex_output::VertexOutput

// Shelf thumbnails rendered at twice the logical resolution on a clear background.
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var scene:texture_2d<f32>;

fn sample_at(p:vec2<i32>)->vec4<f32>{
    return textureLoad(scene,clamp(p,vec2(0),vec2<i32>(textureDimensions(scene))-1),0);
}

fn covered(p:vec2<i32>)->bool{
    return sample_at(p).a>0.01;
}

@fragment
fn fragment(in:VertexOutput)->@location(0) vec4<f32>{
    let dims=vec2<f32>(textureDimensions(scene))*0.5;
    let pixel=floor(in.uv*dims);
    let origin=vec2<i32>(pixel)*2;
    let a=sample_at(origin);
    if a.a<=0.01 {
        // A one-pixel outline, like the Traveler's in play, keeps objects legible on any tile.
        let dirs=array<vec2<i32>,4>(vec2(2,0),vec2(0,2),vec2(-2,0),vec2(0,-2));
        for(var i=0u;i<4u;i++) {
            if covered(origin+dirs[i]) {
                return vec4(pow(vec3(0.185,0.119,0.158),vec3(2.2)),1.);
            }
        }
        return vec4(0.);
    }
    // Soften sub-pixel detail from the other samples, as the scene resolve does.
    var color=a.rgb*0.73;
    var weight=0.73;
    let others=array<vec2<i32>,3>(vec2(1,0),vec2(0,1),vec2(1,1));
    for(var i=0u;i<3u;i++) {
        let q=sample_at(origin+others[i]);
        if q.a>0.01 {
            color+=q.rgb*0.09;
            weight+=0.09;
        }
    }
    return vec4(color/weight,1.);
}
