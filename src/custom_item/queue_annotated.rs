//! `src/custom_item/queue_annotated.rs`
//!
//! Bevy 0.20 対応。`custom_phase_item` 公式サンプルの `src/custom_item/queue.rs` を
//! アノテーション付きで解説したファイル。
//!
//! 可視判定（カリング）済みの `CustomRenderedEntity` を、既存の `Opaque3d` フェーズの
//! ビン（Bin）にエンキュー（登録）する `queue_custom_phase_item` システムと、
//! 関連リソース `PendingCustomPhaseItemQueues` を解説します。
//!
//! ============================================================================

use bevy_custom_phase_item_practice::*;

use crate::custom_item::pipeline::CustomPhasePipeline;
use crate::custom_item::rendering_command::DrawCustomPhaseItemCommands;
use crate::custom_item::CustomRenderedEntity;
use crate::custom_item::PendingCustomPhaseItemQueues;
use crate::custom_item::specializer::CustomPhaseKey;

// ============================================================================
// リソース: PendingCustomPhaseItemQueues
// ============================================================================
//
// ※重複定義の回避のため、本型の定義は `src/custom_item/custom_item.rs`（親モジュール）
// に一本化しています。ここでは `use crate::custom_item::PendingCustomPhaseItemQueues;`
// でインポートして使用します。
//
// 過去に `queue.rs` 内でも同名の構造体を定義していましたが、これは `custom_item::`
// と `custom_item::queue::` の別型として扱われ、`init_resource` で登録した型と
// システムが参照する型が不一致になり、`bevy_ecs` で "Resource does not exist"
// パニックを引き起こす原因となりました（Bevy 0.20 で確認）。
// ============================================================================

