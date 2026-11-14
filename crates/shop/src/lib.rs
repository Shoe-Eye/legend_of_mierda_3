mod ui;

use bevy::prelude::*;
use lom_game::GameMode;

use crate::ui::*;

#[derive(Message, Clone)]
pub struct OpenShopMenu {
    pub entity: Entity,
}

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<OpenShopMenu>()
            .add_systems(
                Update,
                (handle_start_dialogue,)
                    .chain()
                    .run_if(in_state(GameMode::GamePlay)),
            )
            .add_systems(OnExit(GameMode::GamePlay), cleanup_dialogue);
    }
}
