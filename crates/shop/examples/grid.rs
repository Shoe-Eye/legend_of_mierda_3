use bevy::ecs::relationship::RelatedSpawner;
use bevy::picking::hover::Hovered;
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};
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
            // BackgroundColor(Color::BLACK),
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
                    // BackgroundColor(BLACK.into()),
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
                        // grid_template_columns: RepeatedGridTrack::flex(4, 1.0),
                        // Set the grid to have 4 rows all with sizes minmax(0, 1fr)
                        // This creates 4 exactly evenly sized rows
                        // grid_template_rows: RepeatedGridTrack::flex(4, 1.0),
                        // Set a 12px gap/gutter between rows and columns
                        row_gap: px(12),
                        column_gap: px(12),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
                ))
                .with_children(|builder| {
                    builder
                        .spawn((
                            Node {
                                // Use the CSS Grid algorithm for laying out this node
                                display: Display::Grid,
                                // Make node fill the entirety of its parent (in this case the window)
                                width: percent(100),
                                height: percent(100),
                                // Set the grid to have 2 columns with sizes [min-content, minmax(0, 1fr)]
                                //   - The first column will size to the size of its contents
                                //   - The second column will take up the remaining available space
                                grid_template_columns: vec![GridTrack::min_content()],
                                // Set the grid to have 3 rows with sizes [auto, minmax(0, 1fr), 20px]
                                //  - The first row will size to the size of its contents
                                //  - The second row take up remaining available space (after rows 1 and 3 have both been sized)
                                //  - The third row will be exactly 20px high
                                grid_template_rows: vec![GridTrack::auto(), GridTrack::px(100.)],
                                ..default()
                            },
                            // BackgroundColor(Color::WHITE),
                        ))
                        .with_children(|builder| {
                            builder
                                .spawn((
                                    Node {
                                        display: Display::Grid,
                                        padding: UiRect::all(px(3)),
                                        width: px(400),
                                        height: px(300),
                                        ..default()
                                    },
                                    BackgroundColor(BLACK.into()),
                                ))
                                .with_children(|builder| {
                                    // builder.spawn((
                                    //     Node::default(),
                                    //     BackgroundColor(DEEP_PINK.into()),
                                    // ));
                                    //
                                    builder.spawn(scroll_area_demo());
                                });

                            builder
                                .spawn((
                                    Node {
                                        // Use the CSS Grid algorithm for laying out this node
                                        display: Display::Grid,
                                        // Make node fill the entirety of its parent (in this case the window)
                                        width: percent(100),
                                        height: percent(100),
                                        // Set the grid to have 2 columns with sizes [min-content, minmax(0, 1fr)]
                                        //   - The first column will size to the size of its contents
                                        //   - The second column will take up the remaining available space
                                        grid_template_columns: vec![
                                            GridTrack::px(100.),
                                            GridTrack::auto(),
                                        ],
                                        // Set the grid to have 3 rows with sizes [auto, minmax(0, 1fr), 20px]
                                        //  - The first row will size to the size of its contents
                                        //  - The second row take up remaining available space (after rows 1 and 3 have both been sized)
                                        //  - The third row will be exactly 20px high
                                        grid_template_rows: vec![GridTrack::auto()],
                                        ..default()
                                    },
                                    // BackgroundColor(GREEN.into()),
                                ))
                                .with_children(|builder| {
                                    builder.spawn((
                                        Text::new("57419"),
                                        TextLayout::justify(Justify::Right),
                                        TextFont::from(font.clone()),
                                        FontSize::Px(15.0),
                                        TextColor::WHITE,
                                    ));

                                    builder
                                        .spawn((Node {
                                            // Use the CSS Grid algorithm for laying out this node
                                            display: Display::Grid,
                                            // Make node fill the entirety of its parent (in this case the window)
                                            width: percent(100),
                                            height: percent(100),
                                            // Set the grid to have 2 columns with sizes [min-content, minmax(0, 1fr)]
                                            //   - The first column will size to the size of its contents
                                            //   - The second column will take up the remaining available space
                                            grid_template_columns: vec![
                                                GridTrack::min_content(),
                                                GridTrack::flex(1.0),
                                            ],
                                            // Set the grid to have 3 rows with sizes [auto, minmax(0, 1fr), 20px]
                                            //  - The first row will size to the size of its contents
                                            //  - The second row take up remaining available space (after rows 1 and 3 have both been sized)
                                            //  - The third row will be exactly 20px high
                                            grid_template_rows: vec![
                                                GridTrack::auto(),
                                                GridTrack::flex(1.0),
                                                GridTrack::px(20.),
                                            ],
                                            ..default()
                                        },))
                                        .with_children(|builder| {
                                            // Header
                                            builder.spawn(Node {
                                                display: Display::Grid,
                                                // Make this node span two grid columns so that it takes up the entire top tow
                                                grid_column: GridPlacement::span(1),
                                                padding: UiRect::all(px(6)),
                                                ..default()
                                            });

                                            // Main content grid (auto placed in row 2, column 1)
                                            builder
                                                .spawn((
                                                    Node {
                                                        height: px(80),
                                                        width: px(300),
                                                        // Use grid layout for this node
                                                        display: Display::Grid,
                                                        // Set the grid to have 12 columns all with sizes minmax(0, 1fr)
                                                        // This creates 12 exactly evenly sized columns
                                                        grid_template_columns:
                                                            RepeatedGridTrack::flex(12, 1.0),
                                                        // Set the grid to have 3 rows all with sizes minmax(0, 1fr)
                                                        // This creates 3 exactly evenly sized rows
                                                        grid_template_rows: RepeatedGridTrack::flex(
                                                            3, 1.0,
                                                        ),
                                                        // Set a 12px gap/gutter between rows and columns
                                                        row_gap: px(3),
                                                        column_gap: px(3),
                                                        ..default()
                                                    },
                                                    Name::new("items"),
                                                ))
                                                .with_children(|builder| {
                                                    item_rect(builder, ORANGE);
                                                    item_rect(builder, BISQUE);
                                                    item_rect(builder, BLUE);
                                                    item_rect(builder, CRIMSON);
                                                    item_rect(builder, AQUA);
                                                    item_rect(builder, ORANGE_RED);
                                                    item_rect(builder, DARK_GREEN);
                                                    item_rect(builder, FUCHSIA);
                                                    item_rect(builder, TEAL);
                                                    item_rect(builder, ALICE_BLUE);
                                                    item_rect(builder, CRIMSON);
                                                    item_rect(builder, ANTIQUE_WHITE);
                                                    item_rect(builder, YELLOW);
                                                    item_rect(builder, DEEP_PINK);
                                                    item_rect(builder, YELLOW_GREEN);
                                                    item_rect(builder, SALMON);
                                                    item_rect(builder, SALMON);
                                                    item_rect(builder, ORANGE);
                                                    item_rect(builder, BISQUE);
                                                    item_rect(builder, BLUE);
                                                    item_rect(builder, CRIMSON);
                                                    item_rect(builder, AQUA);
                                                    item_rect(builder, ORANGE_RED);
                                                    item_rect(builder, DARK_GREEN);
                                                    item_rect(builder, FUCHSIA);
                                                    item_rect(builder, TEAL);
                                                    item_rect(builder, ALICE_BLUE);
                                                    item_rect(builder, CRIMSON);
                                                    item_rect(builder, ANTIQUE_WHITE);
                                                    item_rect(builder, YELLOW);
                                                    item_rect(builder, DEEP_PINK);
                                                    item_rect(builder, YELLOW_GREEN);
                                                    item_rect(builder, SALMON);
                                                    item_rect(builder, SALMON);
                                                    item_rect(builder, DEEP_PINK);
                                                    item_rect(builder, YELLOW_GREEN);
                                                });
                                        });
                                });
                        });
                });
        });
}

