#import bevy_pbr::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput},
    view_transformations::{position_world_to_clip, position_world_to_view},
    shadows::fetch_directional_shadow,
}

// xy = traveler on the XZ plane, z = ordinary / player / selection, w = time
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> player: vec4<f32>;

// Wind strength, haze, studio floor and reference sampling mode.
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var<uniform> climate: vec4<f32>;

const GROUND = 1u;
const GRASS = 2u;
const LEAF = 3u;
const BARK = 4u;
const WATER = 5u;
const HERO = 6u;
const SPARK = 7u;
const PETAL = 8u;
const RIBBON = 9u;
const WOOD = 10u;
const FIREFLY = 11u;
const PETAL_FALL = 12u;
const RAIN = 13u;

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let matrix = mesh_functions::get_world_from_local(v.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(matrix, vec4(v.position,1.0));
    let kind = u32(v.uv.x);
    let tag = mesh_functions::get_tag(v.instance_index);
    let tint = vec3(1.0) - unpack4x8unorm(tag).rgb;
    let speed = f32(tag >> 24u) * 0.01;
    let time = select(player.w, player.w * speed, kind >= FIREFLY);
    if kind >= FIREFLY {
        let seed = v.uv.y;
        let phase = seed * 137.0 + time;
        var local = v.position;
        if kind == FIREFLY {
            local.x += 0.22*sin(phase*1.3);
            local.y += 0.25 + 0.21*sin(phase*1.7);
            local.z += 0.2*cos(phase);
        } else {
            let rain = kind == RAIN;
            let age = fract(seed + time * select(0.27,1.96,rain));
            local.y += (1.0-age-seed)*2.2;
            local.x += select(0.31*sin(phase*2.2),-0.34*age,rain);
        }
        p = mesh_functions::mesh_position_local_to_world(matrix, vec4(local,1.0));
    }
    if kind == GRASS || kind == LEAF {
        let wind = climate.x * (sin(p.x*1.1 + p.z*0.68 + time*2.7) + 0.42*sin(time*3.4 - p.z*2.3));
        if kind == GRASS {
            let away = p.xz-player.xy;
            let push = 1.0-smoothstep(0.13,0.82,length(away));
            p.x += v.uv.y * (wind*0.065 + away.x*push*0.8);
            p.y -= v.uv.y * push * 0.12;
            p.z += v.uv.y * away.y*push*0.8;
        } else {
            p.x += wind*0.029;
            p.y += wind*0.014;
        }
    }
    if kind == RIBBON {
        p.y += sin(time*5.5+v.position.x*5.3)*climate.x*0.12 * (-v.position.x-0.44);
    }
    out.position = position_world_to_clip(p.xyz);
    out.world_position = p;
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal,v.instance_index);
    out.color = vec4(v.color.rgb * tint, speed);
    out.uv = v.uv;
    return out;
}

fn hash(p:vec2<f32>)->f32{
    var t=fract(vec3(p.xyx)*vec3(0.1031,0.11369,0.13787));
    t+=dot(t,t.yzx+19.19);
    return fract((t.x+t.y)*t.z);
}
fn noise(p:vec2<f32>)->f32{
    let i=floor(p);
    let f=fract(p);
    let u=f*f*(3.0-2.0*f);
    return mix(mix(hash(i),hash(i+vec2(1.,0.)),u.x),
               mix(hash(i+vec2(0.,1.)),hash(i+vec2(1.,1.)),u.x),u.y);
}
fn bands(t:f32,n:f32)->f32{
    return floor(clamp(t,0.,1.)*n+0.5)/n;
}

fn grassland(p:vec2<f32>,path:f32)->vec3<f32>{
    let region = noise(p*1.08)*0.66 + noise(p*3.6)*0.34;
    let fleck = noise(p*vec2(6.6,13.4));
    let d = path + (region-0.5)*0.85 + (fleck-0.5)*0.34;
    if d<0.0 {
        var c=mix(vec3(0.78,0.53,0.30),vec3(1.,0.869,0.56),bands(region+0.32*fleck,4.));
        if d > -0.115 { c *= vec3(0.87,0.81,0.74); }
        return c;
    }
    return mix(vec3(0.36,0.635,0.235),vec3(0.724,0.845,0.292),bands(region+fleck*0.19-0.11,4.));
}

fn brook(p:vec2<f32>,bank:f32,t:f32)->vec3<f32>{
    let current = p*vec2(3.1,14.4)+vec2(0.25*sin(p.y*6.0+t),-t*1.05);
    let ripples = noise(current);
    let depth = smoothstep(0.,1.22,bank+0.24*(ripples-0.5));
    let reflected = noise(p*1.8+vec2(0.0,0.4*ripples));
    var c = mix(vec3(0.322,0.855,0.761),vec3(0.097,0.553,0.651),bands(depth*0.85+reflected*0.29,4.));
    if bank < 0.097 + 0.092*ripples { c = vec3(0.75,0.97,0.81); }
    if ripples>0.79 || noise(current*vec2(0.59,1.21)-t*0.3)>0.885 {
        c=mix(c,vec3(0.84,1.,0.97),0.86);
    }
    return c;
}

