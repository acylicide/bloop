mod camp;
mod editor;
mod files;
mod forest;
mod garden;
mod geometry;
mod gizmo;
mod icons;
mod import;
mod land;
mod level;
mod park;
mod progress;
mod props;
mod recovery;
mod render;
mod rocks;
mod screens;
mod script;
mod sound;
mod terrain;
#[cfg(test)]
mod tests;
mod ui;
mod viewport;
mod village;
mod waterside;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::{PresentMode, WindowResizeConstraints, WindowResolution},
};
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};
use std::process::{ExitCode, Termination};

/// The engine's defaults suit big games: wgpu grabs GPU memory in 128 MiB blocks, and every
/// core gets a worker thread. A bloop scene is small, so smaller blocks save memory, and four
/// workers handle even a full 10,000-object level as fast as twenty did.
fn engine_plugins() -> impl PluginGroup {
    use bevy::render::{
        RenderPlugin,
        settings::{MemoryHints, RenderCreation, WgpuSettings},
    };
    let mut tasks = TaskPoolOptions::default();
    tasks.compute.max_threads = 4;
    DefaultPlugins
        .set(TaskPoolPlugin {
            task_pool_options: tasks,
        })
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(WgpuSettings {
                memory_hints: MemoryHints::MemoryUsage,
                ..default()
            }),
            ..default()
        })
}

/// Run every schedule on one thread. The main and render worlds still run side by side, but
/// within each the systems are too quick for spreading them over threads to pay: handing
/// hundreds of tiny tasks to workers every frame cost more than running them in a row.
fn run_schedules_in_order(world: &mut World) {
    use bevy::ecs::schedule::{ExecutorKind, Schedules};
    for (_, schedule) in world.resource_mut::<Schedules>().iter_mut() {
        schedule.set_executor_kind(ExecutorKind::SingleThreaded);
    }
}

/// Keeps a minimized window ticking at 60 updates a second. With nothing to present there is
/// no display refresh to wait for, so the loop used to spin as fast as it could, keeping
/// several cores busy and queueing GPU work faster than the GPU finished it. Play and editor
/// timing stay the same; restoring the window wakes it at once.
fn pace_minimized_window(
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    mut winit: ResMut<bevy::winit::WinitSettings>,
) {
    use bevy::winit::UpdateMode;
    let minimized = window.physical_width() == 0 || window.physical_height() == 0;
    let mode = if minimized {
        UpdateMode::Reactive {
            wait: std::time::Duration::from_secs_f64(1. / 60.),
            react_to_device_events: false,
            react_to_user_events: true,
            react_to_window_events: true,
        }
    } else {
        UpdateMode::Continuous
    };
    // Windows can leave a minimized window marked as focused, so pace both modes.
    if winit.focused_mode != mode || winit.unfocused_mode != mode {
        winit.focused_mode = mode;
        winit.unfocused_mode = mode;
    }
}

/// Launch the editor, or open a level in the standalone player with `--play`.
pub fn run_editor() -> ExitCode {
    run("bloop", None)
}

/// Launch a standalone game from the bytes of a bloop level file.
pub fn run_game(title: &str, level: &[u8]) -> ExitCode {
    run(title, Some(level))
}

fn run(title: &str, embedded: Option<&[u8]>) -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let bench = args.iter().any(|a| a == "--benchmark");
    let capture = args
        .iter()
        .skip_while(|a| *a != "--capture")
        .nth(1)
        .cloned();
    let (width, height, min_width, min_height) = if embedded.is_some() {
        (1296, 732, 480., 300.)
    } else {
        (1440, 900, 1000., 660.)
    };
    let mut app = App::new();
    app.add_plugins(engine_plugins().set(WindowPlugin {
        primary_window: Some(Window {
            title: title.into(),
            resolution: WindowResolution::new(width, height).with_scale_factor_override(1.0),
            resize_constraints: WindowResizeConstraints {
                min_width,
                min_height,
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
    .insert_non_send_resource(sound::Mixer::default())
    .add_systems(
        Update,
        (
            files::files,
            recovery::update,
            editor::simulate,
            progress::update,
            sound::output,
        )
            .chain(),
    )
    .add_systems(First, pace_minimized_window)
    .add_systems(EguiPrimaryContextPass, ui::draw);
    run_schedules_in_order(app.world_mut());
    run_schedules_in_order(app.sub_app_mut(bevy::render::RenderApp).world_mut());

    let editor = if let Some(data) = embedded {
        files::load_embedded(data, &mut app.world_mut().resource_mut::<Assets<Mesh>>())
    } else if let Some(i) = args.iter().position(|a| a == "--open" || a == "--play") {
        args.get(i + 1)
            .map(std::path::PathBuf::from)
            .ok_or_else(|| "Pass a level file path".to_string())
            .and_then(|path| {
                files::load(
                    path,
                    &mut app.world_mut().resource_mut::<Assets<Mesh>>(),
                    args[i] == "--play",
                )
            })
    } else {
        Ok(editor::Editor::default())
    };
    match editor {
        Ok(mut editor) => {
            if editor.standalone && !bench && capture.is_none() {
                let result = ui::config_dir()
                    .ok_or_else(|| "No local configuration folder.".to_owned())
                    .and_then(|dir| {
                        editor.enable_progress(
                            &dir,
                            &mut app.world_mut().resource_mut::<Assets<Mesh>>(),
                        )
                    });
                if let Err(e) = result {
                    editor.problem = Some(format!(
                        "Could not load progress\n{e}\nStarting at the first level."
                    ));
                }
            }
            let recovery = if !editor.standalone && !bench && capture.is_none() {
                ui::config_dir()
                    .map(|dir| recovery::Recovery::new(&dir))
                    .unwrap_or_default()
            } else {
                default()
            };
            app.insert_resource(recovery);
            app.insert_resource(editor);
        }
        Err(error) => {
            error!("{error}");
            rfd::MessageDialog::new()
                .set_title(title)
                .set_description(error)
                .show();
            return ExitCode::FAILURE;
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
    app.run().report()
}
