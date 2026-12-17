#import bevy_sprite::mesh2d_vertex_output::VertexOutput

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var scene:texture_2d<f32>;
// Rewritten by the renderer each frame, so the material itself never changes.
struct Resolve {
    // light preset, elapsed time, beam strength, logical pixels per unit
    state:vec4<f32>,
    // camera XZ, ambient firefly density, lightning strength
    offset:vec4<f32>,
    weather:vec4<f32>,
}
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var<storage, read> frame:Resolve;
fn hash(p:vec2<f32>)->f32{
    return fract(52.982*fract(dot(p,vec2(0.06711056,0.00583715))));
}
fn sample_at(p:vec2<i32>)->vec4<f32>{
    return textureLoad(scene,clamp(p,vec2(0),vec2<i32>(textureDimensions(scene))-1),0);
}
fn shaft(x:f32,center:f32,width:f32)->f32{
    return 1.-smoothstep(width*0.43,width,abs(x-center));
}

fn kink(y:f32,seed:f32)->f32{
    let i=floor(y);
    return mix(hash(vec2(i,seed)),hash(vec2(i+1.,seed)),fract(y))-0.5;
}

fn lightning(uv:vec2<f32>,x:f32,seed:f32,dims:vec2<f32>)->f32{
    let y=uv.y;
    let path=x+0.14*y+0.034*kink(32.*y,seed)+0.011*kink(102.*y,seed+7.);
    let fork=path-0.53*(y-0.086)+0.008*kink(85.*y,seed+5.);
    let branch=step(0.086,y)*(1.-smoothstep(0.11,0.21,y))*shaft(uv.x,fork,1.1/dims.x);
    let core=shaft(uv.x,path,1.6/dims.x)+0.28*shaft(uv.x,path,7./dims.x);
    return (core+0.67*branch)*(1.-smoothstep(0.06,0.27,y));
}

fn sunlight(pos:vec2<f32>,uv:vec2<f32>,t:f32)->f32{
    // Project the same direction as the 3D sun. Bands drift with the breeze.
    let x=pos.x-0.77*pos.y+0.12*sin(t*0.56+pos.x*0.22);
    let far=0.17*shaft(x,-6.9,0.58)+0.085*shaft(x,-6.12,0.19);
    let oak=0.14*shaft(x,-3.45,0.36)+0.25*shaft(x,-2.36,0.77)
           +0.16*shaft(x,-1.32,0.16)+0.063*shaft(x,-0.5,0.49);
    let open=0.24*shaft(x,1.05,0.86)+0.14*shaft(x,2.38,0.31)
            +0.082*shaft(x,2.99,0.14)+0.09*shaft(x,3.74,0.64);
    let water=0.19*shaft(x,6.52,0.5)+0.085*shaft(x,7.44,0.28);
    let fade=1.-smoothstep(-0.03,0.89,uv.y+0.052*sin(2.*x+t*0.2));
    return (far+oak+open+water)*fade*1.52+0.19*pow(1.-uv.y,3.)*smoothstep(0.19,1.,uv.x);
}

fn fireflies(pos:vec2<f32>,t:f32,amount:f32)->f32{
    let cell=floor(pos*0.72);
    if amount<1. && hash(cell+vec2(17.3,91.7))>=amount {return 0.;}
    let seed=hash(cell);
    let d=fract(pos*0.72)-vec2(0.5)-vec2(0.35*sin(5.3*seed+t*0.7),0.38*cos(t*0.53+31.*seed));
    let pulse=smoothstep(0.05,0.92,sin(t*1.6+seed*55.));
    let flake=abs(d)*frame.state.w/0.72;
    let core=step(max(flake.x,flake.y),0.61+seed*0.37);
    let glint=step(min(flake.x,flake.y),0.38)*step(max(flake.x,flake.y),1.81)*step(0.83,seed);
    return pulse*(max(core,glint)+0.22*exp(-dot(flake,flake)*0.12));
}

