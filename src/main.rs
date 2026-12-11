use bevy_custom_phase_item_practice::*;

mod custom_item;
mod setup;

use custom_item::{
    pipeline::CustomPhasePipeline,
    CustomRenderedEntity,
    PendingCustomPhaseItemQueues,
    rendering_command::DrawCustomPhaseItemCommands,
    item_buffers::prepare_custom_phase_item_buffers,
    queue::queue_custom_phase_item,

};
use setup::setup;


#[cfg(feature = "dev")]
const LOG_FILTER: &str = "wgpu=error,my_crate=debug";
#[cfg(not(feature = "dev"))]
const LOG_FILTER: &str = "wgpu=error";


fn main() {

    let mut app = App::new();
    
    app
    .add_plugins(
        DefaultPlugins.set(
            LogPlugin {
                filter: LOG_FILTER.to_string(),
                ..default()
            }
        )
    )
    .add_plugins(ExtractComponentPlugin::<CustomRenderedEntity>::default())
    .add_systems(Startup, setup);

    app
    .sub_app_mut(RenderApp)
    .init_resource::<CustomPhasePipeline>()
    .init_resource::<PendingCustomPhaseItemQueues>()
    .init_resource::<DrawFunctions<Opaque3d>>()
    .init_resource::<ViewBinnedRenderPhases<Opaque3d>>()
    .add_render_command::<Opaque3d, DrawCustomPhaseItemCommands>()
    .add_systems(
        Render,
        prepare_custom_phase_item_buffers.in_set(RenderSystems::Prepare),
    )
    .add_systems(
        Render,
        queue_custom_phase_item.in_set(RenderSystems::Queue)
    );

    app.run();


}