use bevy_custom_phase_item_practice::*;

use crate::custom_item::SHADER_ASSET_PATH;
use crate::custom_item::specializer::CustomPhaseSpecializer;
use crate::custom_item::vertex::Vertex;


#[derive(Resource)]
pub struct CustomPhasePipeline {
    pub variants: Variants<RenderPipeline, CustomPhaseSpecializer>,
}

impl FromWorld for CustomPhasePipeline {
    fn from_world(world: &mut World) -> Self {

        let asset_server = world.resource::<AssetServer>();

        let shader = asset_server.load(SHADER_ASSET_PATH);

        let base_descriptor = RenderPipelineDescriptor{

            label: Some("custom render pipeline".into()),

            vertex: VertexState {

                shader: shader.clone(),

                buffers: vec![
                    VertexBufferLayout {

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

                    }
                ],
                ..default()

            },

            fragment: Some(
                FragmentState {
                    shader: shader.clone(),
                    targets: vec![
                        Some(ColorTargetState {
                            format: TextureFormat::Rgba8UnormSrgb,
                            blend: None,
                            write_mask: ColorWrites::ALL,
                        })
                    ],
                    ..default()
                }
            ),

            depth_stencil: Some(
                DepthStencilState {
                    format: CORE_3D_DEPTH_FORMAT,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(CompareFunction::Always),
                    stencil: default(),
                    bias: default(),
                }
            ),
            ..default()

        };

        let variants = Variants::new(CustomPhaseSpecializer, base_descriptor);

        Self { variants }

    }
}