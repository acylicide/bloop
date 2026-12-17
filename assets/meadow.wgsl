#import bevy_pbr::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput},
    view_transformations::{position_world_to_clip, position_world_to_view},
    shadows::fetch_directional_shadow,
}

// Everything that changes from frame to frame. It lives in a buffer the renderer
// rewrites each frame, so the material itself never changes.
struct Scene {
    // xy = traveler on the XZ plane, w = time
    player: vec4<f32>,
    // Wind strength, haze, studio floor and reference sampling mode.
    climate: vec4<f32>,
    weather: vec4<f32>,
    // Player floor, logical pixels per unit and the shelf thumbnail switch.
    view_info: vec4<f32>,
    walk_cycle: f32,
    tracks: array<vec4<f32>,32>,
    fires: array<vec4<f32>,8>,
    clearings: array<vec4<u32>,384>,
}

// x = ordinary / player / selection
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> role: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var<storage, read> scene: Scene;

const SOLID = 0u;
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
const BOOT = 14u;
const SNOW = 15u;
const CASCADE = 16u;
const FOAM = 17u;
const SPRAY = 18u;
const FLAME = 19u;
const EMBER = 20u;
const CANVAS = 21u;
const DIRT = 22u;
const ICE = 23u;
const GIZMO = 24u;

fn particle(kind: u32) -> bool {
    return kind >= FIREFLY && kind <= RAIN;
}

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let matrix = mesh_functions::get_world_from_local(v.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(matrix, vec4(v.position,1.0));
    let kind = u32(v.uv.x);
    let tag = mesh_functions::get_tag(v.instance_index);
    let tint = vec3(1.0) - unpack4x8unorm(tag).rgb;
    let speed = f32(tag >> 24u) * 0.01;
    let time = select(scene.player.w, scene.player.w * speed, particle(kind));
    if kind == SNOW && v.uv.y>0. {
        var compression=0.;
        for(var i=0u;i<32u;i++){
            let foot=scene.tracks[i];
            let d=p.xz-foot.xy;
            if dot(d,d)<0.04 && dot(foot.zw,foot.zw)>0.5 {
                compression=max(compression,1.-smoothstep(0.42,1.22,sole(d,foot.zw)));
            }
        }
        p.y-=0.076*compression;
    }
    if kind == CASCADE {
        let drop = smoothstep(1.35,4.7,v.uv.y);
        p += matrix[2] * (drop*0.036*sin(v.position.x*14.+v.uv.y*4.-time*9.));
        // The last row meets the brush waterline even on stretched cliffs.
        p.y = mix(p.y,-0.23,smoothstep(4.4,4.75,v.uv.y));
    }
    if kind == FOAM || kind == SPRAY {
        let size = length(matrix[0].xyz);
        p.y = -0.215 + v.position.y*size;
        if kind == FOAM {
            p.y += size*0.044*sin(time*5.2+v.position.x*11.+v.position.z*8.);
            p += matrix[2]*(0.052*sin(time*4.+v.position.x*8.));
        } else {
            let age = fract(v.uv.y+time*(1.12+0.69*fract(v.uv.y*27.)));
            p.y += size*age*(1.-age)*(0.65+1.54*fract(v.uv.y*31.));
            p += matrix[2]*(age*0.49)+matrix[0]*(age*0.26*sin(v.uv.y*46.));
        }
    }
    if kind == FLAME || kind == EMBER {
        var local = v.position;
        if kind == FLAME {
            let h = max(0.,local.y-0.26);
            let phase = time*8.3+local.x*7.+local.z*5.;
            local.y += h*(0.14*sin(phase)+0.085*sin(phase*1.67));
            local.x += h*h*(0.19*sin(phase*0.71)+scene.climate.x*0.12);
            local.z += h*0.075*cos(phase);
        } else {
            let age = fract(v.uv.y+time*(0.51+0.27*fract(v.uv.y*13.)));
            local.y += age*1.56;
            local.x += age*(scene.climate.x*0.32+0.17*sin(time*4.+v.uv.y*49.));
        }
        p = mesh_functions::mesh_position_local_to_world(matrix, vec4(local,1.));
    }
    if kind == BOOT {
        let step = sign(v.position.x) * select(0., scene.walk_cycle, role.x > 0.5 && role.x < 1.5);
        let local = v.position + vec3(0., 0.14 * max(step, 0.), 0.21 * step);
        p = mesh_functions::mesh_position_local_to_world(matrix, vec4(local, 1.));
    }
    if particle(kind) {
        let seed = v.uv.y;
        let phase = seed * 137.0 + time;
        var local = v.position;
        if kind == FIREFLY {
            local.x += 0.22*sin(phase*1.3);
            local.y += 0.25 + 0.21*sin(phase*1.7);
            local.z += 0.2*cos(phase);
        } else {
            let rain = kind == RAIN;
            let age = fract(seed + time * select(0.27,3.8+0.91*fract(seed*11.),rain));
            local.y += (1.0-age-seed)*2.2;
            local.x += select(0.31*sin(phase*2.2),scene.climate.x*0.16*(1.1-local.y),rain);
        }
        p = mesh_functions::mesh_position_local_to_world(matrix, vec4(local,1.0));
    }
    if kind == GRASS || kind == LEAF {
        let gust = scene.weather.z*(0.74+0.53*sin(time*1.7-p.x*0.72));
        let wind = scene.climate.x * (gust + sin(p.x*1.1 + p.z*0.68 + time*2.7) + 0.42*sin(time*3.4 - p.z*2.3));
        if kind == GRASS {
            let away = p.xz-scene.player.xy;
            let push = (1.0-smoothstep(0.13,0.82,length(away)))*(1.-smoothstep(0.55,1.,abs(p.y-scene.view_info.x)));
            p.x += v.uv.y * (wind*0.065 + away.x*push*0.8);
            p.y -= v.uv.y * push * 0.12;
            p.z += v.uv.y * away.y*push*0.8;
        } else {
            p.x += wind*0.029;
            p.y += wind*0.014;
        }
    }
    if kind == RIBBON {
        p.y += sin(time*5.5+v.position.x*5.3)*scene.climate.x*0.12 * (-v.position.x-0.44);
    }
    out.position = position_world_to_clip(p.xyz);
    if kind == GIZMO {
        // Let the selected object sit inside the ring. Offset the back arc
        // just enough to clear grass, and depth-test the upright through the model.
        if v.uv.y == 0. {
            if p.z < matrix[3].z-0.05 {
                out.position.z = position_world_to_clip(p.xyz+vec3(0.,0.18,0.24)).z;
            } else {
                // Reserve the near end of reversed depth for the grab points.
                out.position.z = mix(out.position.w, out.position.z, 0.02);
            }
        }
    }
    out.world_position = p;
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal,v.instance_index);
    out.color = vec4(v.color.rgb * tint, speed);
    if kind == CASCADE { out.color.a = v.position.x; }
    out.uv = v.uv;
    return out;
}

