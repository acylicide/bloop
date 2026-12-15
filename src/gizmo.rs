//! World-space transform controls. Meshes and picking share the same local
//! coordinates, with the yaw ring at radius one in the XZ plane.
use crate::{
    editor::Editor,
    geometry::{Batch, GIZMO, at, rgb},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, TAU};

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grip {
    Yaw,
    ScaleLeft,
    ScaleRight,
    Height,
}

pub struct Gizmo {
    pub index: usize,
    pub pivot: Vec3,
    pub radius: f32,
}

impl Gizmo {
    pub fn selected(ed: &Editor) -> Option<Self> {
        if ed.play.is_some() || ed.designer.open || ed.brush.is_some() {
            return None;
        }
        let index = ed.selected.only()?;
        let obj = &ed.level.objects[index];
        if !obj.visible {
            return None;
        }
        let pivot = at(
            obj.pos(),
            ed.level.height(obj.pos()) + obj.position[1] + obj.bob_offset(ed.elapsed, index),
        );
        // Keep small objects easy to grab and prevent a zoomed-in ring
        // from growing beyond the viewport.
        let density = ed.density();
        let pixels = ed.viewport.y as f32 / ed.resolution().y as f32;
        let size = obj.kind.bounds(&ed.level);
        let span = (size.x + obj.extra_half()).max(size.z) * obj.scale;
        let radius = (span + 0.45).clamp(68. / (density * pixels), 108. / (density * pixels));
        Some(Self {
            index,
            pivot,
            radius,
        })
    }
}

impl Grip {
    pub const ALL: [Self; 4] = [Self::Yaw, Self::ScaleLeft, Self::ScaleRight, Self::Height];

    pub fn tip(self) -> Vec3 {
        match self {
            Self::ScaleLeft => vec3(-1.04, 0., 1.04),
            Self::ScaleRight => vec3(1.04, 0., 1.04),
            Self::Height => Vec3::Y * 1.72,
            Self::Yaw => Vec3::ZERO,
        }
    }

    pub fn mesh(self) -> Mesh {
        let mut mesh = Batch::default();
        let color = match self {
            Self::ScaleLeft => 0x429bff,
            Self::ScaleRight => 0xff544b,
            Self::Height => 0x44e987,
            Self::Yaw => {
                ring(&mut mesh);
                return mesh.finish();
            }
        };
        let tip = self.tip();
        mesh.tube(Vec3::ZERO, tip, [0.029; 2], color, GIZMO, 6);
        if self == Self::Height {
            // Let the model cover the stem but keep the grip accessible.
            mesh.adjust_vertices(|_, _, uv| uv[1] = 1.);
        }
        mesh.block(
            tip,
            Vec3::splat(0.19),
            Quat::from_rotation_y(FRAC_PI_4),
            color,
            GIZMO,
        );
        if self == Self::Height {
            mesh.block(
                Vec3::ZERO,
                Vec3::splat(0.14),
                Quat::from_rotation_y(FRAC_PI_4),
                0xf6faff,
                GIZMO,
            );
        }
        mesh.finish()
    }
}

fn ring(mesh: &mut Batch) {
    let gold = 0xffc539;
    for i in 0..72 {
        let dir = |j| at(Vec2::from_angle(TAU * j as f32 / 72.), 0.);
        let a = dir(i);
        let b = dir(i + 1);
        let up = Vec3::Y * 0.021;
        mesh.face(
            [a * 0.97 + up, b * 0.97 + up, b * 1.03 + up, a * 1.03 + up],
            Vec3::Y,
            rgb(gold),
            GIZMO,
        );
        for side in [-1., 1.] {
            let r = 1. + side * 0.03;
            mesh.face(
                [a * r - up, a * r + up, b * r + up, b * r - up],
                (a + b).normalize() * side,
                rgb(gold),
                GIZMO,
            );
        }
        if i % 3 == 0 {
            let length = if i % 18 == 0 { 0.16 } else { 0.085 };
            mesh.block(
                a * (1. + length * 0.5),
                vec3(length, 0.04, 0.04),
                Quat::from_rotation_y(-TAU * i as f32 / 72.),
                gold,
                GIZMO,
            );
        }
    }
    // The white pointer follows the object's local +Z, even on round models.
    mesh.tube(
        Vec3::Z * 0.84,
        Vec3::Z * 1.21,
        [0.14, 0.],
        0xffffef,
        GIZMO,
        4,
    );
}
