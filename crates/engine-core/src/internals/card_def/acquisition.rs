use super::*;

/// A printed, continuously evaluated gain of other cards' upper effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectAcquisition {
    pub active_at: ActiveAt,
    pub turn: TurnScope,
    pub donors: EffectDonors,
    pub subset: EffectSubset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectDonors {
    Names(AbsorbedNames),
    Traits {
        traits: &'static [&'static str],
        level: Option<u8>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbsorbedNames {
    Exact(&'static [&'static str]),
    Contains(&'static [&'static str]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectSubset {
    Upper,
    Main,
    AllTurns,
}

impl EffectSubset {
    pub(crate) fn includes(self, turn: TurnScope, timing: Option<When>) -> bool {
        match self {
            Self::Upper => true,
            Self::Main => timing == Some(When::Main),
            Self::AllTurns => turn == TurnScope::Always,
        }
    }
}

/// A borrowed view of upper effects; card information and lower roles are never copied.
#[derive(Clone, Copy)]
pub(crate) struct EffectSet {
    pub(crate) definition: &'static CardDef,
    pub(crate) subset: EffectSubset,
}

impl EffectSet {
    pub(crate) fn effects(self) -> impl Iterator<Item = (usize, &'static Effect)> {
        self.definition
            .effects
            .iter()
            .enumerate()
            .filter(move |(_, effect)| {
                effect.active_at == ActiveAt::Top
                    && self.subset.includes(effect.turn, Some(effect.when))
            })
    }

    pub(crate) fn properties(self) -> impl Iterator<Item = (usize, Property)> {
        self.definition
            .properties
            .iter()
            .copied()
            .enumerate()
            .filter(move |(_, property)| {
                let included = self.subset == EffectSubset::Upper
                    || match property {
                        Property::DigiBurst(n) => self.definition.effects.iter().any(|effect| {
                            !matches!(effect.active_at, ActiveAt::Inherited | ActiveAt::Breeding | ActiveAt::Link | ActiveAt::Security | ActiveAt::Granted)
                                && self.subset.includes(effect.turn, Some(effect.when))
                                && effect.cost_clauses().iter().any(|clause| {
                                matches!(clause, CostClauseRef::Payment {
                                    clause: CostClauseId::DigiBurst,
                                    payment: CostPlan::One(CostPart::DigiBurst { count, .. } | CostPart::DigiBurstUpTo { count, .. }),
                                    ..
                                } if count == n)
                            })
                        }),
                        _ => false,
                    };
                included
                    && !matches!(
                        property,
                        Property::Succession { .. }
                            | Property::Overflow(_)
                            | Property::ArtsDigivolve
                    )
            })
    }
}

impl EffectSet {
    pub(crate) fn digivolve_into(self) -> Option<DigivolveIntoRestriction> {
        self.definition
            .digivolve_into
            .filter(|entry| self.subset.includes(entry.turn, None))
    }

    pub(crate) fn definition(self) -> &'static CardDef {
        self.definition
    }

    pub(crate) fn persistent(self) -> impl Iterator<Item = (usize, &'static Persistent)> {
        self.definition
            .persistent
            .iter()
            .enumerate()
            .filter(move |(_, entry)| self.subset.includes(entry.turn, None))
    }
    pub(crate) fn battle_mods(self) -> impl Iterator<Item = &'static BattleMod> {
        self.definition
            .battle_mods
            .iter()
            .filter(move |entry| self.subset.includes(entry.turn, None))
    }
    pub(crate) fn security_mods(self) -> impl Iterator<Item = &'static SecurityMod> {
        self.definition
            .security_mods
            .iter()
            .filter(move |entry| self.subset.includes(entry.turn, None))
    }
    pub(crate) fn digivolve_cost_mods(self) -> impl Iterator<Item = &'static DigivolveCostMod> {
        self.definition
            .digivolve_cost_mods
            .iter()
            .filter(move |entry| self.subset.includes(entry.turn, None))
    }
}

impl EffectSet {
    pub(crate) fn includes_passive(self, binding: PassiveEffectRef) -> bool {
        let includes = |turn| self.subset.includes(turn, None);
        match binding {
            PassiveEffectRef::Property(index) => self.properties().any(|(i, _)| i == index),
            PassiveEffectRef::Persistent(index) => self
                .definition
                .persistent
                .get(index)
                .is_some_and(|e| includes(e.turn)),
            PassiveEffectRef::BattleMod(index) => self
                .definition
                .battle_mods
                .get(index)
                .is_some_and(|e| includes(e.turn)),
            PassiveEffectRef::SecurityMod(index) => self
                .definition
                .security_mods
                .get(index)
                .is_some_and(|e| includes(e.turn)),
            PassiveEffectRef::DigivolveGrant(index) => self
                .definition
                .digivolve_grants
                .get(index)
                .is_some_and(|e| includes(e.turn)),
            PassiveEffectRef::DigivolveCostMod(index) => self
                .definition
                .digivolve_cost_mods
                .get(index)
                .is_some_and(|e| includes(e.turn)),
            PassiveEffectRef::Rule(index) => self
                .definition
                .rules
                .get(index)
                .is_some_and(|e| includes(e.turn)),
            PassiveEffectRef::BoardGrant(index) => self
                .definition
                .granted_board_effects
                .get(index)
                .is_some_and(|e| includes(e.turn)),
            PassiveEffectRef::XrosAlias(index) => {
                self.subset == EffectSubset::Upper
                    && self.definition.xros_also_named.get(index).is_some()
            }
            PassiveEffectRef::DnaTreatAs(index) => self
                .definition
                .dna_treat_as
                .get(index)
                .is_some_and(|entry| includes(entry.turn)),
            PassiveEffectRef::DigivolveInto(index) => index == 0 && self.digivolve_into().is_some(),
            PassiveEffectRef::LowLevelStackNames(index) => {
                index == 0
                    && self
                        .definition
                        .gains_low_level_stack_names
                        .is_some_and(includes)
            }
            PassiveEffectRef::SecurityAttackerRestriction(index) => {
                index == 0
                    && self
                        .definition
                        .cant_be_attacked_by_security_attacker
                        .is_some_and(includes)
            }
            PassiveEffectRef::Acquisition(index) => self
                .definition
                .effect_acquisitions
                .get(index)
                .is_some_and(|e| includes(e.turn)),
        }
    }

    pub(crate) fn text_refs(self) -> Vec<EffectRef> {
        self.definition
            .effect_texts
            .iter()
            .filter(|text| {
                text.section == EffectSection::Main
                    && (text.registrations.iter().any(|index| {
                        self.definition.effects.get(*index).is_some_and(|effect| {
                            self.subset.includes(effect.turn, Some(effect.when))
                        })
                    }) || text
                        .passive
                        .iter()
                        .any(|binding| self.includes_passive(*binding)))
            })
            .map(|text| EffectRef {
                card: self.definition.number.to_owned(),
                id: text.id.to_owned(),
            })
            .collect()
    }

    pub(crate) fn digivolve_grants(self) -> impl Iterator<Item = (usize, &'static DigivolveGrant)> {
        self.definition
            .digivolve_grants
            .iter()
            .enumerate()
            .filter(move |(_, entry)| self.subset.includes(entry.turn, None))
    }
}
