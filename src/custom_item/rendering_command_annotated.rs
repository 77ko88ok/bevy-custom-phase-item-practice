//! `src/custom_item/rendering_command_annotated.rs`
//!
//! Bevy 0.20 対応。`custom_phase_item` 公式サンプルの `src/custom_item/rendering_command.rs` を
//! アノテーション付きで解説したファイル。
//!
//! GPU 描画パス内で実際のバッファバインドとドローコールを発行するレンダリングコマンド
//! `DrawCustomPhaseItem` と、パイプライン設定とドローを組み合わせたタプル
//! `DrawCustomPhaseItemCommands` を解説します。
//!
//! ============================================================================

use bevy_custom_phase_item_practice::*;

use crate::custom_item::item_buffers::CustomPhaseItemBuffers;

/// 【レンダリングコマンド: `DrawCustomPhaseItem`】
///
/// GPU 描画パス（`TrackedRenderPass`）内で実際のバッファバインドとドローコールを
/// 発行する低レベルコマンド。`RenderCommand<P>` トレイトを実装します。
///
/// `Opaque3d` フェーズに登録され、各ビンアイテムの描画時に呼ばれます。
///
/// ## 使用 API と役割
///
/// - **`impl<P> RenderCommand<P> for DrawCustomPhaseItem where P: PhaseItem`**:
///   `bevy_render::render_phase::RenderCommand<P>` トレイトを実装。
///   `P: PhaseItem` の制約により、任意のフェーズアイテム型（ここでは
///   `Opaque3d` の `BinnedPhaseItem`）に対して動作します。
/// - **`type Param = SRes<CustomPhaseItemBuffers>`**:
///   描画時に必要なシステムパラメータ。`SRes<T>` は
///   `bevy_ecs::system::lifetimeless::SRes`（ライフタイムレスな `Res<T>`）。
///   レンダリングスレッドで安全にリソース参照を取得できます。
/// - **`type ViewQuery = ()`**:
///   ビュー（カメラ）コンポーネントクエリ。今回はビューごとのデータが不要なため
///   空タプル `()` とします。
/// - **`type ItemQuery = ()`**:
///   描画対象エンティティのコンポーネントクエリ。今回は個別エンティティデータが
///   不要なため空タプル `()` とします。
///
/// ## `fn render` メソッド
///
/// 実際の `wgpu` コマンドを記録するコアメソッドです。
///
/// - **`SystemParamItem<'w, '_, Self::Param>`**:
///   `Param` で要求したリソースの実行時インスタンス。`into_inner()` で
///   内部の `&CustomPhaseItemBuffers` 参照を取り出します。
/// - **`TrackedRenderPass<'w>`**:
///   `bevy_render::render_phase::TrackedRenderPass`。`wgpu::RenderPass` を Bevy が
///   ラップしたもので、`set_vertex_buffer` / `set_index_buffer` / `draw_indexed`
///   等の `wgpu` コマンドを記録します。
/// - **`pass.set_vertex_buffer(0, buffer.slice(..))`**:
///   スロット 0 に頂点バッファをバインド。`RawBufferVec::buffer()` で
///   `&wgpu::Buffer` を取得し、`.slice(..)` で全範囲を指定。
/// - **`pass.set_index_buffer(buffer.slice(..), IndexFormat::Uint32)`**:
///   インデックスバッファをバインド。フォーマットは `Uint32`（`u32` インデックス）。
/// - **`pass.draw_indexed(0..3, 0, 0..1)`**:
///   インデックス描画。インデックス範囲 `0..3`（3 インデックス）、
///   ベース頂点 `0`、インスタンス範囲 `0..1`（1 インスタンス）。
/// - **`RenderCommandResult::Success`**:
///   描画成功を返し、フェーズシステムに処理継続を通知します。
///
/// ## Bevy 0.20 の注意点
///
/// `RenderCommand<P>` は `bevy_render::render_phase::RenderCommand` トレイトで、
/// `render_phase` モジュールに所属します。`P: PhaseItem` 制約により、
/// `Opaque3d` などのビン型フェーズアイテムに適用可能です。
pub struct DrawCustomPhaseItem;

impl<P> RenderCommand<P> for DrawCustomPhaseItem
where
    P: PhaseItem,
{
    type Param = SRes<CustomPhaseItemBuffers>;

    type ViewQuery = ();

    type ItemQuery = ();

    fn render<'w>(
        _item: &P,
        _view: ROQueryItem<'w, '_, Self::ViewQuery>,
        _entity: Option<ROQueryItem<'w, '_, Self::ItemQuery>>,
        custom_phase_item_buffers: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        // SystemParamItem から内部リソース参照を取り出す
        let custom_phase_item_buffers = custom_phase_item_buffers.into_inner();

        // 1. スロット 0 に頂点バッファをバインド
        pass.set_vertex_buffer(
            0,
            custom_phase_item_buffers
                .vertices
                .buffer()
                .unwrap()
                .slice(..),
        );

        // 2. インデックスバッファをバインド（フォーマット: Uint32）
        pass.set_index_buffer(
            custom_phase_item_buffers
                .indices
                .buffer()
                .unwrap()
                .slice(..),
            IndexFormat::Uint32,
        );

        // 3. インデックス描画を実行（0～3 の 3 インデックス、1 インスタンス）
        pass.draw_indexed(0..3, 0, 0..1);

        RenderCommandResult::Success
    }
}

/// 【タプルレンダーコマンド: `DrawCustomPhaseItemCommands`】
///
/// レンダーパイプライン設定（`SetItemPipeline`）と、自作バッファバインド＆描画
///（`DrawCustomPhaseItem`）を順次実行するタプル型です。
///
/// ## 使用 API と役割
///
/// - **`SetItemPipeline`** (`bevy_render::render_phase::SetItemPipeline`):
///   描画前にパイプラインをバインドする組み込みレンダリングコマンド。
///   キューシステムで取得したパイプライン ID に基づいて `wgpu::RenderPipeline` を
///   `RenderPass` に設定します。
/// - **`DrawCustomPhaseItem`**:
///   上記で解説した自作のバッファバインド＋ドローコマンド。
///
/// タプル `(SetItemPipeline, DrawCustomPhaseItem)` は `RenderCommand` トレイトを
/// 自動実装し、2 つのコマンドを順次実行します。`add_render_command::<Opaque3d, DrawCustomPhaseItemCommands>()`
/// で `Opaque3d` フェーズに登録します。
pub type DrawCustomPhaseItemCommands = (SetItemPipeline, DrawCustomPhaseItem);

// ============================================================================
// 補足: RenderCommand トレイトの型パラメータ
// ============================================================================
//
// - `P: PhaseItem`: フェーズアイテム型。`Opaque3d` は `PhaseItem` を実装。
// - `SystemParamItem<P>`: `SRes<T>` 等のライフタイムレスパラメータの実行時展開。
// - `ROQueryItem<'w, '_, Q>`: 読み取り専用クエリアイテム。`Q = ()` の場合は単位型。
//
// ============================================================================
