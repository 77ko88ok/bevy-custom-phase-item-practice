use bevy_custom_phase_item_practice::*;

use crate::custom_item::pipeline::CustomPhasePipeline;
use crate::custom_item::rendering_command::DrawCustomPhaseItemCommands;
use crate::custom_item::CustomRenderedEntity;
use crate::custom_item::specializer::CustomPhaseKey;


// 可視判断されたCustomRenderedEntityを、Opaque3dフェーズのbinに加える

#[derive(Default, Deref, DerefMut, Resource)]
pub struct PendingCustomPhaseItemQueues(pub PendingQueues);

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

        let Some(Opaque_phase) = 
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
        for &main_entity in dirty_specializations.iter_to_dequeue(view.retained_view_entity, render_visible_mesh_entities) {
            opaque_phase.remove(main_entity);
        }

        // 対象エンティティを巡回してエンキュー
        for (render_entity, main_entity) in dirty_specializations.iter_to_queue(
            view.retained_view_entity,
            render_visible_mesh_entities,
            &view_pending_custom_phase_item_queues.prev_frame,
            &mut mesh_instances_queued_this_iteration_scratch_space
        ) {
            // パイプライン特殊化
            let Ok(pipeline_id) = 
                pipeline
                .variants
                .specialize(&pipeline_cache, CustomPhaseKey(*msaa))
            else {
                continue;
            };

            // Opaque3dフェーズのbinにnonmeshタイプとして登録
            // Bevy標準メッシュ前処理をスキップ
            opaque_phase.add(
                Opaque3dBatchSetKey {
                    draw_function: draw_custom_phase_item,
                    pipeline: pipeline_id,
                    material_bind_group_index: None,
                    lightmap_slab: None,
                    slabs: MeshSlabs::default(),
                },

                Opaque3dBinKey {
                    asset_id: AssetId::<Mesh>::default().untyped()
                },

                (*render_entity, *main_entity),

                InputUniformIndex::default(),

                BinnedRenderPhaseType::NonMesh, // Bevy標準メッシュ前処理をスキップ

            );

        }

    }
}