fn spawn_nested_text_bundle(builder: &mut ChildSpawnerCommands, font: Handle<Font>, text: &str) {
    builder.spawn((
        Text::new(text),
        TextFont::from(font.clone()),
        TextColor::WHITE,
    ));
}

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

fn scroll_area_demo() -> impl Bundle {
    (
        // Frame element which contains the scroll area and scrollbars.
        Node {
            display: Display::Grid,
            width: percent(100),
            // height: px(150),
            grid_template_columns: vec![RepeatedGridTrack::flex(1, 1.), RepeatedGridTrack::auto(1)],
            grid_template_rows: vec![RepeatedGridTrack::flex(1, 1.), RepeatedGridTrack::auto(1)],
            row_gap: px(2),
            column_gap: px(2),
            ..default()
        },
        Children::spawn((SpawnWith(|parent: &mut RelatedSpawner<ChildOf>| {
            // The actual scrolling area.
            // Note that we're using `SpawnWith` here because we need to get the entity id of the
            // scroll area in order to set the target of the scrollbars.
            let scroll_area_id = parent
                .spawn((
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(px(4)),
                        overflow: Overflow::scroll(),
                        ..default()
                    },
                    BackgroundColor(colors::GRAY1.into()),
                    ScrollPosition(Vec2::new(0.0, 10.0)),
                    Children::spawn((
                        // The actual content of the scrolling area
                        Spawn(text_row("Alpha Wolf")),
                        Spawn(text_row("Delta Sleep")),
                        Spawn(text_row("Gamma Ray")),
                        Spawn(text_row("Epsilon Eridani")),
                        Spawn(text_row("Epsilon Eridani")),
                        Spawn(text_row("Zeta Function")),
                        Spawn(text_row("Lambda Calculus")),
                        Spawn(text_row("Nu Metal")),
                        Spawn(text_row("Pi Day")),
                        Spawn(text_row("Chi Pants")),
                        Spawn(text_row("Psi Powers")),
                        Spawn(text_row("Omega Fatty Acid")),
                    )),
                ))
                .id();

            // Vertical scrollbar
            parent.spawn((
                Node {
                    min_width: px(8),
                    grid_row: GridPlacement::start(1),
                    grid_column: GridPlacement::start(2),
                    ..default()
                },
                Scrollbar {
                    orientation: ControlOrientation::Vertical,
                    target: scroll_area_id,
                    min_thumb_length: 8.0,
                },
                Children::spawn(Spawn((
                    Hovered::default(),
                    BackgroundColor(GREEN.into()),
                    BorderColor::all(BLUE),
                    ScrollbarThumb {
                        border_radius: BorderRadius::all(px(4)),
                        border: px(1).all(),
                    },
                ))),
            ));
        }),)),
    )
}

/// Create a list row
fn text_row(caption: &str) -> impl Bundle {
    (
        Text::new(caption),
        TextFont {
            font_size: FontSize::Px(14.0),
            ..default()
        },
    )
}

mod colors {
    use bevy::color::Srgba;

    pub const GRAY1: Srgba = Srgba::new(0.224, 0.224, 0.243, 1.0);
    pub const GRAY2: Srgba = Srgba::new(0.486, 0.486, 0.529, 1.0);
    pub const GRAY3: Srgba = Srgba::new(0.71, 0.71, 0.772, 1.0);
    pub const GRAY4: Srgba = Srgba::new(1.0, 1.0, 1.0, 1.0);
}
