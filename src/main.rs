use bevy_custom_phase_item_practice::*;

mod custom_item;
use custom_item::*;

fn main() {

    let mut app = App::new();
    
    app
    .add_plugins(DefaultPlugins)
    .add_plugins(ExtractComponentPlugin::<CustomRenderedEntity>::default())
    .add_systems(Startup, setup);

    app
    .sub_app_mut(RenderApp)
    .init_resource::<CustomPhasePlpeline>()
    .init_resource::<PendingCustomPhaseItemQueues>()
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

fn setup(mut commands: Commands) {

    // メインワールドにカスタム描画エンティティを生成する
    commands.spawn(
        (
            Visibility::default(),
            Transform::default(),
            Aabb {
                center: Vec3A::ZERO,
                half_extents: Vec3A::splat(0.5),
            },
            CustomRenderEntity,
        )
    );

    // カメラを生成する
    commands.spawn(
        (
            Camera3d::default(),
            Transform::from_xyz(0.0, 0.0, 1.0).looking_at(
                Vec3::ZERO,
                Vec3::Y,
            )
        )
    );



}