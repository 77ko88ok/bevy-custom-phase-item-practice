//! `src/custom_item/pipeline_annotated.rs`
//!
//! Bevy 0.20 対応。`custom_phase_item` 公式サンプルの `src/custom_item/pipeline.rs` を
//! アノテーション付きで解説したファイル。
//!
//! レンダーパイプライン記述子とバリアントキャッシュを保持する
//! `CustomPhasePipeline` とその `FromWorld` 実装を解説します。
//!
//! ============================================================================

use bevy_custom_phase_item_practice::*;

use crate::custom_item::SHADER_ASSET_PATH;
use crate::custom_item::specializer::CustomPhaseSpecializer;
use crate::custom_item::vertex::Vertex;

/// 【レンダーパイプラインリソース: `CustomPhasePipeline`】
///
/// カスタム描画に使用する `wgpu::RenderPipeline` のベース記述子と、その
/// バリアントキャッシュ（`Variants`）を保持するレンダーワールドリソースです。
///
/// ## 使用 API と役割
///
/// - **`#[derive(Resource)]`** (`bevy_ecs::prelude::Resource`):
///   レンダーワールドリソースとして登録。
/// - **`variants: Variants<RenderPipeline, CustomPhaseSpecializer>`**:
///   `Variants<P, S>` (`bevy_render::render_resource::Variants`) は、
///   同一ベースディスクリプターから複数のバリアント（MSAA サンプル数違いなど）
///   を生成・キャッシュする仕組みです。`Specializer` トレイトを実装した
///   `S`（ここでは `CustomPhaseSpecializer`）を第 2 型パラメータに取ります。
///
/// キューシステムで `pipeline.variants.specialize(&pipeline_cache, CustomPhaseKey(*msaa))`
/// と呼び出すことで、MSAA サンプル数ごとに最適化されたパイプライン ID を
/// 取得できます。
#[derive(Resource)]
pub struct CustomPhasePipeline {
    pub variants: Variants<RenderPipeline, CustomPhaseSpecializer>,
}

/// 【`FromWorld` 実装: `CustomPhasePipeline`】
///
/// レンダーワールド初期化時にシェーダーアセットをロードし、
/// `RenderPipelineDescriptor` のベース記述子と `Variants` を構築します。
///
/// ## 使用 API と役割
///
/// - **`world.resource::<AssetServer>()`**:
///   `bevy_asset::AssetServer`。アセット（シェーダー、テクスチャ、メッシュ等）を
///   非同期ロードするためのエントリポイント。レンダーワールドでも利用可能。
/// - **`asset_server.load("shaders/custom_phase_item_annotated.wesl")`**:
///   WESL（Bevy 0.20 で導入された WGSL ラッパー/マクロ言語）シェーダーをロード。
///   `Handle<Shader>` が返り、パイプラインディスクリプターの `vertex.shader` /
///   `fragment.shader` に設定します。
/// - **`RenderPipelineDescriptor`** (`bevy_render::render_resource::RenderPipelineDescriptor`):
///   `wgpu::RenderPipelineDescriptor` を Bevy ラップした記述子。
///   頂点シェーダー・フラグメントシェーダー・頂点レイアウト・カラーターゲット
///   ・深度ステンシル等を指定します。
/// - **`VertexState`**:
///   頂点ステージの設定。`shader`（シェーダーハンドル）、`buffers`
///   （`VertexBufferLayout` のリスト）、エントリポイント等。
/// - **`VertexBufferLayout`**:
///   頂点バッファのメモリレイアウト。`array_stride`（1 頂点バイト数）、
///   `step_mode`（`Vertex` または `Instance`）、`attributes`（頂点属性リスト）。
/// - **`VertexAttribute`**:
///   頂点属性。`format`（`VertexFormat::Float32x3` 等）、`offset`（バイトオフセット）、
///   `shader_location`（シェーダー側の `@location` と対応）。
/// - **`FragmentState`**:
///   フラグメントステージ。`targets`（`ColorTargetState` のリスト）で出力フォーマット等。
/// - **`ColorTargetState`**:
///   カラー出力ターゲット。`format`（`TextureFormat::Rgba8UnormSrgb` 等）、
///   `blend`、 `write_mask`（`ColorWrites::ALL`）。
/// - **`DepthStencilState`**:
///   深度ステンシル設定。`format`（`CORE_3D_DEPTH_FORMAT`）、
///   `depth_write_enabled`、`depth_compare`、`stencil`、`bias`。
/// - **`Variants::new(CustomPhaseSpecializer, base_descriptor)`**:
///   ベース記述子と特殊化マーカーから `Variants` インスタンスを生成。
///
/// ## Bevy 0.20 のシェーダー形式
///
/// `shaders/custom_phase_item_annotated.wesl` は WESL 形式です。WESL は Bevy 0.20
/// で導入されたシェーダー記述言語で、WGSL をマクロ展開・型安全にラップしたもの。
/// `asset_server.load` で読み込むと、`Handle<Shader>` としてパイプラインに渡せます。
impl FromWorld for CustomPhasePipeline {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();

        let shader = asset_server.load(SHADER_ASSET_PATH);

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

// ============================================================================
// 補足: 頂点レイアウトとシェーダーの対応
// ============================================================================
//
// 本サンプルの頂点レイアウト（`VertexBufferLayout`）:
//
//   array_stride = 32 (size_of::<Vertex>)
//   step_mode    = Vertex
//   attributes:
//     - location 0: format Float32x3, offset 0   (position)
//     - location 1: format Float32x3, offset 16  (color, pad0 を挿入済み)
//
// シェーダー側 (`custom_phase_item_annotated.wesl`):
//
//   @location(0) position: vec3<f32>   // offset 0, 12 bytes
//   @location(1) color:    vec3<f32>   // offset 16, 12 bytes (pad0 により 16 境界)
//
// `offset: 16` は `position` (12 bytes) + `pad0` (4 bytes) = 16 bytes に相当します。
// `size_of::<Vertex>() = 32` が `array_stride` となり、次の頂点まで 32 バイト進みます。
//
// ============================================================================
