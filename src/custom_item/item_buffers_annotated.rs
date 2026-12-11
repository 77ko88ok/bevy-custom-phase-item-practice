//! `src/custom_item/item_buffers_annotated.rs`
//!
//! Bevy 0.20 対応。`custom_phase_item` 公式サンプルの `src/custom_item/item_buffers.rs` を
//! アノテーション付きで解説したファイル。
//!
//! GPU 頂点バッファ（VBO）とインデックスバッファ（IBO）を保持するリソース
//! `CustomPhaseItemBuffers` と、その初期化システム・`FromWorld` 実装を解説します。
//!
//! ============================================================================

use bevy_custom_phase_item_practice::*;

use crate::custom_item::vertex::Vertex;
use crate::custom_item::{VERTICES};

/// 【GPU バッファリソース: `CustomPhaseItemBuffers`】
///
/// CPU 側で用意した頂点データ・インデックスデータを GPU メモリ（VRAM）へ
/// アップロードした結果を保持するレンダーワールドリソースです。
///
/// ## 使用 API と役割
///
/// - **`#[derive(Resource)]`** (`bevy_ecs::prelude::Resource`):
///   レンダーワールドのリソースとして登録。`RenderCommand` の `Param` (`SRes<Self>`)
///   から描画時に参照可能になります。
/// - **`vertices: RawBufferVec<Vertex>`**:
///   `RawBufferVec<T>` (`bevy_render::render_resource::RawBufferVec`) は Bevy が提供する
///   単純データ向け GPU バッファラッパーです。`T: Pod + Zeroable` を要求し、
///   内部で `wgpu::Buffer` を管理し、`write_buffer` で VRAM へ転送します。
/// - **`indices: RawBufferVec<u32>`**:
///   インデックスバッファ。`u32` は `IndexFormat::Uint32` に対応。
///
/// `RawBufferVec` は `bevy 0.20` で `bevy_render::render_resource` モジュールに
/// 所属します。バッファの作成・書き込み・破棄を RAII で管理します。
#[derive(Resource)]
pub struct CustomPhaseItemBuffers {
    pub vertices: RawBufferVec<Vertex>,
    pub indices: RawBufferVec<u32>,
}

/// 【システム: `prepare_custom_phase_item_buffers`】
///
/// `Render` スケジュールの `RenderSystems::Prepare` セットで実行され、
/// `CustomPhaseItemBuffers` リソースをレンダーワールドに初期化します。
///
/// ## 使用 API と役割
///
/// - **`mut commands: Commands`**:
///   `bevy_ecs::system::Commands`。エンティティ操作やリソース初期化をコマンドとして
///   キューイングし、スケジュール終了時に適用します。
/// - **`commands.init_resource::<CustomPhaseItemBuffers>()`**:
///   リソースが未登録なら `FromWorld::from_world` で構築して挿入。`CustomPhaseItemBuffers`
///   の `FromWorld` 実装（下記）が呼ばれ、`RenderDevice` / `RenderQueue` を使って
///   GPU バッファを作成・転送します。
///
/// Bevy 0.20 では `init_resource` は `FromWorld` または `Default` を使ってリソースを
/// 生成します。`CustomPhaseItemBuffers` は `FromWorld` を実装しているため、
/// こちらが優先されます。
pub fn prepare_custom_phase_item_buffers(mut commands: Commands) {
    commands.init_resource::<CustomPhaseItemBuffers>();
}

/// 【`FromWorld` 実装: `CustomPhaseItemBuffers`】
///
/// レンダーワールドの `World` から `RenderDevice` と `RenderQueue` を取得し、
/// 静的頂点データ `VERTICES` とインデックス `0..3` を GPU バッファへアップロードします。
///
/// ## 使用 API と役割
///
/// - **`world.resource::<RenderDevice>()`** (`bevy_render::renderer::RenderDevice`):
///   GPU デバイスへのアクセスハンドル。バッファ作成に使用。
/// - **`world.resource::<RenderQueue>()`** (`bevy_render::renderer::RenderQueue`):
///   GPU キューへのアクセスハンドル。CPU → GPU 転送コマンドを発行に使用。
/// - **`RawBufferVec::new(BufferUsages::VERTEX)`**:
///   頂点バッファ用途の `RawBufferVec` を生成。`BufferUsages::VERTEX` は
///   `wgpu::BufferUsages::VERTEX` で、頂点バッファとしてバインド可能にします。
/// - **`RawBufferVec::new(BufferUsages::INDEX)`**:
///   インデックスバッファ用途。`BufferUsages::INDEX` は `wgpu::BufferUsages::INDEX`。
/// - **`vbo.push(*vertex)` / `ibo.push(index)`**:
///   CPU 側メモリに頂点・インデックスを追加。まだ GPU 転送は行われません。
/// - **`vbo.write_buffer(render_device, render_queue)`**:
///   CPU メモリの内容を GPU バッファ（VRAM）へ転送。`bevy 0.20` で同期的に
///   転送コマンドをレンダーキューに記録します。
/// - **`ibo.write_buffer(render_device, render_queue)`**:
///   インデックスバッファも同様に転送。
///
/// ## Bevy 0.20 の注意点
///
/// `RenderDevice` / `RenderQueue` は `app.run()` 後（レンダーワールド初期化後）で
/// しか利用できません。そのため `FromWorld` は `sub_app_mut(RenderApp)` 直後の
/// setup 時ではなく、`Render` スケジュール内のシステム（`prepare_custom_phase_item_buffers`）
/// から `init_resource` 経由で呼ばれます。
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

        // VRAM への書き込み転送
        vbo.write_buffer(render_device, render_queue);
        ibo.write_buffer(render_device, render_queue);

        CustomPhaseItemBuffers {
            vertices: vbo,
            indices: ibo,
        }
    }
}

// ============================================================================
// 補足: API 整合性（Bevy 0.20）
// ============================================================================
//
// - `RawBufferVec::write_buffer(&self, render_device: &RenderDevice, render_queue: &RenderQueue)`
//   は `bevy 0.20` の `bevy_render::render_resource::RawBufferVec` に存在します。
// - `BufferUsages::VERTEX` / `BufferUsages::INDEX` は `wgpu::BufferUsages` を
//   `bevy_render::render_resource` から再エクスポートしたものです。
//
// ============================================================================
