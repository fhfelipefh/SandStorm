#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExoSuitChip {
    SeismicSonar,
    JetbootThruster,
    GravitationalMagnet,
    OsmoticRecycler,
    KineticDeflector,
    GliderModule,
    EvasiveReflexThruster,
    AsymptoticInfinityBarrier,
}

impl ExoSuitChip {
    pub const ALL: [ExoSuitChip; 8] = [
        ExoSuitChip::SeismicSonar,
        ExoSuitChip::JetbootThruster,
        ExoSuitChip::GravitationalMagnet,
        ExoSuitChip::OsmoticRecycler,
        ExoSuitChip::KineticDeflector,
        ExoSuitChip::GliderModule,
        ExoSuitChip::EvasiveReflexThruster,
        ExoSuitChip::AsymptoticInfinityBarrier,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::SeismicSonar => "seismic_sonar_chip",
            Self::JetbootThruster => "jetboot_module",
            Self::GravitationalMagnet => "gravitational_magnet_chip",
            Self::OsmoticRecycler => "osmotic_recycler_module",
            Self::KineticDeflector => "kinetic_deflector_chip",
            Self::GliderModule => "suit_glider_module",
            Self::EvasiveReflexThruster => "tactical_dodge_module",
            Self::AsymptoticInfinityBarrier => "mugen_infinity_module",
        }
    }

    pub fn incompatible_chip(self) -> Option<ExoSuitChip> {
        match self {
            Self::AsymptoticInfinityBarrier => Some(Self::EvasiveReflexThruster),
            Self::EvasiveReflexThruster => Some(Self::AsymptoticInfinityBarrier),
            _ => None,
        }
    }

    pub fn is_incompatible_with(self, other: Option<ExoSuitChip>) -> bool {
        other.is_some() && self.incompatible_chip() == other
    }
}

#[cfg(test)]
mod chip_rules {
    use super::*;

    #[test]
    fn ids_match_the_registered_items() {
        let ids: Vec<&str> = ExoSuitChip::ALL.iter().map(|chip| chip.id()).collect();
        assert_eq!(ids.len(), 8);
        assert!(ids.contains(&"mugen_infinity_module"));
        assert!(ids.contains(&"tactical_dodge_module"));
    }

    #[test]
    fn only_the_barrier_and_the_dodge_module_are_incompatible() {
        for chip in ExoSuitChip::ALL {
            let expected = match chip {
                ExoSuitChip::AsymptoticInfinityBarrier => Some(ExoSuitChip::EvasiveReflexThruster),
                ExoSuitChip::EvasiveReflexThruster => Some(ExoSuitChip::AsymptoticInfinityBarrier),
                _ => None,
            };
            assert_eq!(chip.incompatible_chip(), expected);
        }
        assert!(ExoSuitChip::AsymptoticInfinityBarrier.is_incompatible_with(Some(ExoSuitChip::EvasiveReflexThruster)));
        assert!(!ExoSuitChip::SeismicSonar.is_incompatible_with(None));
    }
}
