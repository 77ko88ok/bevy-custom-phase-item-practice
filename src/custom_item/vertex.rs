use bevy_custom_phase_item_practice::*;

// 頂点構造体
#[derive(Clone, Copy, Pod, Zeroable)] // bytemuck::Pod, Zeroableで生バイト列に変換
#[repr(C)] // C言語互換メモリレイアウト
pub struct Vertex {

    position: Vec3, //x, y, z
    pad0: u32, // パディング
    color: Vec3, // 頂点カラー　r,g,b
    pad1: u32, // パディング

}

impl Vertex {
    pub const fn new(position: Vec3, color: Vec3) -> Vertex {
        Vertex {
            position,
            color,
            pad0: 0,
            pad1: 1,
        }
    }
}
