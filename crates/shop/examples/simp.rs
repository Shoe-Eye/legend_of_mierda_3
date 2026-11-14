use bevy::{
    color::palettes::css::{GOLD, ORANGE},
    color::palettes::tailwind,
    input::common_conditions::input_toggle_active,
    picking::hover::Hovered,
    platform::collections::HashSet,
    prelude::*,
    ui::{Pressed, widget::NodeImageMode},
    ui_widgets::Button,
};

use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins((
            EguiPlugin::default(),
            WorldInspectorPlugin::default().run_if(input_toggle_active(false, KeyCode::Escape)),
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, button_system)
        .run();
}

/// Updates each button's sliced image tint and label whenever its `Pressed` or `Hovered`
/// state changes.
///
/// `Hovered` always exists on the button, so `Ref::is_changed` catches hover transitions and
/// the insertion of `Pressed`. Removal of `Pressed` is not reported by change detection, so we
/// also restyle any button that just had `Pressed` removed this frame.
fn button_system(
    mut buttons: Query<
        (
            Entity,
            Option<Ref<Pressed>>,
            Ref<Hovered>,
            &mut ImageNode,
            &Children,
        ),
        With<Button>,
    >,
    mut removed_pressed: RemovedComponents<Pressed>,
    mut text_query: Query<&mut Text>,
) {
    // Buttons that had `Pressed` removed this frame; change detection does not report removals.
    let just_unpressed: HashSet<Entity> = removed_pressed.read().collect();
    for (entity, pressed, hovered, mut image, children) in &mut buttons {
        let changed = hovered.is_changed()
            || pressed.as_ref().is_some_and(Ref::is_changed)
            || just_unpressed.contains(&entity);
        if changed {
            set_button_style(
                pressed.is_some(),
                hovered.get(),
                &mut image,
                children,
                &mut text_query,
            );
        }
    }
}

/// Shared styling logic: pressed takes precedence over hover.
fn set_button_style(
    pressed: bool,
    hovered: bool,
    image: &mut ImageNode,
    children: &Children,
    text_query: &mut Query<&mut Text>,
) {
    let mut text = text_query.get_mut(children[0]).unwrap();
    match (pressed, hovered) {
        (true, _) => {
            **text = "Press".to_string();
            image.color = GOLD.into();
        }
        (false, true) => {
            **text = "Hover".to_string();
            image.color = ORANGE.into();
        }
        (false, false) => {
            **text = "Button".to_string();
            image.color = Color::WHITE;
        }
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // let image = asset_server.load("fantasy_ui_borders/panel-border-010.png");

    let slicer = TextureSlicer {
        border: BorderRect::all(22.0),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 1.0,
    };
    // ui camera
    commands.spawn(Camera2d);

    let image_handle = asset_server.load("avatar.png");

    commands
        .spawn((
            Node {
                display: Display::Flex,
                justify_content: JustifyContent::Start,
                width: px(200),
                height: px(200),
                ..default()
            },
            BackgroundColor(Color::from(tailwind::BLUE_100)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Node {
                    height: percent(100),
                    width: percent(100),
                    ..default()
                },
                ImageNode {
                    image: image_handle.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
            ));
        });

    // commands
    //     .spawn(Node {
    //         width: percent(100),
    //         height: percent(100),
    //         align_items: AlignItems::Center,
    //         justify_content: JustifyContent::Center,
    //         ..default()
    //     })
    //     .with_children(|parent| {
    //         for [w, h] in [[150.0, 150.0], [300.0, 150.0], [150.0, 300.0]] {
    //             parent.spawn((
    //                 Button,
    //                 // Required so the button tracks hover state (used by `button_system`).
    //                 Hovered::default(),
    //                 ImageNode {
    //                     image: image.clone(),
    //                     image_mode: NodeImageMode::Sliced(slicer.clone()),
    //                     ..default()
    //                 },
    //                 Node {
    //                     width: px(w),
    //                     height: px(h),
    //                     // horizontally center child text
    //                     justify_content: JustifyContent::Center,
    //                     // vertically center child text
    //                     align_items: AlignItems::Center,
    //                     margin: UiRect::all(px(20)),
    //                     ..default()
    //                 },
    //                 children![(
    //                     Text::new("Button"),
    //                     TextFont {
    //                         font: asset_server.load("fonts/FiraSans-Bold.ttf").into(),
    //                         font_size: FontSize::Px(33.0),
    //                         ..default()
    //                     },
    //                     TextColor(Color::srgb(0.9, 0.9, 0.9)),
    //                 )],
    //             ));
    //         }
    //     });
}
