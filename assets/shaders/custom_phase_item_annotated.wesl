//! `custom_phase_item_annotated.wesl`
//!
//! `custom_phase_item.rs` 用のWESL (WGSL) シェーダー。
//! クリップ空間座標の直列出力と頂点カラーのパススルー処理を行います。

/// 頂点バッファレイアウトと位置指定を一致させた入力構造体
struct Vertex {
    /// location(0): Vec3 position (12bytes)
    @location(0) position: vec3<f32>,
    /// location(1): Vec3 color (12bytes, offset 16)
    @location(1) color: vec3<f32>,
};

/// 頂点シェーダーからフラグメントシェーダーへの出力インターフェース
struct VertexOutput {
    /// GPU標準組み込み変数: クリップ空間位置
    @builtin(position) clip_position: vec4<f32>,
    /// フラグメントへ渡す補間頂点カラー
    @location(0) color: vec3<f32>,
};

/// 【頂点シェーダー: vertex】
/// MVP行列変換を行わず、頂点位置をそのままクリップ空間座標として出力するシンプルな頂点シェーダー。
@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var vertex_output: VertexOutput;
    // position.xyz をそのままクリップ座標 (w=1.0) に適用
    vertex_output.clip_position = vec4(vertex.position.xyz, 1.0);
    vertex_output.color = vertex.color;
    return vertex_output;
}

/// 【フラグメントシェーダー: fragment】
/// 補間された頂点カラーを受け取り、アルファ値 1.0 の RGBA カラーを出力する。
@fragment
fn fragment(vertex_output: VertexOutput) -> @location(0) vec4<f32> {
    return vec4(vertex_output.color, 1.0);
}
