use bevy_custom_phase_item_practice::*;

use crate::custom_item::vertex::Vertex;
use crate::custom_item::{
    VERTICES,
};

// CPUからアップロードされたGPU頂点バッファ（VBO）とインデックスバッファ（IBO）を保持するリソース
#[derive(Resource)]
pub struct CustomPhaseItemBuffers {
    vertices: RawBufferVec<Vertex>, // Bevyの単純データ向けGPUバッファラッパー
    indices: RawBufferVec<u32>,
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