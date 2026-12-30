#![allow(clippy::too_many_arguments, clippy::type_complexity)]

use bevy::camera::ScalingMode;
use bevy::color::palettes::css::RED;
use bevy::window::*;
use bevy::{input::common_conditions::input_toggle_active, prelude::*};
use bevy_defer::AsyncPlugin;
use bevy_ecs_ldtk::prelude::*;
use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;
use bevy_kira_audio::prelude::*;
use bevy_obj::ObjPlugin;
use bevy_rapier2d::prelude::*;
use bevy_tweening::TweeningPlugin;

use lom_assets::loading::LoadingPlugin;
use lom_assets::sprites::flash_sprite;
use lom_audio::InternalAudioPlugin;
use lom_cutscene::CutscenePlugin;
use lom_dialogue::DialoguePlugin;
use lom_entities as entities;
use lom_entities::gameplay::GameplayPlugin;
use lom_entities::gameplay::gameover::GameOverPlugin;
use lom_entities::sprites;
use lom_game::{GameMode, GameWorldPlugin};
use lom_ldtk::ldtk::{self, LEVEL_1_IID, LevelChangeEvent};
use lom_splashscreen::SplashscreenPlugin;
use lom_ui::game::GameUIPlugin;
use lom_ui::menu::MainMenuPlugin;

fn main() {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(ImagePlugin::default_nearest())
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resizable: false,
                    resolution: (1280, 720).into(),
                    present_mode: PresentMode::AutoVsync,
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: false,
                    window_theme: Some(WindowTheme::Dark),
                    enabled_buttons: bevy::window::EnabledButtons {
                        maximize: false,
                        ..Default::default()
                    },
                    visible: false,
                    ..default()
                }),
                ..default()
            }),
    )
    .insert_resource(LdtkSettings {
        level_spawn_behavior: LevelSpawnBehavior::UseWorldTranslation {
            load_level_neighbors: true,
        },
        set_clear_color: SetClearColor::FromLevelBackground,
        ..Default::default()
    })
    .add_plugins((
        EguiPlugin::default(),
        AsyncPlugin::default_settings(),
        AudioPlugin,
        LdtkPlugin,
        ObjPlugin,
        TweeningPlugin,
        RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0),
        WorldInspectorPlugin::default().run_if(input_toggle_active(false, KeyCode::Escape)),
    ))
    .insert_resource(LevelSelection::iid(LEVEL_1_IID))
    .add_plugins((
        GameWorldPlugin,
        LoadingPlugin,
        MainMenuPlugin,
        GameUIPlugin,
        CutscenePlugin,
        LegendOfMierda3Plugin,
        GameOverPlugin,
        SplashscreenPlugin,
        DialoguePlugin,
        InternalAudioPlugin,
    ));

    app.run();
}

pub struct LegendOfMierda3Plugin;

impl Plugin for LegendOfMierda3Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            lom_ldtk::LomLdtkPlugin,
            entities::EntitiesPlugin,
            GameplayPlugin,
        ))
        .add_systems(OnEnter(GameMode::GamePlay), ldtk::spawn_game_world)
        .add_systems(OnExit(GameMode::GamePlay), ldtk::despawn_game_world)
        .add_systems(
            Update,
            (
                sprites::animate_character_sprite,
                sprites::animate_npc_sprite,
                flash_sprite,
            )
                .run_if(in_state(GameMode::GamePlay)),
        )
        .add_systems(Startup, setup_cameras)
        // Runs after the 2d camera has been moved onto the player, so the 3d camera
        // picks up that position in the same frame. Bevy recomputes projection areas,
        // global transforms and frusta later, in `PostUpdate`.
        .add_systems(
            Update,
            sync_3d_camera_to_2d.after(ldtk::camera_fit_inside_current_level),
        )
        .add_message::<LevelChangeEvent>();
    }
}

/// How far in front of the map the 3d overlay camera sits, and its depth range.
///
/// 3d models share the 2d map's coordinate space (1 world unit == 1 pixel, see
/// [`sync_3d_camera_to_2d`]), so these are pixel distances: the camera sits 500px in
/// front of the map plane and the clip range leaves 2000px of slack either side, which
/// is far more than any model's height. The near plane is negative so that a model
/// poking out in front of the camera is still drawn rather than clipped.
const CAMERA_3D_Z: f32 = 500.0;
const CAMERA_3D_NEAR: f32 = -2000.0;
const CAMERA_3D_FAR: f32 = 2000.0;

fn setup_cameras(mut commands: Commands) {
    commands.spawn((
        Name::new("Camera 2d"),
        Camera2d,
        Camera {
            order: 1,
            ..default()
        },
        Transform::from_scale(Vec3::ONE * 0.5),
    ));
    commands.spawn((
        Name::new("Camera 3d"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, CAMERA_3D_Z),
        Camera {
            order: 2,
            ..default()
        },
        Projection::from(OrthographicProjection {
            // Matches the 2d camera: one world unit per window pixel. `sync_3d_camera_to_2d`
            // keeps this in step with the 2d camera every frame, so these are just sane
            // values for the first frame.
            scaling_mode: ScalingMode::WindowSize,
            near: CAMERA_3D_NEAR,
            far: CAMERA_3D_FAR,
            ..OrthographicProjection::default_3d()
        }),
    ));

    commands.insert_resource(GlobalAmbientLight {
        color: RED.into(),
        brightness: 500.0,
        ..default()
    });
}

fn sync_3d_camera_to_2d(
    camera_2d: Query<(&Transform, &Projection), (With<Camera2d>, Without<Camera3d>)>,
    mut camera_3d: Query<(&mut Transform, &mut Projection), (With<Camera3d>, Without<Camera2d>)>,
) {
    let Ok((transform_2d, projection_2d)) = camera_2d.single() else {
        return;
    };
    let Projection::Orthographic(ortho_2d) = projection_2d else {
        return;
    };

    let zoom = ortho_2d.scale * transform_2d.scale.y;

    for (mut transform_3d, mut projection_3d) in &mut camera_3d {
        let Projection::Orthographic(ortho_3d) = &mut *projection_3d else {
            continue;
        };

        ortho_3d.scaling_mode = ortho_2d.scaling_mode;
        ortho_3d.viewport_origin = ortho_2d.viewport_origin;
        ortho_3d.scale = zoom;
        ortho_3d.near = CAMERA_3D_NEAR;
        ortho_3d.far = CAMERA_3D_FAR;

        transform_3d.translation.x = transform_2d.translation.x;
        transform_3d.translation.y = transform_2d.translation.y;
        transform_3d.translation.z = CAMERA_3D_Z;
        transform_3d.rotation = transform_2d.rotation;
        transform_3d.scale = Vec3::ONE;
    }
}
