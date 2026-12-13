#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod editor;
mod files;
mod forest;
mod geometry;
mod icons;
mod import;
mod land;
mod level;
mod props;
mod render;
mod script;
mod terrain;
#[cfg(test)]
mod tests;
mod ui;
mod viewport;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::{PresentMode, WindowResizeConstraints, WindowResolution},
};
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

fn main() {
    let bench = std::env::args_os().any(|a| a == "--benchmark");
    let capture = std::env::args_os().skip_while(|a| a != "--capture").nth(1);
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "MiniEngine".into(),
            resolution: WindowResolution::new(1440, 900).with_scale_factor_override(1.0),
            resize_constraints: WindowResizeConstraints {
                min_width: 1000.,
                min_height: 660.,
                ..default()
            },
            present_mode: if bench {
                PresentMode::AutoNoVsync
            } else {
                PresentMode::AutoVsync
            },
            ..default()
        }),
        close_when_requested: false,
        ..default()
    }))
    .add_plugins((EguiPlugin::default(), render::MeadowRenderer))
    .init_resource::<editor::Editor>()
    .add_systems(Update, (files::files, editor::simulate).chain())
    .add_systems(EguiPrimaryContextPass, ui::draw);

    let args: Vec<_> = std::env::args_os().collect();
    if let Some(i) = args.iter().position(|a| a == "--open" || a == "--play") {
        let path = args.get(i + 1).map(std::path::PathBuf::from);
        let result = path
            .ok_or_else(|| "Pass a level file path".to_string())
            .and_then(|path| {
                files::load(
                    path,
                    &mut app.world_mut().resource_mut::<Assets<Mesh>>(),
                    args[i] == "--play",
                )
            });
        match result {
            Ok(editor) => {
                app.insert_resource(editor);
            }
            Err(error) => {
                error!("{error}");
                rfd::MessageDialog::new()
                    .set_title("MiniEngine")
                    .set_description(error)
                    .show();
                return;
            }
        }
    }
    if bench || capture.is_some() {
        let mut frames = 0u32;
        let mut start = std::time::Instant::now();
        app.add_systems(
            Update,
            move |mut commands: Commands,
                  mut exit: MessageWriter<AppExit>,
                  canvas: Res<render::Canvas>,
                  ed: Res<editor::Editor>| {
                frames += 1;
                if frames == 120 {
                    if let Some(path) = &capture {
                        commands
                            .spawn(Screenshot::primary_window())
                            .observe(save_to_disk(path.clone()));
                    }
                    start = std::time::Instant::now();
                }
                if frames > 120 && start.elapsed().as_secs_f32() >= if bench { 5. } else { 1. } {
                    let elapsed = start.elapsed().as_secs_f64();
                    let result = format!(
                        "reference={} viewport={} grid={} frames={} seconds={:.3} fps={:.1}",
                        canvas.reference,
                        ed.viewport,
                        ed.resolution(),
                        frames - 120,
                        elapsed,
                        (frames - 120) as f64 / elapsed
                    );
                    info!("{result}");
                    if bench {
                        println!("{result}");
                    }
                    exit.write(AppExit::Success);
                }
            },
        );
    }
    app.run();
}
