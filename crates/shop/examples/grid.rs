use bevy::{color::palettes::css::*, input::common_conditions::input_toggle_active, prelude::*};
use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: (800, 800).into(),
                title: "Bevy CSS Grid Layout Example".to_string(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            EguiPlugin::default(),
            WorldInspectorPlugin::default().run_if(input_toggle_active(false, KeyCode::Escape)),
        ))
        .add_systems(Startup, spawn_layout)
        .run();
}

fn spawn_layout(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/FiraSans-Bold.ttf");
    commands.spawn(Camera2d);

    // Top-level grid (app frame)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                margin: UiRect {
                    top: px(100),
                    bottom: auto(),
                    left: auto(),
                    right: auto(),
                },
                display: Display::Grid,
                width: px(600),
                height: px(500),
                grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::min_content()],
                grid_template_rows: vec![GridTrack::auto(), GridTrack::flex(1.0)],
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .with_children(|builder| {
            // Header
            builder
                .spawn(Node {
                    display: Display::Grid,
                    // Make this node span two grid columns so that it takes up the entire top tow
                    grid_column: GridPlacement::span(2),
                    padding: UiRect::all(px(6)),
                    ..default()
                })
                .with_children(|builder| {
                    spawn_nested_text_bundle(
                        builder,
                        font.clone(),
                        "Legend of Mierda 3 Shop Interface",
                    );
                });

            let image_handle = asset_server.load("avatar.png");

            builder
                .spawn((
                    Node {
                        display: Display::Grid,
                        // Align content towards the start (top) in the vertical axis
                        align_items: AlignItems::Start,
                        // Align content towards the center in the horizontal axis
                        justify_items: JustifyItems::Center,
                        // Add 10px padding
                        padding: UiRect::all(px(10)),
                        // Add an fr track to take up all the available space at the bottom of the column so that the text nodes
                        // can be top-aligned. Normally you'd use flexbox for this, but this is the CSS Grid example so we're using grid.
                        grid_template_rows: vec![
                            GridTrack::auto(),
                            GridTrack::auto(),
                            GridTrack::fr(1.0),
                        ],
                        // Add a 10px gap between rows
                        row_gap: px(10),
                        ..default()
                    },
                    BackgroundColor(BLACK.into()),
                ))
                .with_children(|builder| {
                    builder.spawn((
                        Node {
                            height: px(100),
                            width: px(100),
                            ..default()
                        },
                        ImageNode {
                            image: image_handle.clone(),
                            image_mode: NodeImageMode::Stretch,
                            ..default()
                        },
                    ));

                    builder.spawn((
                        Text::new("Welcome to Pierre's! Looking to buy something?"),
                        TextFont {
                            font: font.clone().into(),
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                    ));
                    builder.spawn(Node::default());
                });

            // Main content grid (auto placed in row 2, column 2)
            builder
                .spawn((
                    Node {
                        // Make the height of the node fill its parent
                        height: percent(100),
                        // Make the grid have a 1:1 aspect ratio meaning it will scale as an exact square
                        // As the height is set explicitly, this means the width will adjust to match the height
                        aspect_ratio: Some(1.0),
                        // Use grid layout for this node
                        display: Display::Grid,
                        // Add 24px of padding around the grid
                        padding: UiRect::all(px(24)),
                        // Set the grid to have 4 columns all with sizes minmax(0, 1fr)
                        // This creates 4 exactly evenly sized columns
                        grid_template_columns: RepeatedGridTrack::flex(4, 1.0),
                        // Set the grid to have 4 rows all with sizes minmax(0, 1fr)
                        // This creates 4 exactly evenly sized rows
                        grid_template_rows: RepeatedGridTrack::flex(4, 1.0),
                        // Set a 12px gap/gutter between rows and columns
                        row_gap: px(12),
                        column_gap: px(12),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
                ))
                .with_children(|builder| {

                    // item_rect(builder, ORANGE);
                    // item_rect(builder, BISQUE);
                    // item_rect(builder, BLUE);
                    // item_rect(builder, CRIMSON);
                    // item_rect(builder, AQUA);
                    // item_rect(builder, ORANGE_RED);
                    // item_rect(builder, DARK_GREEN);
                    // item_rect(builder, FUCHSIA);
                    // item_rect(builder, TEAL);
                    // item_rect(builder, ALICE_BLUE);
                    // item_rect(builder, CRIMSON);
                    // item_rect(builder, ANTIQUE_WHITE);
                    // item_rect(builder, YELLOW);
                    // item_rect(builder, DEEP_PINK);
                    // item_rect(builder, YELLOW_GREEN);
                    // item_rect(builder, SALMON);
                });
        });
}

/// Create a colored rectangle node. The node has size as it is assumed that it will be
/// spawned as a child of a Grid container with `AlignItems::Stretch` and `JustifyItems::Stretch`
/// which will allow it to take its size from the size of the grid area it occupies.
fn item_rect(builder: &mut ChildSpawnerCommands, color: Srgba) {
    builder
        .spawn((
            Node {
                display: Display::Grid,
                padding: UiRect::all(px(3)),
                ..default()
            },
            BackgroundColor(BLACK.into()),
        ))
        .with_children(|builder| {
            builder.spawn((Node::default(), BackgroundColor(color.into())));
        });
}

fn spawn_nested_text_bundle(builder: &mut ChildSpawnerCommands, font: Handle<Font>, text: &str) {
    builder.spawn((
        Text::new(text),
        TextFont::from(font.clone()),
        TextColor::WHITE,
    ));
}
