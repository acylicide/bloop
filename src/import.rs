//! Decode on a worker, without resolving any external paths from an asset.
use crate::geometry::{Batch, PETAL};
use bevy::prelude::*;
use image::ImageReader;
use std::io::Cursor;

pub const MAX_BYTES: usize = 16 * 1024 * 1024;
const MAX_TRIANGLES: usize = 300_000;

pub struct Decoded {
    pub mesh: Mesh,
    pub bounds: Vec3,
}

#[derive(Default)]
struct Model {
    batch: Batch,
    min: Vec3,
    max: Vec3,
    count: usize,
}
impl Model {
    fn face(&mut self, p: [Vec3; 3], colors: [Vec3; 3]) -> Result<(), String> {
        if self.count >= MAX_TRIANGLES {
            return Err("Mesh exceeds 300,000 triangles".into());
        }
        if p.iter()
            .chain(&colors)
            .any(|v| !v.is_finite() || v.abs().max_element() > 1e9)
        {
            return Err("Invalid vertex".into());
        }
        let Some(n) = (p[1] - p[0]).cross(p[2] - p[0]).try_normalize() else {
            return Ok(());
        };
        if self.count == 0 {
            self.min = p[0];
            self.max = p[0];
        }
        self.count += 1;
        for v in p {
            self.min = self.min.min(v);
            self.max = self.max.max(v);
        }
        self.batch.colored_triangle(p, n, colors);
        Ok(())
    }
    fn finish(mut self) -> Result<Decoded, String> {
        let size = self.max - self.min;
        if self.count == 0 || size.max_element() < 1e-8 {
            return Err("No usable triangles".into());
        }
        let scale = 2.0 / size.max_element();
        self.batch.translate(-vec3(
            self.min.x + size.x * 0.5,
            self.min.y,
            self.min.z + size.z * 0.5,
        ));
        self.batch.scale(scale);
        Ok(Decoded {
            mesh: self.batch.finish(),
            bounds: (size * scale * vec3(0.5, 1., 0.5)).max(Vec3::splat(0.04)),
        })
    }
}
fn obj(data: &[u8]) -> Result<Decoded, String> {
    let options = tobj::LoadOptions {
        triangulate: true,
        single_index: true,
        ignore_points: true,
        ignore_lines: true,
    };
    let (parts, _) =
        tobj::load_obj_buf(&mut Cursor::new(data), &options, |_| Ok(Default::default()))
            .map_err(|e| e.to_string())?;
    let mut model = Model::default();
    for part in parts {
        let mesh = part.mesh;
        for f in mesh.indices.chunks_exact(3) {
            let mut p = [Vec3::ZERO; 3];
            let mut colors = [vec3(0.93, 0.82, 0.65); 3];
            for i in 0..3 {
                let j = f[i] as usize * 3;
                p[i] = Vec3::from_slice(mesh.positions.get(j..j + 3).ok_or("Bad OBJ index")?);
                if let Some(c) = mesh.vertex_color.get(j..j + 3) {
                    colors[i] = Vec3::from_slice(c);
                }
            }
            model.face(p, colors)?;
        }
    }
    model.finish()
}

fn glb(data: &[u8]) -> Result<Decoded, String> {
    let file = gltf::Gltf::from_slice(data).map_err(|e| e.to_string())?;
    let bin = file
        .blob
        .as_deref()
        .ok_or("Use a GLB with embedded geometry")?;
    if file
        .buffers()
        .any(|b| !matches!(b.source(), gltf::buffer::Source::Bin))
    {
        return Err("External GLB buffers are unsupported".into());
    }
    let scene = file
        .default_scene()
        .or_else(|| file.scenes().next())
        .ok_or("Missing GLB scene")?;
    let mut nodes: Vec<_> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    let mut visited = 0;
    let mut model = Model::default();
    while let Some((node, parent)) = nodes.pop() {
        visited += 1;
        if visited > 10000 || nodes.len() > 10000 {
            return Err("Too many GLB nodes".into());
        }
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        nodes.extend(node.children().map(|child| (child, world)));
        let Some(mesh) = node.mesh() else { continue };
        for prim in mesh.primitives() {
            if prim.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            if prim
                .attributes()
                .any(|(_, a)| a.count() > 3 * MAX_TRIANGLES)
                || prim
                    .indices()
                    .is_some_and(|a| a.count() > 3 * MAX_TRIANGLES)
            {
                return Err("GLB primitive too large".into());
            }
            let reader = prim.reader(|_| Some(bin));
            let pos: Vec<_> = reader
                .read_positions()
                .ok_or("Missing GLB positions")?
                .map(|p| world.transform_point3(Vec3::from(p)))
                .collect();
            let base =
                Vec3::from_slice(&prim.material().pbr_metallic_roughness().base_color_factor());
            let colors: Vec<_> = reader
                .read_colors(0)
                .into_iter()
                .flat_map(|it| it.into_rgb_f32())
                .map(Vec3::from)
                .collect();
            let indices: Vec<_> = match reader.read_indices() {
                Some(i) => i.into_u32().collect(),
                None => (0..pos.len() as u32).collect(),
            };
            for f in indices.chunks_exact(3) {
                let mut p = [Vec3::ZERO; 3];
                let mut c = [Vec3::ONE; 3];
                for j in 0..3 {
                    let i = f[j] as usize;
                    p[j] = *pos.get(i).ok_or("Bad GLB index")?;
                    c[j] = (base * colors.get(i).copied().unwrap_or(Vec3::ONE))
                        .max(Vec3::ZERO)
                        .powf(1. / 2.2);
                }
                model.face(p, c)?;
            }
        }
    }
    model.finish()
}

fn sprite(data: &[u8]) -> Result<Decoded, String> {
    let reader = || ImageReader::with_format(Cursor::new(data), image::ImageFormat::Png);
    let (w, h) = reader().into_dimensions().map_err(|e| e.to_string())?;
    if w.max(h) > 256 {
        return Err("PNG sprites must be 256 x 256 or smaller".into());
    }
    let img = reader().decode().map_err(|e| e.to_string())?.to_rgba8();
    let unit = 2. / w.max(h) as f32;
    let half = w as f32 * 0.5 * unit;
    let mut batch = Batch::default();
    let mut visible = false;
    for y in 0..h {
        let mut x = 0;
        while x < w {
            let rgba = img.get_pixel(x, y);
            let start = x;
            x += 1;
            while x < w && img.get_pixel(x, y) == rgba {
                x += 1;
            }
            if rgba[3] < 128 {
                continue;
            }
            visible = true;
            let a = vec3(start as f32 * unit - half, (h - y - 1) as f32 * unit, 0.);
            let u = Vec3::X * (x - start) as f32 * unit;
            let v = Vec3::Y * unit;
            let c = vec3(rgba[0] as f32, rgba[1] as f32, rgba[2] as f32) / 255.;
            batch.face([a, a + u, a + u + v, a + v], Vec3::Z, c, PETAL);
        }
    }
    if !visible {
        return Err("Sprite is transparent".into());
    }
    Ok(Decoded {
        mesh: batch.finish(),
        bounds: vec3(half, h as f32 * unit, 0.02),
    })
}

pub fn decode(format: &str, data: &[u8]) -> Result<Decoded, String> {
    if data.len() > MAX_BYTES {
        return Err("Asset exceeds 16 MiB".into());
    }
    std::panic::catch_unwind(|| match format {
        "obj" => obj(data),
        "glb" => glb(data),
        "png" => sprite(data),
        _ => Err("Choose OBJ, GLB or PNG".into()),
    })
    .map_err(|_| "Malformed asset data".to_string())?
}
