//! `custom_phase_item_annotated.rs`
//! 
//! Bevy公式サンプル `custom_phase_item.rs` のアノテーション付き完全解説ファイル。
//! 既存のレンダーフェーズ（`Opaque3d`）に対して、Bevy標準の `Mesh` アセットや `Material` に依存せず、
//! 独自の頂点・インデックスバッファとカスタム `RenderCommand` を用いて描画コマンドをエンキュー（Queue）する方法を解説します。

use std::mem::size_of;
use bevy::{
    camera::{
        primitives::Aabb,
        visibility::{self, VisibilityClass},
    },
    core_pipeline::core_3d::{Opaque3d, Opaque3dBatchSetKey, Opaque3dBinKey, CORE_3D_DEPTH_FORMAT},
    ecs::{
        query::ROQueryItem,
        system::{lifetimeless::SRes, SystemParamItem},
    },
    mesh::VertexBufferLayout,
    prelude::*,
    render::{
        camera::{DirtySpecializations, PendingQueues},
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        mesh::allocator::MeshSlabs,
        render_phase::{
            AddRenderCommand, BinnedRenderPhaseType, DrawFunctions, InputUniformIndex, PhaseItem,
            RenderCommand, RenderCommandResult, SetItemPipeline, TrackedRenderPass,
            ViewBinnedRenderPhases,
        },
        render_resource::{
            BufferUsages, Canonical, ColorTargetState, ColorWrites, CompareFunction,
            DepthStencilState, FragmentState, IndexFormat, PipelineCache, RawBufferVec,
            RenderPipeline, RenderPipelineDescriptor, Specializer, SpecializerKey, TextureFormat,
            Variants, VertexAttribute, VertexFormat, VertexState, VertexStepMode,
        },
        renderer::{RenderDevice, RenderQueue},
        sync_world::MainEntityHashSet,
        view::{ExtractedView, RenderVisibleEntities},
        Render, RenderApp, RenderSystems,
    },
};
use bytemuck::{Pod, Zeroable};

/// 【マーカーコンポーネント: CustomRenderedEntity】
/// メインワールドのエンティティに付与し、カスタムフェーズアイテム描画の対象であることを示します。
/// 
/// - `#[derive(ExtractComponent)]`: `ExtractSchedule` 時にメインワールドからレンダーワールドへ自動同期します。
/// - `#[require(VisibilityClass)]`: Bevyの視界判定（Culling）システムにエンティティの分類を登録します。
/// - `on_add`: エンティティ追加時に `visibility::add_visibility_class` を呼ぶフックを設定します。
#[derive(Clone, Component, ExtractComponent)]
#[require(VisibilityClass)]
#[component(on_add = visibility::add_visibility_class::<CustomRenderedEntity>)]
#[extract_app(RenderApp)]
struct CustomRenderedEntity;

/// 【レンダリングコマンド: DrawCustomPhaseItem】
/// GPU描画パス（`TrackedRenderPass`）内で実際のバッファバインドとドローコールを発行する低レベルコマンド。
/// `RenderCommand<P>` トレイトを実装します。
struct DrawCustomPhaseItem;

impl<P> RenderCommand<P> for DrawCustomPhaseItem
where
    P: PhaseItem, // PhaseItem（ここではOpaque3dのBinnedPhaseItem）に対して動作
{
    /// `SystemParam`: 描画時に必要なレンダーワールドのリソースを指定。
    /// `SRes<T>` は `Res<T>` の無評価（Lifetimeless）形式。
    type Param = SRes<CustomPhaseItemBuffers>;

    /// ビュー（カメラ）コンポーネントのクエリ（今回は不要なため `()`）。
    type ViewQuery = ();

    /// 描画対象エンティティのコンポーネントのクエリ（今回は不要なため `()`）。
    type ItemQuery = ();

    /// 【fn render】
    /// 実際のwgpuコマンドを発行するコアメソッド。
    /// 
    /// - `_item`: 描画対象の `PhaseItem` 参照。
    /// - `_view`: カメラ/ビューのクエリ結果。
    /// - `_entity`: エンティティのクエリ結果。
    /// - `custom_phase_item_buffers`: `Param` で要求したGPUバッファリソース。
    /// - `pass`: コマンドを記録する `TrackedRenderPass` への可変参照。
    fn render<'w>(
        _item: &P,
        _view: ROQueryItem<'w, '_, Self::ViewQuery>,
        _entity: Option<ROQueryItem<'w, '_, Self::ItemQuery>>,
        custom_phase_item_buffers: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        // SystemParamItem から内部リソース参照を取り出す
        let custom_phase_item_buffers = custom_phase_item_buffers.into_inner();

        // 1. スロット0に頂点バッファをバインド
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

        // 3. インデックス描画を実行（0~3の3インデックス、1インスタンス）
        pass.draw_indexed(0..3, 0, 0..1);

        RenderCommandResult::Success
    }
}

