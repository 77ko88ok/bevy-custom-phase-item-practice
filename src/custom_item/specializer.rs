use bevy_custom_phase_item_practice::*;

struct CustomPhaseSpecializer;

#[derive(Copy, Clone, PartialEq, Eq, Hash, SpecializerKey)]
struct CustomPhaseKey(Msaa);