// Use a cool, shape-dependent bounce color for occluded surfaces.
// All palette math is done in perceptual space before writing linear RGB.
fn shade(c:vec3<f32>,light:f32)->vec3<f32>{
    let dark=c*vec3(0.39,0.59,0.76)+vec3(0.01,0.016,0.096);
    let sun=c*vec3(1.13,1.055,0.94)+vec3(0.033,0.016,0.006);
    return mix(dark,sun,bands(light,4.));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let kind=u32(round(in.uv.x));
    let p=in.world_position.xyz;
    let v=position_world_to_view(p);
    let n=normalize(in.world_normal);
    let t=player.w;
    let hero=kind==HERO || kind==RIBBON;
    let delta=p.xz-player.xy;
    // Open a dithered sightline when the character walks behind a trunk.
    let gap=length(vec2(delta.x,0.8*(p.y-0.89)-0.6*delta.y));
    if player.z<0.5 && !hero && kind!=GROUND && kind!=SPARK && delta.y>0.43 && gap<1.46 && p.y>0.38 {
        let grid=floor(vec2(p.x,0.8*p.y-0.6*p.z)*20.);
        if gap<0.93 || hash(grid)>smoothstep(0.93,1.46,gap){discard;}
    }

    let sun=normalize(vec3(0.82,1.,-0.44));
    let diffuse=dot(n,sun);
    let shadow=fetch_directional_shadow(0u,in.world_position,n,v.z);
    let projected=p.xz-sun.xz*p.y/sun.y;
    let breeze=vec2(0.085*sin(t*0.76+projected.y),0.047*cos(t+projected.x));
    let canopy=noise(projected*0.48+breeze)*0.63+noise(projected*1.95+breeze)*0.27+noise(projected*6.)*0.1;
    let dapple=smoothstep(0.36,0.47,canopy+0.02*p.y);
    let lit=shadow*(0.39+0.61*dapple);
    var color=in.color.rgb;
    var l=0.135+lit*(0.44+0.55*diffuse)+0.085*diffuse;
    // Sample sun visibility in the air between this surface and the viewer.
    // Encode it above the character and spark ID ranges for the beam pass.
    var tag=0.76+shadow*0.24;
    if climate.w>0.5 {
        var scatter=0.;
        for (var i=0u;i<10u;i++) {
            let distance=(f32(i)+0.5)*0.81;
            let air=in.world_position+vec4(0.,0.6,0.8,0.)*distance;
            scatter+=fetch_directional_shadow(0u,air,vec3(0.,1.,0.),v.z+distance);
        }
        tag=0.76+scatter*0.024;
    }
    if kind==GROUND {
        if climate.z>0.5 {
            let cell = abs(fract(p.xz+0.5)-0.5);
            color=mix(vec3(0.39,0.48,0.55),vec3(0.56,0.64,0.71),1.-step(0.034,min(cell.x,cell.y)));
        } else {color=grassland(p.xz,in.uv.y);}
        l=0.16+lit*0.77*clamp(0.32+diffuse,0.3,1.1);
    } else if kind==GRASS {
        color*=0.82+0.36*in.uv.y;
        l=0.04+lit*0.64+0.34*in.uv.y;
    } else if kind==LEAF {
        let coord=p.xz+vec2(0.51,-0.79)*p.y;
        let grain=noise(coord*4.)*0.69+noise(coord*10.)*0.31;
        l=0.08+0.2*n.y+(0.24+0.76*lit)*(0.36+0.49*diffuse)+(grain-0.5)*0.79;
        color = mix(color*vec3(0.39,0.81,1.27),color*vec3(1.1,1.,0.89),smoothstep(0.1,0.95,l));
        if grain>0.71 && n.y>0.12 {color+=vec3(0.092,0.072,0.047);}
    } else if kind==BARK || kind==WOOD {
        let coord=select(p.xz+vec2(0.3,1.)*p.y,vec2(p.x+p.z*0.72,p.y),kind==BARK);
        let streak=noise(coord*vec2(9.,1.55)+noise(coord*3.)*0.49);
        color*=0.77+bands(streak,4.)*0.4;
        l+=0.08;
    } else if kind==WATER {
        color=brook(p.xz,in.uv.y,t);
        l=0.31+shadow*0.5+0.11*dapple;
    } else if kind==PETAL {
        l=0.65+0.35*lit;
    }
    color=shade(color,l);
    if player.z<0.5 && p.y<0.31 && !hero {
        let contact=smoothstep(0.12,0.59,length(delta));
        color*=0.54+contact*0.46;
    }
    // A little aerial perspective behind the clearing.
    let mist=smoothstep(34.5,42.,-v.z);
    color=mix(color,vec3(0.35,0.65,0.64),mist*0.38*climate.y);
    let border=max(smoothstep(13.2,19.,abs(p.x)),smoothstep(10.,15.4,abs(p.z)));
    color=mix(color,vec3(0.047,0.153,0.191),border*0.66);
    if player.z>0.5 { tag=0.125; }
    if hero {
        tag=0.125;
        let level=0.52+0.43*dot(n,normalize(vec3(0.6,0.88,0.18)))+0.07*shadow;
        color=in.color.rgb*mix(vec3(0.66,0.635,0.74),vec3(1.11,1.059,1.05),bands(level,3.));
    }
    if kind==SPARK {
        color=in.color.rgb;
        tag=0.5;
    }
    if kind >= FIREFLY {
        color = in.color.rgb;
        if kind == FIREFLY {
            color *= 0.8 + 0.2*sin(t*in.color.a*3.1+in.uv.y*137.);
            tag=0.5;
        }
    }
    if player.z>1.5 { tag=0.02; }
    // The alpha channel carries pixel-outline IDs into the resolve pass.
    return vec4(pow(clamp(color,vec3(0.),vec3(1.)),vec3(2.2)),tag);
}
