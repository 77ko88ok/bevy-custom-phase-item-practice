//! `src/custom_item/specializer_annotated.rs`
//!
//! Bevy 0.20 対応。`custom_phase_item` 公式サンプルの `src/custom_item/specializer.rs` を
//! アノテーション付きで解説したファイル。
//!
//! レンダーパイプラインのバリアント特殊化（MSAA サンプル数によるパイプライン
/// キャッシュ分岐）を担当する `CustomPhaseSpecializer` と `CustomPhaseKey` を解説します。
//!
//! ============================================================================

use bevy_custom_phase_item_practice::*;

/// 【特殊化マーカー: `CustomPhaseSpecializer`】
///
/// `Variants<RenderPipeline, CustomPhaseSpecializer>` の特殊化ロジックを担当する
/// マーカー構造体です。パイプラインの「バリアント（変種）」を生成する際の
/// 設定変更を定義します。
///
/// ## 使用 API と役割
///
/// - **`impl Specializer<RenderPipeline> for CustomPhaseSpecializer`**:
///   `bevy_render::render_resource::Specializer<P>` トレイトを実装。
///   パイプラインディスクリプターを特殊化キーに基づいて変更し、
///   キャッシュ可能な `Canonical<Key>` を返します。
///
/// `Specializer` トレイトはレンダーパイプラインのバリアントシステムの中核で、
/// 同一シェーダー・同一ディスクリプターでも「MSAA サンプル数が異なる」などの
/// 理由で別々の `wgpu::RenderPipeline` としてキャッシュしたい場合に使用します。
pub struct CustomPhaseSpecializer;

/// 【特殊化キー: `CustomPhaseKey`】
///
/// パイプライン特殊化のキー。MSAA サンプル数を保持し、それに応じて
/// パイプラインのマルチサンプリング設定を変更します。
///
/// ## 使用 API と役割
///
/// - **`#[derive(Copy, Clone, PartialEq, Eq, Hash)]`**:
///   キーは `HashMap` ライクなバリアントキャッシュで使用されるため、
///   `Eq` + `Hash` が必須。`Copy` + `Clone` により値渡しが可能。
/// - **`#[derive(SpecializerKey)]`** (`bevy_render::render_resource::SpecializerKey`):
///   `bevy 0.20` で導入された派生マクロ。`Specializer` トレイトのキーとして
///   使用可能にするためのマーカー trait を自動実装します。
/// - **`pub struct CustomPhaseKey(pub Msaa)`**:
///   `Msaa` (`bevy_core_pipeline::Msaa`) はマルチサンプルアンチエイリアシングの
///   サンプル数設定（4x, 8x など）を保持するリソース/構造体です。
///
/// `CustomPhaseKey(*msaa)` とおり、キューシステムから `Msaa` のサンプル数を
/// 渡すことで、サンプル数ごとに異なるパイプラインバリアントを生成できます。
#[derive(Copy, Clone, PartialEq, Eq, Hash, SpecializerKey)]
pub struct CustomPhaseKey(pub Msaa);

/// 【`Specializer<RenderPipeline>` 実装】
///
/// `specialize` メソッドでパイプラインディスクリプターを変更し、
///  multisample.count をキーの MSAA サンプル数に設定します。
///
/// ## 使用 API と役割
///
/// - **`type Key = CustomPhaseKey`**:
///   この特殊化で使用するキー型を指定。
/// - **`fn specialize(&self, key: Self::Key, descriptor: &mut RenderPipelineDescriptor) -> Result<Canonical<Self::Key>, BevyError>`**:
///   - `key`: 特殊化キー（`CustomPhaseKey(Msaa)`）。
///   - `descriptor`: 変更対象の `RenderPipelineDescriptor`。ベース記述子をコピーしたもの。
///   - 戻り値 `Result<Canonical<Self::Key>, BevyError>`: 特殊化成功時に `Canonical<Key>` を返す。
///     `Canonical` は「正規化されたキー」で、キャッシュエントリのキーとして使用。
///
/// ここでは `descriptor.multisample.count = key.0.samples()` として、
/// MSAA サンプル数だけを変更し、それ以外はベース記述子のままにします。
impl Specializer<RenderPipeline> for CustomPhaseSpecializer {
    type Key = CustomPhaseKey;

    fn specialize(
        &self,
        key: Self::Key,
        descriptor: &mut RenderPipelineDescriptor,
    ) -> Result<Canonical<Self::Key>, BevyError> {
        descriptor.multisample.count = key.0.samples();
        Ok(key)
    }
}

// ============================================================================
// 補足: Bevy 0.20 における Specializer API の変更点
// ============================================================================
//
// - `SpecializerKey` は `bevy 0.20` で派生マクロとして導入されました。以前は
//   手動実装が必要だった場合があります。
// - `Specializer::<P>::specialize` の戻り値は `Result<Canonical<Self::Key>, BevyError>`。
//   エラー時はパイプライン生成をスキップできます（キューシステムで
//   `let Ok(pipeline_id) = ... else { continue; }` と処理）。
//
// ============================================================================
