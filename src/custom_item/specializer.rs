use bevy_custom_phase_item_practice::*;

pub struct CustomPhaseSpecializer;

#[derive(Copy, Clone, PartialEq, Eq, Hash, SpecializerKey)]
pub struct CustomPhaseKey(pub Msaa);

impl Specializer<RenderPipeline> for CustomPhaseSpecializer {

    type Key = CustomPhaseKey;

    fn specialize (

        &self,
        key: Self::Key,
        descriptor: &mut RenderPipelineDescriptor,

    ) -> Result<Canonical<Self::Key>, BevyError> {
        
        descriptor.multisample.count = key.0.samples();

        Ok(key)

    }
}