@fragment
fn fragment(in:VertexOutput)->@location(0) vec4<f32>{
    let dims=vec2<f32>(textureDimensions(scene))*0.5;
    let pixel=floor(in.uv*dims);
    let uv=(pixel+0.5)/dims;
    let origin=vec2<i32>(pixel)*2;
    let a=sample_at(origin);
    // Editor geometry keeps a crisp one-pixel silhouette in all lighting.
    if abs(a.a-0.25)<0.01 {return vec4(a.rgb,1.);}
    let b=sample_at(origin+vec2(1,0));
    let c=sample_at(origin+vec2(0,1));
    let d=sample_at(origin+vec2(1,1));
    // Keep fine strokes from the center sample. Other samples soften only
    // sub-pixel geometry, never the borders between adjacent output pixels.
    let avg=a*0.73+(b+c+d)*0.09;
    var col=pow(avg.rgb,vec3(1./2.2));
    let world=(pixel+0.5-dims*0.5)*vec2(1.,-1.)/frame.state.w+frame.offset.xy*vec2(1.,-0.6);
    let hero=a.a<0.31;
    let spark=a.a>0.31 && a.a<0.72;
    var neighbor=1.;
    var surround=vec3(0.);
    var glow=0.;
    let dirs=array<vec2<i32>,4>(vec2(2,0),vec2(0,2),vec2(-2,0),vec2(0,-2));
    for(var i=0u;i<4u;i++) {
        let q=sample_at(origin+dirs[i]);
        if abs(q.a-0.25)<0.01 {return vec4(0.012,0.016,0.028,1.);}
        surround+=q.rgb*0.25;
        neighbor=min(neighbor,q.a);
        let id=sample_at(origin+dirs[i]*3).a;
        glow+=select(0.,0.25,id>0.31 && id<0.72);
    }
    // Controlled local contrast keeps leaf and bark edges crisp in shade.
    col+=clamp((col-pow(surround,vec3(1./2.2)))*0.28,vec3(-0.046),vec3(0.037));
    if hero || spark {col=pow(a.rgb,vec3(1./2.2));}
    if !hero && neighbor<0.31 {col=vec3(0.185,0.119,0.158);}
    else if !spark && neighbor>0.31 && neighbor<0.72 {col=vec3(0.96,0.463,0.095);}
    if !spark {col+=glow*vec3(0.48,0.32,0.03);}

    let edge=dot(uv-0.5,uv-0.5);
    col*=1.-smoothstep(0.135,0.52,edge)*vec3(0.38,0.22,0.12);
    let t=frame.state.y;
    let visibility=clamp((a.a-0.76)/0.24,0.,1.);
    let storm=frame.weather.z;
    let rain=max(frame.weather.x,storm);
    let overcast=clamp(rain*1.1+frame.weather.y*0.78+frame.weather.w*0.73,0.,1.);
    let beams=frame.state.z*(1.-overcast)*sunlight(world,uv,t)*(0.23+0.85*visibility);
    col=mix(col,vec3(1.25,1.14,0.78),beams);
    if frame.offset.z>0. {
        var light=fireflies(world,t,frame.offset.z);
        if frame.offset.z>1. {
            light+=fireflies(world+vec2(37.4,61.8),t+3.7,frame.offset.z-1.);
        }
        col+=vec3(1.,0.91,0.52)*light*0.84*(1.-overcast);
    }
    if frame.state.x>1.5 {
        col=col*vec3(0.38,0.49,0.78)+vec3(0.031,0.032,0.105);
        if spark || hero {col+=avg.rgb*0.58;}
        col+=glow*vec3(0.64,0.36,0.05);
    } else if frame.state.x>0.5 {
        col=col*vec3(1.13,0.78,0.67)+vec3(0.073,0.014,0.07);
    }
    // Cool the shadows and soften sunlight as cloud cover increases.
    let luminance=dot(col,vec3(0.25,0.64,0.11));
    col=mix(col,vec3(luminance),overcast*0.16);
    col*=1.-storm*vec3(0.33,0.265,0.155)-rain*vec3(0.15,0.10,0.048);
    col+=overcast*vec3(0.004,0.016,0.038);
    if storm>0. && frame.offset.w>0. {
        let cycle=t*(0.059+storm*0.098);
        let seed=floor(cycle);
        let phase=(fract(cycle)-0.58*hash(vec2(seed,7.)))/(0.059+storm*0.098);
        if phase>0. && phase<0.92 {
            let second=max(phase-0.18,0.);
            let flash=storm*frame.offset.w*(exp(-phase*9.)+step(0.18,phase)*0.46*exp(-second*13.));
            let x=0.16+0.68*hash(vec2(seed,13.));
            let sky=1.-smoothstep(0.,0.87,length((uv-vec2(x,0.))*vec2(0.82,1.)));
            col+=flash*(0.2+0.38*sky)*vec3(0.71,0.79,1.);
            if !hero && !spark && uv.y<0.27 {
                col+=flash*lightning(uv,x,seed,dims)*vec3(0.75,0.87,1.);
            }
        }
    }
    // Resolve selection after lighting so it stays legible at night.
    let selection=vec3(1.0);
    if a.a < 0.06 {
        col=mix(col,selection,0.20+0.045*sin(t*3.0));
    } else if neighbor < 0.06 {
        col=selection;
    }
    col=floor(clamp(col,vec3(0.),vec3(1.))*31.+0.5)/31.;
    return vec4(pow(clamp(col,vec3(0.),vec3(1.)),vec3(2.2)),1.);
}
