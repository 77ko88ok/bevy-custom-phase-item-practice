use bevy_custom_phase_item_practice::*;

use crate::custom_item::SHADER_ASSET_PATH;


#[derive(Resource)]
struct CustomPhasePipeline {
    variants: Variants<RenderPipeline, CustomPhaseSpecializer>,
}

impl FromWorld for CustomPhasePipeline {
    fn from_world(world: &mut World) -> Self {

        let asset_server = world.resource::<AssetServer>();

        let shader = asset_server.load(SHADER_ASSET_PATH);

        let base_descriptor = 



    }
}