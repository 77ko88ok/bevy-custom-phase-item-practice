use bevy_custom_phase_item_practice::*;

pub const SHADER_ASSET_PATH: &str = "shaders/custom_phase_item_annotated.wesl";

mod vertex;
use vertex::Vertex;


/// マーカーコンポーネント
/// メインワールドのエンティティに付与し、カスタムフェーズアイテム描画に含める

#[derive(Clone, Component, ExtractComponent)]
#[require(VisibilityClass)]
#[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]
#[extract_app(RenderApp)]
pub struct CustomRenderedEntity;

// GPUバッファリソース
// CPUからアップロードされたGPU頂点バッファとインデックスバッファを保持する李祖s－巣
#[derive(Resource)]
struct CustomPhaseItemBuffers {
    vertices: RawBufferVec<Vertex>,
    indices: RawBufferVec<u32>,
}

pub fn prepare_custom_phase_item_buffers(mut commands: Commands) {
    commands.init_resource::<CustomPhaseItemBuffers>();
}

#[derive(Default, Deref, DerefMut, Resource)]
pub struct PendingCustomPhaseItemQueues(pub PendingQueues);


// 本サンプルでは三角形を描写
static VERTICES: [Vertex; 3] = [
    Vertex::new(
        Vec3::new(-0.866, -0.5, 0.5), 
        Vec3::new(1.0, 0.0, 0.0)
    ),

    Vertex::new(
        Vec3::new(0.866, -0.5, 0.5),
        Vec3::new(0.0, 1.0, 0.0)
    ),

    Vertex::new(
        Vec3::new(0.0, 1.0, 0.5),
        Vec3::new(0.0, 0.0, 1.0)
    )
];