/// 【GPUバッファリソース: CustomPhaseItemBuffers】
/// CPUからアップロードされたGPU頂点バッファ（VBO）とインデックスバッファ（IBO）を保持するリソース。
/// `RawBufferVec<T>` はBevyの単純データ向けGPUバッファラッパー。
#[derive(Resource)]
struct CustomPhaseItemBuffers {
    vertices: RawBufferVec<Vertex>,
    indices: RawBufferVec<u32>,
}

/// 【頂点構造体: Vertex】
/// C言語互換のメモリアレイアウト（`#[repr(C)]`）を持ち、`bytemuck::Pod` / `Zeroable` を実装して
/// 安全に生バイト列へ変換できるようにします。
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Vertex {
    position: Vec3, // 位置座標 (x, y, z) - 12 bytes
    pad0: u32,      // 16バイトアライメント用のパディング - 4 bytes
    color: Vec3,    // 頂点カラー (r, g, b) - 12 bytes
    pad1: u32,      // パディング - 4 bytes
}

impl Vertex {
    const fn new(position: Vec3, color: Vec3) -> Vertex {
        Vertex {
            position,
            color,
            pad0: 0,
            pad1: 0,
        }
    }
}

/// 【タプルレンダーコマンド: DrawCustomPhaseItemCommands】
/// レンダーパイプラインの設定（`SetItemPipeline`）と、自作のバッファバインド＆描画（`DrawCustomPhaseItem`）を順次実行するタプル。
type DrawCustomPhaseItemCommands = (SetItemPipeline, DrawCustomPhaseItem);

/// サンプル用の静的三角形頂点データ（原点付近に配置）
static VERTICES: [Vertex; 3] = [
    Vertex::new(Vec3::new(-0.866, -0.5, 0.5), Vec3::new(1.0, 0.0, 0.0)),
    Vertex::new(Vec3::new(0.866, -0.5, 0.5), Vec3::new(0.0, 1.0, 0.0)),
    Vertex::new(Vec3::new(0.0, 1.0, 0.5), Vec3::new(0.0, 0.0, 1.0)),
];

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .add_plugins(ExtractComponentPlugin::<CustomRenderedEntity>::default())
        .add_systems(Startup, setup);

    // RenderApp（レンダーワールド）に対する設定
    app.sub_app_mut(RenderApp)
        .init_resource::<CustomPhasePipeline>()
        .init_resource::<PendingCustomPhaseItemQueues>()
        .add_render_command::<Opaque3d, DrawCustomPhaseItemCommands>() // 既存のOpaque3dフェーズにコマンド登録
        .add_systems(
            Render,
            prepare_custom_phase_item_buffers.in_set(RenderSystems::Prepare),
        )
        .add_systems(Render, queue_custom_phase_item.in_set(RenderSystems::Queue));

    app.run();
}

