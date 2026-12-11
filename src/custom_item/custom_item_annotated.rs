//! `src/custom_item/custom_item_annotated.rs`
//!
//! Bevy 0.20 対応。`custom_phase_item` 公式サンプルの `src/custom_item.rs` 相当を
//! アノテーション付きで解説したファイル。
//!
//! このファイルは学習・比較用として `src/custom_item/` 配下に配置します。
//! 元のモジュールを直接編集せず、参照用として保持します。
//!
//! 実際にビルドに組み込む場合は、親モジュール宣言を差し替えて
//! 重複定義を避けてください。
//! - `mod custom_item_annotated;` を追加
//! - `mod custom_item;` をコメントアウトまたは削除
//!
//! ============================================================================

use bevy_custom_phase_item_practice::*;

use std::mem::size_of;

/// 【マーカーコンポーネント: `CustomRenderedEntity`】
///
/// メインワールドのエンティティに付与し、カスタムフェーズアイテム描画の対象であることを示します。
///
/// ## 使用 API と役割
///
/// - **`#[derive(Clone, Component)]`** (`bevy_ecs::prelude::Component`):
///   ECS コンポーネントとして登録。エンティティにアタッチ可能にするために必須。
/// - **`#[derive(ExtractComponent)]`** (`bevy_render::extract_component::ExtractComponent`):
///   `ExtractSchedule` 実行時に、メインワールドのこのコンポーネントを
///   レンダーワールドへ自動抽出（同期）します。レンダースレッド側でも
///   `CustomRenderedEntity` を参照できるようになります。
/// - **`#[require(VisibilityClass)]`** (`bevy_camera::visibility::VisibilityClass`):
///   エンティティに `VisibilityClass` コンポーネントを自動付加。
///   Bevy の視界判定（カリング）システムがこのエンティティを「どのカメラから
///   見えるか」で分類するために必要です。
/// - **`#[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]`**:
///   エンティティ追加時に `visibility::add_visibility_class` フックを呼び出し、
///   `VisibilityClass` を初期化します。
/// - **`#[extract_app(RenderApp)]`**:
///   抽出先を `RenderApp`（レンダーワールド）に明示。デフォルトでは `RenderApp`
///   ですが、明示することで意図を明確にします。
///
/// Bevy 0.20 では `#[extract_app]` 属性で抽出先アプリを指定できるようになっています。
#[derive(Clone, Component, ExtractComponent)]
#[require(VisibilityClass)]
#[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]
#[extract_app(RenderApp)]
pub struct CustomRenderedEntity;

/// 【リソース: `PendingCustomPhaseItemQueues`】
///
/// レンダーワールドのリソース。各ビュー（カメラ）ごとの「前フレームにキューされた
/// エンティティ情報」を保持し、フェーズへの重複エンキューや不要エントリの
/// 除去に使用します。
///
/// ## 使用 API と役割
///
/// - **`#[derive(Default, Deref, DerefMut, Resource)]`**:
///   - `Default`: リソース初期化時にデフォルト値で構築。
///   - `Deref` / `DerefMut`: 内部の `PendingQueues` へ透過的にアクセス。
///   - `Resource` (`bevy_ecs::prelude::Resource`): レンダーワールドのリソースとして登録。
/// - **`pub struct PendingCustomPhaseItemQueues(pub PendingQueues)`**:
///   `PendingQueues` (`bevy_render::camera::PendingQueues`) をラップする Newtype パターン。
///   `PendingQueues` は各ビューの「前フレームキュー状態」を管理する Bevy 内部構造体です。
///
/// `init_resource::<PendingCustomPhaseItemQueues>()` によりレンダーワールドに
/// 登録され、`queue_custom_phase_item` システムで参照されます。
#[derive(Default, Deref, DerefMut, Resource)]
pub struct PendingCustomPhaseItemQueues(pub PendingQueues);

/// 【静的頂点データ: `VERTICES`】
///
/// 描画対象の三角形の頂点データ。`Vertex` 構造体の配列として定義し、
/// `CustomPhaseItemBuffers::from_world` から CPU → GPU へアップロードされます。
///
/// Bevy 0.20 では `static` として定義し、バッファ初期化時に参照します。
pub static VERTICES: [Vertex; 3] = [
    Vertex::new(
        Vec3::new(-0.866, -0.5, 0.5),
        Vec3::new(1.0, 0.0, 0.0),
    ),
    Vertex::new(
        Vec3::new(0.866, -0.5, 0.5),
        Vec3::new(0.0, 1.0, 0.0),
    ),
    Vertex::new(
        Vec3::new(0.0, 1.0, 0.5),
        Vec3::new(0.0, 0.0, 1.0),
    ),
];

// ============================================================================
// 補足: このファイルをビルドに組み込む場合
// ============================================================================
//
// 1. `src/custom_item.rs` のモジュール宣言を差し替え:
//
//    mod custom_item_annotated;   // 追加
//    // mod custom_item;          // 削除またはコメントアウト
//
// 2. `use custom_item::...` で参照するパスは、`custom_item_annotated` モジュール経由に
//    読み替えます（再エクスポート構造による）。
//
// 3. 元の `custom_item.rs` はディスク上に残しておき、参照用として比較に使ってください。
//
// ============================================================================
