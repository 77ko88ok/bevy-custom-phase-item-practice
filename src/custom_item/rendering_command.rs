use bevy_custom_phase_item_practice::*;

use crate::custom_item::item_buffers::CustomPhaseItemBuffers;

// レンダリングコマンド
// GPU描画パスTrackedRenddress内で実際のバッファバインドとドローコールを発行する
pub struct DrawCustomPhaseItem;


impl<P> RenderCommand<P> for DrawCustomPhaseItem where P: PhaseItem, {
    
    type Param = SRes<CustomPhaseItemBuffers>;

    type ViewQuery = ();

    type ItemQuery = ();

    // 実際のwgpuコマンド発行メソッド
    fn render<'w> (
        _item: &P,
        _view: ROQueryItem<'w, '_, Self::ViewQuery>,
        _entity: Option<ROQueryItem<'w, '_, Self::ItemQuery>>,
        custom_phase_item_buffers: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,

    ) -> RenderCommandResult {

        // SystemParamItemから内部リソース参照を取り出す
        let custom_phase_item_buffers = custom_phase_item_buffers.into_inner();

        // スロット0に頂点バッファをバインド
        // 個々の処理の中身？
        pass.set_vertex_buffer(
            0,
            custom_phase_item_buffers
            .vertices
            .buffer()
            .unwrap()
            .slice(..),
        );

        // インデックスバッファをバインド
        pass.set_index_buffer(
            custom_phase_item_buffers
            .indices
            .buffer()
            .unwrap()
            .slice(..),

            IndexFormat::Uint32,

        );

        // インデックス描画を実行
        // 0～3の3インデックス、1インスタンス
        pass.draw_indexed(0..3, 0, 0..1);

        RenderCommandResult::Success

    }

}

// レンダーパイプラインの設定SetItemPipelineと、自作バッファバインド・描画DrawCustomPhaseItemを受持実行するタプル
pub type DrawCustomPhaseItemCommands = (
    SetItemPipeline,
    DrawCustomPhaseItem,
);