/// 【システム: `queue_custom_phase_item`】
///
/// `Render` スケジュールの `RenderSystems::Queue` セットで実行され、
/// 可視判定済みの `CustomRenderedEntity` を `Opaque3d` フェーズのビンへ登録します。
///
/// ## 使用 API と役割（システムパラメータ）
///
/// - **`pipeline_cache: Res<PipelineCache>`**:
///   `bevy_render::render_resource::PipelineCache`。`wgpu::RenderPipeline` のキャッシュ。
///   `specialize` 呼び出し時にパイプラインのコンパイル・キャッシュ参照に使用。
/// - **`mut pipeline: ResMut<CustomPhasePipeline>`**:
///   `CustomPhasePipeline`（`pipeline_annotated.rs` 参照）。`Variants<RenderPipeline, ...>` を
///   保持し、`specialize` で MSAA サンプル数ごとのパイプライン ID を取得。
/// - **`mut opaque_render_phases: ResMut<ViewBinnedRenderPhases<Opaque3d>>`**:
///   `ViewBinnedRenderPhases<Opaque3d>` (`bevy_render::render_phase::ViewBinnedRenderPhases`)。
///   `HashMap<RetainedViewEntity, BinnedRenderPhase<Opaque3d>>` を内部に持ち、
///   ビューごとのビンフェーズを管理。`get_mut` / `add` / `remove` でアイテムを操作。
/// - **`opaque_draw_functions: Res<DrawFunctions<Opaque3d>>`**:
///   `DrawFunctions<Opaque3d>` (`bevy_render::render_phase::draw::DrawFunctions`)。
///   `Opaque3d` フェーズに登録されたドロー関数のコレクション。
///   `.read().id::<DrawCustomPhaseItemCommands>()` でコマンド ID を取得。
/// - **`views: Query<(&ExtractedView, &RenderVisibleEntities, &Msaa)>`**:
///   ビュー（カメラ）エンティティのクエリ。
///   - `ExtractedView` (`bevy_render::view::ExtractedView`): 抽出されたビュー情報。
///     `retained_view_entity` でビュー固有 ID を取得。
///   - `RenderVisibleEntities` (`bevy_render::view::RenderVisibleEntities`):
///     可視判定済みエンティティのセット。`get::<T>()` で特定コンポーネントを持つ
///     エンティティリストを取得。
///   - `Msaa` (`bevy_core_pipeline::Msaa`): MSAA サンプル数。パイプライン特殊化キーに使用。
/// - **`dirty_specializations: Res<DirtySpecializations>`**:
///   `DirtySpecializations` (`bevy_render::camera::DirtySpecializations`)。
///   パイプライン特殊化が変更されたエンティティを追跡。`iter_to_dequeue` /
///   `iter_to_queue` で古い要素の削除と新しい要素の追加を行う。
/// - **`mut pending_custom_phase_item_queues: ResMut<PendingCustomPhaseItemQueues>`**:
///   各ビューの前フレームキュー状態。`prepare_for_new_frame` で今回のフレーム用に初期化。
/// - **`mut mesh_instances_queued_this_iteration_scratch_space: Local<MainEntityHashSet>`**:
///   `Local<MainEntityHashSet>` (`bevy_render::sync_world::MainEntityHashSet`)。
///   システム呼び出し間で状態を保持するスクラッチ領域。重複エンキュー防止に使用。
///
/// ## 処理の流れ
///
/// 1. **コマンド ID 取得**:
///    `opaque_draw_functions.read().id::<DrawCustomPhaseItemCommands>()` で、
///    `Opaque3d` フェーズにおける `DrawCustomPhaseItemCommands` の描画関数 ID を取得。
///
/// 2. **ビューごとに処理**:
///   `views.iter()` で各カメラビューを巡回。`view.retained_view_entity` をキーに
///   `opaque_render_phases` から対応するビンフェーズを取得。
///
/// 3. **可視エンティティの取得**:
///   `view_visible_entities.get::<CustomRenderedEntity>()` で、当該ビューから見て
///   可視な `CustomRenderedEntity` エンティティリストを取得。なければスキップ。
///
/// 4. **フレーム初期化**:
///   `pending_custom_phase_item_queues.prepare_for_new_frame(view.retained_view_entity)` で、
///   今回のフレーム用にキュー状態を初期化。
///
/// 5. **古い要素のデキュー（削除）**:
///   `dirty_specializations.iter_to_dequeue(...)` で、パイプライン特殊化が変更になり
///   再登録が必要な古いビンアイテムを `opaque_phase.remove(main_entity)` で削除。
///
/// 6. **新しい要素のエンキュー（登録）**:
///   `dirty_specializations.iter_to_queue(...)` で、今回新しく登録すべき
///   `(render_entity, main_entity)` ペアを巡回。
///   - `pipeline.variants.specialize(&pipeline_cache, CustomPhaseKey(*msaa))` で
///     MSAA サンプル数ごとのパイプライン ID を取得。
///   - `opaque_phase.add(...)` で `Opaque3d` ビンへ登録。
///     - `Opaque3dBatchSetKey`: ドロー関数 ID、パイプライン ID、マテリアルバイン
///       グループインデックス（None）、ライトマップスラブ（None）、メッシュスラブ
///       （デフォルト）。
///     - `Opaque3dBinKey`: `AssetId::<Mesh>::default().untyped()`（本サンプルでは
///       メッシュアセットを使用しないためデフォルト）。
///     - `(*render_entity, *main_entity)`: レンダーエンティティとメインエンティティ。
///     - `InputUniformIndex::default()`: 入力ユニフォームインデックス（デフォルト）。
///     - `BinnedRenderPhaseType::NonMesh`: Bevy 標準のメッシュ前処理（GPU プリプロセッ
///      シング等）をスキップ。独自バッファを使用するため必須。
///
/// ## Bevy 0.20 における注意点
///
/// - `BinnedRenderPhaseType::NonMesh` は Bevy 標準メッシュ処理をスキップするマーカー。
///   独自頂点バッファ・インデックスバッファを使用するサンプルではこれを指定し、
///   メッシュアセット依存の前処理を回避します。
/// - `AssetId::<Mesh>::default().untyped()` は、メッシュアセットを使わない場合の
///   プレースホルダーとして使用。
/// - `DirtySpecializations::iter_to_dequeue` / `iter_to_queue` は `bevy 0.20` で
///   `bevy_render::camera::DirtySpecializations` に提供されるメソッド。
pub fn queue_custom_phase_item(
    pipeline_cache: Res<PipelineCache>,
    mut pipeline: ResMut<CustomPhasePipeline>,
    mut opaque_render_phases: ResMut<ViewBinnedRenderPhases<Opaque3d>>,
    opaque_draw_functions: Res<DrawFunctions<Opaque3d>>,
    views: Query<(&ExtractedView, &RenderVisibleEntities, &Msaa)>,
    dirty_specializations: Res<DirtySpecializations>,
    mut pending_custom_phase_item_queues: ResMut<PendingCustomPhaseItemQueues>,
    mut mesh_instances_queued_this_iteration_scratch_space: Local<MainEntityHashSet>,
) {
    // コマンドID取得
    let draw_custom_phase_item =
        opaque_draw_functions.read().id::<DrawCustomPhaseItemCommands>();

    for (view, view_visible_entities, msaa) in views.iter() {
        let Some(opaque_phase) =
            opaque_render_phases.get_mut(&view.retained_view_entity) else {
                continue;
            };

        let Some(render_visible_mesh_entities) =
            view_visible_entities.get::<CustomRenderedEntity>() else {
                continue;
            };

        let view_pending_custom_phase_item_queues =
            pending_custom_phase_item_queues.prepare_for_new_frame(view.retained_view_entity);

        // 再特殊化が必要な古い要素をデキュー
        for &main_entity in dirty_specializations
            .iter_to_dequeue(view.retained_view_entity, render_visible_mesh_entities)
        {
            opaque_phase.remove(main_entity);
        }

        // 対象エンティティを巡回してエンキュー
        for (render_entity, main_entity) in dirty_specializations.iter_to_queue(
            view.retained_view_entity,
            render_visible_mesh_entities,
            &view_pending_custom_phase_item_queues.prev_frame,
            &mut mesh_instances_queued_this_iteration_scratch_space,
        ) {
            // パイプラインの特殊化（MSAA サンプル数に応じたキャッシュ検索）
            let Ok(pipeline_id) =
                pipeline.variants.specialize(&pipeline_cache, CustomPhaseKey(*msaa))
            else {
                continue;
            };

            // Opaque3d フェーズのビンに NonMesh タイプとして登録
            // Bevy 標準メッシュ前処理をスキップ
            opaque_phase.add(
                Opaque3dBatchSetKey {
                    draw_function: draw_custom_phase_item,
                    pipeline: pipeline_id,
                    material_bind_group_index: None,
                    lightmap_slab: None,
                    slabs: MeshSlabs::default(),
                },
                Opaque3dBinKey {
                    asset_id: AssetId::<Mesh>::default().untyped(),
                },
                (*render_entity, *main_entity),
                InputUniformIndex::default(),
                BinnedRenderPhaseType::NonMesh,
            );
        }
    }
}

// ============================================================================
// 補足: Opaque3dBatchSetKey / Opaque3dBinKey のフィールド意味
// ============================================================================
//
// - `draw_function`: `DrawFunctions<Opaque3d>` 内での関数ID。描画時に呼ばれるコマンド。
// - `pipeline`: `Variants::specialize` で取得したパイプラインID。
// - `material_bind_group_index`: マテリアルバインドグループ。None でマテリアル未使用。
// - `lightmap_slab`: ライトマップスラブ。None で未使用。
// - `slabs`: `MeshSlabs`。メッシュスラブ管理。default() で空。
// - `asset_id`: メッシュアセットID。default().untyped() で未指定。
// - `BinnedRenderPhaseType::NonMesh`: メッシュ前処理スキップフラグ。
//
// ============================================================================