fn sole(delta:vec2<f32>,dir:vec2<f32>)->f32{
    let q=vec2(dot(delta,vec2(-dir.y,dir.x)),dot(delta,dir));
    let toe=length((q-vec2(0.,0.046))/vec2(0.099,0.113));
    let heel=length((q+vec2(0.,0.064))/vec2(0.081,0.086));
    return min(toe,heel);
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

fn dirt(p:vec2<f32>)->vec3<f32>{
    let soil=noise(p*1.6)*0.63+noise(p*5.4)*0.37;
    let grain=hash(floor(p*vec2(17.,25.)));
    var c=mix(vec3(0.47,0.255,0.17),vec3(0.825,0.576,0.35),bands(soil+0.24*(grain-0.5),5.));
    if grain<0.064 {c*=0.73;}
    if grain>0.965 {c+=vec3(0.16,0.14,0.12);}
    return c;
}

fn ice(p:vec2<f32>)->vec3<f32>{
    let frost=noise(p*1.3)*0.7+noise(p*5.2)*0.3;
    var c=mix(vec3(0.18,0.61,0.70),vec3(0.60,0.93,0.87),bands(frost,5.));
    // Thin fractures and diagonal bands of reflected sky stay fixed to the ice.
    let vein=abs(noise(p*2.15+frost*0.42)-0.47);
    let gleam=noise(vec2(p.x+p.y*0.65,p.y)*vec2(4.5,0.84));
    if vein<0.022 && frost<0.56 {c=mix(c,vec3(0.82,0.97,1.),0.65);}
    if gleam>0.72 {c+=vec3(0.15,0.09,0.06);}
    return c;
}

// Where painted dirt meets ice: x is the share of ice, y marks the rim along
// the shoreline. Noise must stay within KEEP in terrain/paint.rs.
fn thaw_line(p:vec2<f32>,thaw:f32)->vec2<f32>{
    let coast=(noise(p*2.3+7.4)-0.5)*0.78+(noise(p*5.3)-0.5)*0.42;
    let d=thaw+clamp(coast,-0.29,0.29)+(noise(p*vec2(10.2,13.6))-0.5)*0.2;
    return vec2(1.-smoothstep(-0.05,0.05,d),1.-smoothstep(0.09,0.17,abs(d)));
}

fn water_palette(depth:f32,reflected:f32)->vec3<f32>{
    return mix(vec3(0.322,0.855,0.761),vec3(0.097,0.553,0.651),bands(depth*0.85+reflected*0.29,4.));
}

fn brook(p:vec2<f32>,bank:f32,t:f32)->vec3<f32>{
    let current = p*vec2(3.1,14.4)+vec2(0.25*sin(p.y*6.0+t),-t*1.05);
    let ripples = noise(current);
    let depth = smoothstep(0.,1.22,bank+0.24*(ripples-0.5));
    let reflected = noise(p*1.8+vec2(0.0,0.4*ripples));
    var c = water_palette(depth,reflected);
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

// Sample world-space curtains along the orthographic view ray. A roof or
// tree occludes the layers behind it. The closest layer fades in at the
// surface and the far end of each ray fades out between slices.
fn precipitation(p:vec3<f32>,t:f32,wind:f32,rain:f32,snow:f32,base:vec3<f32>)->vec3<f32>{
    var c=base;
    let pixel=1./max(10.,scene.view_info.y);
    let slice=floor(p.z/2.2);
    for(var i=1;i<=5;i++){
        let k=slice+f32(i);
        let seed=hash(vec2(k,8.19));
        let z=k*2.2;
        let dz=z-p.z;
        let h=p.y+0.75*dz;
        let fade=smoothstep(0.,0.46,dz)*(1.-smoothstep(8.8,11.,dz))*(1.-smoothstep(6.5,10.,h));
        let drift=wind*(0.62+0.73*seed);
        if rain>0. {
            let speed=8.6+seed*4.8;
            let grid=vec2(p.x-drift*t+17.1*k,h+speed*t)*vec2(1.95,0.46);
            let id=floor(grid);
            let r=hash(id+17.4);
            let d=(fract(grid)-vec2(0.18+0.64*hash(id),0.17+0.66*hash(id+6.32)))/vec2(1.95,0.46);
            let width=max(0.009+seed*0.006,pixel*0.56);
            let len=0.125+0.18*hash(id+37.);
            let streak=(1.-smoothstep(width*0.45,width*1.35,abs(d.x+d.y*drift/speed)))
                *(1.-smoothstep(0.32*len,len,abs(d.y)))*(0.8-0.2*d.y/len);
            if r<rain*0.82 {
                c=mix(c,vec3(0.84,0.93,1.),clamp(streak,0.,1.)*fade*(0.49+seed*0.38));
            }
        }
        if snow>0. {
            let gust=drift*(t*0.56+0.17*sin(t*1.2+seed*6.));
            let grid=vec2(p.x-gust+13.8*k,h+(0.67+seed*0.72)*t)*vec2(1.26,1.);
            let id=floor(grid);
            let r=hash(id+8.94);
            let phase=t*(1.34+seed)+r*47.;
            let d=fract(grid)-vec2(0.23+0.54*hash(id)+0.15*sin(phase),0.16+0.68*hash(id+3.1)+0.064*cos(phase));
            let size=max(pixel*0.67,0.012+0.028*seed)*(0.75+0.55*hash(id+6.));
            let flake=1.-smoothstep(size*0.63,size*1.24,length(d)*0.8);
            if r<snow*0.69 {
                c=mix(c,vec3(0.96,0.985,1.),flake*fade*(0.61+seed*0.38));
            }
        }
    }
    return c;
}

fn raindrops(p:vec2<f32>,t:f32,rain:f32,water:bool)->f32{
    let grid=p*select(2.9,1.84,water);
    let id=floor(grid);
    let cycle=t*select(4.5,2.4,water)+hash(id);
    let seed=id+floor(cycle)*13.2;
    if hash(seed+3.)>rain*0.59 {return 0.;}
    let age=fract(cycle);
    let d=fract(grid)-vec2(0.32+0.36*hash(seed),0.32+0.36*hash(seed+9.));
    let radius=age*select(0.19,0.34,water);
    let edge=abs(length(d)-radius);
    return (1.-age)*(1.-smoothstep(0.013,0.075,edge));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let kind=u32(round(in.uv.x));
    let p=in.world_position.xyz;
    let v=position_world_to_view(p);
    let n=normalize(in.world_normal);
    if kind==GIZMO {
        let light=0.78+0.32*n.y-0.18*n.x;
        let base=mix(in.color.rgb,vec3(1.,0.97,0.64),in.color.a*0.78);
        let color=clamp(base*light+vec3(0.10)*max(0.,n.y),vec3(0.),vec3(1.));
        return vec4(pow(color,vec3(2.2)),0.25);
    }
    let t=scene.player.w;
    if in.color.a==0. && (kind==GRASS || kind==PETAL || (kind==SOLID && in.uv.y<0.)) {
        let cell=vec2<i32>(floor(p.xz*4.+vec2(128.,96.)));
        if all(cell>=vec2(0i)) && all(cell<vec2(256i,192i)) {
            let bit=u32(cell.y*256+cell.x);
            if (scene.clearings[bit/128u][(bit/32u)%4u] & (1u<<(bit%32u))) != 0u { discard; }
        }
    }
    let hero=kind==HERO || kind==RIBBON || kind==BOOT;
    let ground=kind==GROUND || kind==DIRT || kind==ICE;
    let delta=p.xz-scene.player.xy;
    // Open a dithered sightline when the character walks behind a trunk.
    let gap=length(vec2(delta.x,0.8*(p.y-scene.view_info.x-0.89)-0.6*delta.y));
    let in_front=0.8*delta.y + 0.6*(p.y-scene.view_info.x-0.89);
    let overhead=p.y>scene.view_info.x+1.68 && delta.y > -0.63;
    if role.x<0.5 && !hero && !ground && kind!=SNOW && kind!=SPARK && (in_front>0.34 || overhead) && gap<1.46 && p.y>scene.view_info.x+0.38 {
        let grid=floor(vec2(p.x,0.8*p.y-0.6*p.z)*20.);
        if gap<0.93 || hash(grid)>smoothstep(0.93,1.46,gap){discard;}
    }

    let sun=normalize(vec3(0.82,1.,-0.44));
    let diffuse=dot(n,sun);
    let shadow=fetch_directional_shadow(0u,in.world_position,n,v.z);
    let projected=p.xz-sun.xz*p.y/sun.y;
    let breeze=vec2(0.085*sin(t*0.76+projected.y),0.047*cos(t+projected.x));
    let canopy=noise(projected*0.48+breeze)*0.63+noise(projected*1.95+breeze)*0.27+noise(projected*6.)*0.1;
    // Shelf thumbnails sit outside the meadow, so they get open sky.
    let thumbnail=scene.view_info.z>0.5;
    let dapple=select(smoothstep(0.36,0.47,canopy+0.02*p.y),1.,thumbnail);
    let rain=max(scene.weather.x,scene.weather.z);
    let cloud=clamp(rain*0.85+scene.weather.y*0.59+scene.weather.w*0.31,0.,1.);
    let lit=mix(shadow*(0.39+0.61*dapple),0.27+0.26*shadow,cloud);
    var color=in.color.rgb;
    var l=0.135+lit*(0.44+0.55*diffuse)+0.085*diffuse;
    // Sample sun visibility in the air between this surface and the viewer.
    // Encode it above the character and spark ID ranges for the beam pass.
    var tag=0.76+shadow*0.24;
    if scene.climate.w>0.5 {
        var scatter=0.;
        for (var i=0u;i<10u;i++) {
            let distance=(f32(i)+0.5)*0.81;
            let air=in.world_position+vec4(0.,0.6,0.8,0.)*distance;
            scatter+=fetch_directional_shadow(0u,air,vec3(0.,1.,0.),v.z+distance);
        }
        tag=0.76+scatter*0.024;
    }
    if ground {
        // Dirt and ice cells are fully covered. Other cells feather them in.
        var cover=1.;
        if kind==GROUND {
            cover=0.;
            if in.color.b-1.>0.08 {
                cover=smoothstep(0.24,0.39,in.color.b-1.+(noise(p.xz*10.)-0.5)*0.24);
            }
            if scene.climate.z>0.5 && in.color.g>0.5 {
                let cell = abs(fract(p.xz+0.5)-0.5);
                color=mix(vec3(0.39,0.48,0.55),vec3(0.56,0.64,0.71),1.-step(0.034,min(cell.x,cell.y)));
            } else {color=grassland(p.xz,in.uv.y);}
        }
        l=0.16+lit*0.77*clamp(0.32+diffuse,0.3,1.1);
        if cover>0. {
            let line=thaw_line(p.xz,(in.color.g-round(in.color.g))*4.);
            // Damp soil and a pale frozen lip keep the edge crisp.
            let soil=dirt(p.xz)*mix(vec3(1.),vec3(0.72,0.75,0.82),line.y);
            let frozen=mix(ice(p.xz),vec3(0.86,0.97,1.),line.y*0.6);
            color=mix(color,mix(soil,frozen,line.x),cover);
            l=mix(l,0.36+l*0.69,cover*line.x);
        }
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
        if in.color.r<1. {
            let ripple=noise(p.xz*7.4+t*0.62);
            let dist=in.color.r+0.076*(ripple-0.5);
            let rings=smoothstep(0.82,0.98,sin(dist*28.-t*6.7));
            let bubbles=1.-smoothstep(0.08,0.39,dist+ripple*0.11);
            let wake=clamp(bubbles+rings*(1.-in.color.r)*smoothstep(0.22,0.61,ripple),0.,1.);
            color=mix(color,vec3(0.82,1.,0.93),wake);
            l+=wake*0.32;
        }
    } else if kind==CASCADE {
        let x=in.color.a;
        let flow=in.uv.y;
        let lane=noise(vec2(x*8.,flow*0.49-t*0.94));
        let streak=noise(vec2(x*24.+lane*0.86,flow*2.15-t*6.8));
        let depth=0.22+lane*0.64;
        color=water_palette(depth,streak)*in.color.rgb;
        let lip=1.-smoothstep(0.,0.22,abs(flow-1.6)+0.14*lane);
        let froth=smoothstep(3.83,4.8,flow+streak*0.35);
        let strands=bands(smoothstep(0.57,0.90,streak*0.84+lane*0.16),4.);
        color=mix(color,vec3(0.85,1.,0.95),clamp(0.66*lip+froth+0.73*strands,0.,1.));
        l=0.53+shadow*0.32+0.09*dapple;
    } else if kind==PETAL {
        l=0.65+0.35*lit;
    }
    color=shade(color,l);
    if kind==SNOW || (ground && in.color.r<0.99) {
        let soil=color;
        let grain=hash(floor(p.xz*32.));
        let powder=noise(p.xz*2.1)*0.58+noise(p.xz*6.6)*0.42;
        let light=bands(0.08+lit*0.64+diffuse*0.16+(powder-0.5)*0.25,6.);
        color=mix(vec3(0.54,0.68,0.85),vec3(1.,0.99,0.965),light);
        color+=0.041*bands(grain,3.);
        if grain>0.986 && lit>0.6 {color+=0.13;}
        if ground {
            // Feather snow into neighboring cells in small uneven clumps.
            let coverage=1.-in.color.r+(noise(p.xz*12.)-0.5)*0.28;
            color=mix(soil,color,smoothstep(0.19,0.31,coverage));
        }
    }
    if kind==SNOW {
        var dent=0.;
        var rim=0.;
        for(var i=0u;i<32u;i++){
            let foot=scene.tracks[i];
            let d=p.xz-foot.xy;
            if dot(d,d)<0.04 && dot(foot.zw,foot.zw)>0.5 {
                let r=sole(d,foot.zw);
                dent=max(dent,(1.-smoothstep(0.67,1.,r))*(0.31+dot(d,vec2(0.88,-0.77))));
                rim=max(rim,0.12*(1.-smoothstep(0.,0.25,abs(r-1.04))));
            }
        }
        color=color*(1.-dent*vec3(1.,0.82,0.55))+rim;
    }
    if kind==FOAM || kind==SPRAY {
        let bubbles=noise(p.xz*15.+vec2(0.,-t*3.1));
        color=mix(vec3(0.39,0.80,0.79),in.color.rgb,bands(0.53+0.29*n.y+0.38*bubbles,4.));
    }
    if role.x<0.5 && abs(p.y-scene.view_info.x)<0.31 && !hero {
        let contact=smoothstep(0.12,0.59,length(delta));
        color*=0.54+contact*0.46;
    }
    // A little aerial perspective behind the clearing.
    let mist=smoothstep(34.5,42.,-v.z);
    color=mix(color,vec3(0.35,0.65,0.64),mist*0.38*scene.climate.y);
    let border=select(max(smoothstep(13.2,19.,abs(p.x)),smoothstep(10.,15.4,abs(p.z))),0.,thumbnail);
    color=mix(color,vec3(0.047,0.153,0.191),border*0.66);
    if role.x>0.5 { tag=0.125; }
    if hero {
        tag=0.125;
        let level=0.52+0.43*dot(n,normalize(vec3(0.6,0.88,0.18)))+0.07*shadow;
        color=in.color.rgb*mix(vec3(0.66,0.635,0.74),vec3(1.11,1.059,1.05),bands(level,3.));
    }
    if kind==SPARK {
        color=in.color.rgb;
        tag=0.5;
    }
    if particle(kind) {
        color = in.color.rgb;
        if kind == FIREFLY {
            color *= 0.8 + 0.2*sin(t*in.color.a*3.1+in.uv.y*137.);
            tag=0.5;
        }
    }
    if rain>0. && n.y>0.56 && (kind==WATER || ground || kind==WOOD || kind==SOLID || kind==CANVAS) {
        let wet=rain*smoothstep(0.21,0.86,noise(p.xz*2.2));
        if kind!=WATER {color*=1.-wet*vec3(0.21,0.16,0.09);}
        let splash=raindrops(p.xz,t,rain,kind==WATER);
        color=mix(color,vec3(0.78,0.93,0.97),splash*select(0.48,0.84,kind==WATER));
    }
    if scene.weather.y>0. && (kind==LEAF || kind==WOOD || kind==SOLID || kind==GRASS || ground) {
        // A light dusting on exposed upper faces. Only painted snow is deep
        // enough to change the walkable surface and hold impressions.
        let up=select(smoothstep(0.31,0.94,n.y),in.uv.y,kind==GRASS);
        let cover=noise(p.xz*2.7+p.y)*0.64+noise(p.xz*9.1)*0.36;
        let dust=smoothstep(0.89,1.15,cover+scene.weather.y*0.68)*up;
        let frost=mix(vec3(0.54,0.70,0.85),vec3(0.97,0.98,1.),lit);
        color=mix(color,frost,dust*scene.weather.y*select(0.6,0.96,kind==LEAF || kind==WOOD));
    }
    // Tent canvas sheds snow. Only wood and solids receive painted snow.
    if (kind==WOOD || kind==SOLID) && in.uv.y>0. {
        let grains = noise(p.xz*6.4+p.y)*0.34 + noise(p.xz*2.7)*0.23;
        let cover = smoothstep(0.74,0.96,in.uv.y*(0.29+max(0.,n.y)*0.61)+grains);
        let frost = mix(vec3(0.56,0.70,0.86),vec3(1.,0.99,0.97),lit);
        color=mix(color,frost,cover*smoothstep(0.04,0.54,n.y)*0.94);
    }
    for (var i=0u;i<8u;i++) {
        let fire=scene.fires[i];
        if fire.w<=0. { break; }
        let d=(fire.xyz-p.xyz)/fire.w;
        let falloff=max(0.,1.-dot(d,d)*0.146);
        let flicker=0.91+0.06*sin(t*9.4+fire.x)+0.03*cos(t*13.7);
        let facing=0.28+0.72*max(0.,dot(n,d)*inverseSqrt(0.05+dot(d,d)));
        color+=vec3(0.55,0.228,0.043)*falloff*falloff*facing*flicker;
    }
    if kind==FLAME || kind==EMBER {
        color = in.color.rgb;
        if kind==FLAME {
            color=mix(color,vec3(1.,0.97,0.48),0.69*smoothstep(0.25,0.82,n.y));
        }
        tag=0.5;
    }
    if scene.weather.w>0. {
        let drift=vec2(t*scene.climate.x*0.18,t*0.038);
        let bankMist=noise(p.xz*0.29-drift)*0.66+noise(p.xz*0.66-drift*1.43)*0.34;
        let low=1.-smoothstep(0.,3.7,p.y+0.86-1.82*bankMist);
        let depth=smoothstep(21.,41.,-v.z);
        let density=scene.weather.w*(depth*1.38+low*bankMist*0.72)*smoothstep(17.,31.,-v.z);
        let fog=mix(vec3(0.74,0.84,0.87),vec3(0.56,0.67,0.74),rain);
        color=mix(color,fog,(1.-exp(-density))*select(1.,0.44,hero));
    }
    if rain>0. || scene.weather.y>0. {
        color=precipitation(p,t,scene.climate.x*(1.65+scene.weather.z*1.52),rain,scene.weather.y,color);
    }
    if role.x>1.5 { tag=0.02; }
    // The alpha channel carries pixel-outline IDs into the resolve pass.
    return vec4(pow(clamp(color,vec3(0.),vec3(1.)),vec3(2.2)),tag);
}
