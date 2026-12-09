use bevy_custom_phase_item_practice::*;

use crate::custom_item::CustomRenderedEntity;

pub fn setup(mut commands: Commands) {

    // メインワールドにカスタム描画エンティティを生成する
    commands.spawn(
        (
            Visibility::default(),
            Transform::default(),
            Aabb {
                center: Vec3A::ZERO,
                half_extents: Vec3A::splat(0.5),
            },
            CustomRenderedEntity,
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