fn setup(mut commands: Commands) {
    // メインワールドにカスタム描画エンティティを生成
    commands.spawn((
        Visibility::default(),
        Transform::default(),
        Aabb {
            center: Vec3A::ZERO,
            half_extents: Vec3A::splat(0.5),
        },
        CustomRenderedEntity,
    ));

    // カメラ生成
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn prepare_custom_phase_item_buffers(mut commands: Commands) {
    commands.init_resource::<CustomPhaseItemBuffers>();
}

#[derive(Default, Deref, DerefMut, Resource)]
pub struct PendingCustomPhaseItemQueues(pub PendingQueues);

/// 【システム: queue_custom_phase_item】
/// 可視判定された `CustomRenderedEntity` を、既存の `Opaque3d` フェーズのビン（Bin）へ投入します。
fn queue_custom_phase_item(
    pipeline_cache: Res<PipelineCache>,
    mut pipeline: ResMut<CustomPhasePipeline>,
    mut opaque_render_phases: ResMut<ViewBinnedRenderPhases<Opaque3d>>,
    opaque_draw_functions: Res<DrawFunctions<Opaque3d>>,
    views: Query<(&ExtractedView, &RenderVisibleEntities, &Msaa)>,
    dirty_specializations: Res<DirtySpecializations>,
    mut pending_custom_phase_item_queues: ResMut<PendingCustomPhaseItemQueues>,
    mut mesh_instances_queued_this_iteration_scratch_space: Local<MainEntityHashSet>,
) {
    // コマンドIDの取得
    let draw_custom_phase_item = opaque_draw_functions
        .read()
        .id::<DrawCustomPhaseItemCommands>();

    for (view, view_visible_entities, msaa) in views.iter() {
        let Some(opaque_phase) = opaque_render_phases.get_mut(&view.retained_view_entity) else {
            continue;
        };

        let Some(render_visible_mesh_entities) =
            view_visible_entities.get::<CustomRenderedEntity>()
        else {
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

        // 対象エンティティを巡回してキューに追加
        for (render_entity, main_entity) in dirty_specializations.iter_to_queue(
            view.retained_view_entity,
            render_visible_mesh_entities,
            &view_pending_custom_phase_item_queues.prev_frame,
            &mut mesh_instances_queued_this_iteration_scratch_space,
        ) {
            // パイプラインの特殊化（MSAAサンプル数に応じたキャッシュ検索）
            let Ok(pipeline_id) = pipeline
                .variants
                .specialize(&pipeline_cache, CustomPhaseKey(*msaa))
            else {
                continue;
            };

            // Opaque3dフェーズのビンにNonMeshタイプとして登録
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
                BinnedRenderPhaseType::NonMesh, // Bevy標準メッシュ前処理をスキップ
            );
        }
    }
}

struct CustomPhaseSpecializer;

#[derive(Resource)]
struct CustomPhasePipeline {
    variants: Variants<RenderPipeline, CustomPhaseSpecializer>,
}

impl FromWorld for CustomPhasePipeline {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        let shader = asset_server.load("shaders/custom_phase_item.wesl");

        let base_descriptor = RenderPipelineDescriptor {
            label: Some("custom render pipeline".into()),
            vertex: VertexState {
                shader: shader.clone(),
                buffers: vec![VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: VertexStepMode::Vertex,
                    attributes: vec![
                        VertexAttribute {
                            format: VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 0,
                        },
                        VertexAttribute {
                            format: VertexFormat::Float32x3,
                            offset: 16,
                            shader_location: 1,
                        },
                    ],
                }],
                ..default()
            },
            fragment: Some(FragmentState {
                shader: shader.clone(),
                targets: vec![Some(ColorTargetState {
                    format: TextureFormat::Rgba8UnormSrgb,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            depth_stencil: Some(DepthStencilState {
                format: CORE_3D_DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(CompareFunction::Always),
                stencil: default(),
                bias: default(),
            }),
            ..default()
        };

        let variants = Variants::new(CustomPhaseSpecializer, base_descriptor);

        Self { variants }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, SpecializerKey)]
struct CustomPhaseKey(Msaa);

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

impl FromWorld for CustomPhaseItemBuffers {
    fn from_world(world: &mut World) -> Self {
        let render_device = world.resource::<RenderDevice>();
        let render_queue = world.resource::<RenderQueue>();

        let mut vbo = RawBufferVec::new(BufferUsages::VERTEX);
        let mut ibo = RawBufferVec::new(BufferUsages::INDEX);

        for vertex in &VERTICES {
            vbo.push(*vertex);
        }
        for index in 0..3 {
            ibo.push(index);
        }

        // VRAMへの書き込み転送
        vbo.write_buffer(render_device, render_queue);
        ibo.write_buffer(render_device, render_queue);

        CustomPhaseItemBuffers {
            vertices: vbo,
            indices: ibo,
        }
    }
}
