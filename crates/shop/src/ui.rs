use bevy::prelude::*;
use lom_assets::loading::FontAssets;

use crate::OpenShopMenu;

const BUBBLE_BACKGROUND: Color = Color::srgb(0.07, 0.08, 0.24);
const BUBBLE_BORDER: Color = Color::srgb(0.95, 0.95, 0.95);
const SPEAKER_COLOR: Color = Color::srgb(1.0, 0.85, 0.3);
const TEXT_COLOR: Color = Color::WHITE;
const BUBBLE_MAX_WIDTH: f32 = 320.0;
const BUBBLE_BORDER_WIDTH: f32 = 3.0;
const BUBBLE_PADDING_X: f32 = 10.0;
const TEXT_FONT_SIZE: f32 = 16.0;
/// PixeloidMono is monospace: every glyph advances 1224 / 1836 em.
const GLYPH_ADVANCE_EM: f32 = 1224.0 / 1836.0;
/// World-space offset above the NPC's origin where the bubble tail points.
const BUBBLE_WORLD_OFFSET: Vec3 = Vec3::new(0.0, 18.0, 0.0);
/// Pixel triangle under the bubble: row widths, top to bottom.
const TAIL_ROWS: [f32; 4] = [14.0, 10.0, 6.0, 2.0];
const TAIL_ROW_HEIGHT: f32 = 2.0;
const SCREEN_MARGIN: f32 = 8.0;

// ----------
// Components
// ----------

/// Root UI node of the speech bubble; holds the dialogue state.
#[derive(Component)]
pub struct UIShop {
    pub npc: Entity,
}

// -------
// Systems
// -------

pub fn handle_start_dialogue(
    mut commands: Commands,
    mut mr_open_shop_menu: MessageReader<OpenShopMenu>,
    font_assets: Res<FontAssets>,
) {
    //     for event in mr_open_shop_menu.read() {
    //         if active.is_active() || event.lines.is_empty() {
    //             continue;
    //         }
    //
    //         active.npc = Some(event.entity);
    //
    //         let dialogue = UIDialogue {
    //             npc: event.entity,
    //             lines: event.lines.clone(),
    //             line: 0,
    //             revealed: 0,
    //             reveal_budget: 0.0,
    //             voice_rate: voice_rate_for(&event.speaker),
    //         };
    //         let revealed = if settings.typewriter {
    //             0
    //         } else {
    //             dialogue.line_len()
    //         };
    //
    //         commands
    //             .spawn((
    //                 Node {
    //                     position_type: PositionType::Absolute,
    //                     min_width: Val::Px(120.0),
    //                     flex_direction: FlexDirection::Column,
    //                     padding: UiRect::axes(Val::Px(BUBBLE_PADDING_X), Val::Px(8.0)),
    //                     border: UiRect::all(Val::Px(BUBBLE_BORDER_WIDTH)),
    //                     border_radius: BorderRadius::all(Val::Px(6.0)),
    //                     row_gap: Val::Px(4.0),
    //                     ..default()
    //                 },
    //                 BackgroundColor(BUBBLE_BACKGROUND),
    //                 BorderColor::all(BUBBLE_BORDER),
    //                 // hidden until layout has computed its size and it's been positioned
    //                 Visibility::Hidden,
    //                 ZIndex(100),
    //                 UIDialogue {
    //                     revealed,
    //                     ..dialogue
    //                 },
    //                 Name::new("dialogue bubble"),
    //             ))
    //             .with_children(|parent| {
    //
    //             });
    //     }
}

pub fn cleanup_dialogue(
    mut commands: Commands,
    // mut active: ResMut<ActiveDialogue>,
    q_dialogue: Query<Entity, With<UIShop>>,
) {
    // for entity in q_dialogue.iter() {
    //     commands.entity(entity).despawn();
    // }
    // active.npc = None;
}
