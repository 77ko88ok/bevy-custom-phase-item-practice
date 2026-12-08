use bevy_custom_phase_item_practice::*;

/// マーカーコンポーネント
/// メインワールドのエンティティに付与し、カスタムフェーズアイテム描画に含める

#[derive(Clone, Component, ExtractComponent)]
#[require(VisibilityClass)]
#[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]
#[extract_app(RenderApp)]
pub struct CustomRenderedEntity;

// レンダリングコマンド
// GPU描画パスTrackedRenddress内で実際のバッファバインドとドローコールを発行する
pub struct DrawCustomPhaseItem;

