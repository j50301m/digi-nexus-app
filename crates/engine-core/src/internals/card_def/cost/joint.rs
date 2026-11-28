use super::*;

/// Components whose resources cannot be spent twice by the same payment.
pub struct IndependentCosts {
    pub(super) first: CostPart,
    pub(super) then: [CostPart; 1],
}

macro_rules! suspend_materials {
    ($($name:ident { $($field:ident: $ty:ty),* $(,)? }),* $(,)?) => {
        /// A material payment that does not require another suspension.
        pub enum SuspendMaterial { $($name { $($field: $ty),* }),* }
        impl SuspendMaterial {
            const fn into_part(self) -> CostPart {
                match self { $(Self::$name { $($field),* } => CostPart::$name { $($field),* }),* }
            }
        }
    };
}

suspend_materials! {
ReturnFieldToHand {
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    },
TrashSameLevelPair {
        host: CostPlacementHost,
        level_prompt: &'static PromptRef,
        pair_prompt: &'static PromptRef,
    },
TrashOwnCard {
        sources: CostTrashSources,
        accept: fn(LiveCard<'_>) -> bool,
        prompt: &'static PromptRef,
    },
PlaceUnderTamerCard {
        destination: CostPlacementHost,
        accept: Option<fn(LiveCard<'_>) -> bool>,
        auto_single: bool,
        prompt: &'static PromptRef,
        bottom: bool,
    },
CycleTopToBottom {
        host: CostPlacementHost,
    },
ReturnDigivolutionToDeck {
        host: CostPlacementHost,
        accept: fn(LiveCard<'_>) -> bool,
        count: CostCardCount,
        distinct_names: bool,
        auto_all: bool,
        prompt: &'static PromptRef,
    },
TrashFieldTop {
        host: CostPlacementHost,
    },
TrashBattleOptions {
        count: u8,
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    }
}

/// A payment component with an engine-owned resource class.
pub struct CostStep<R> {
    part: CostPart,
    resource: std::marker::PhantomData<R>,
}

macro_rules! resource_classes {
    ($($name:ident),* $(,)?) => { $(pub enum $name {})* };
}
resource_classes! {
    Suspension, Material, Memory, Hand, BattleOption, Breeding, Battle,
    OwnSecurity, OpponentSecurity, Stored, Trash
}

mod sealed {
    pub trait IndependentAfter<R> {}
}
/// Only the engine can declare that two payment resource classes are independent.
pub trait IndependentAfter<R>: sealed::IndependentAfter<R> {}
macro_rules! independent_pairs {
    ($($first:ty => $second:ty),* $(,)?) => { $(
        impl sealed::IndependentAfter<$second> for $first {}
        impl IndependentAfter<$second> for $first {}
    )* };
}
independent_pairs! {
    Suspension => Material, Memory => Hand, BattleOption => Breeding,
    Battle => Breeding, OwnSecurity => OpponentSecurity, Stored => Trash
}

impl<R> CostStep<R> {
    const fn from_part(part: CostPart) -> Self {
        Self {
            part,
            resource: std::marker::PhantomData,
        }
    }
}
impl CostStep<Suspension> {
    pub const fn suspend_self() -> Self {
        Self::from_part(CostPart::SuspendSelf)
    }
}
impl CostStep<Material> {
    pub const fn material(material: SuspendMaterial) -> Self {
        Self::from_part(material.into_part())
    }
}
impl CostStep<Memory> {
    pub const fn pay_memory(amount: u8) -> Self {
        Self::from_part(CostPart::PayMemory { amount })
    }
}
impl CostStep<Hand> {
    pub const fn place_hand(
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
        auto_single: bool,
        bottom: bool,
    ) -> Self {
        Self::from_part(CostPart::PlaceThisHandUnder {
            candidates,
            prompt,
            auto_single,
            bottom,
        })
    }
}
impl CostStep<BattleOption> {
    pub const fn trash_option() -> Self {
        Self::from_part(CostPart::TrashSelfOption)
    }
}
impl CostStep<Breeding> {
    pub const fn move_breeding() -> Self {
        Self::from_part(CostPart::MoveOwnBreedingToBattle)
    }
    pub const fn trash_breeding(prompt: &'static PromptRef) -> Self {
        Self::from_part(CostPart::TrashBreeding {
            host: CostPlacementHost::Field {
                candidates: |ctx| ctx.game.breeding(ctx.controller).map(|i| i.iid()).collect(),
                prompt,
                auto_single: false,
            },
        })
    }
}
impl CostStep<Battle> {
    pub const fn delete_field(
        candidates: fn(&Ctx) -> Vec<Iid>,
        prompt: &'static PromptRef,
    ) -> Self {
        Self::from_part(CostPart::DeleteField {
            candidates,
            prompt,
            read: None,
            may_decline: false,
        })
    }
}
impl CostStep<OwnSecurity> {
    pub const fn trash_security(count: u8) -> Self {
        Self::from_part(CostPart::TrashSecurityTop {
            opponent: false,
            count,
        })
    }
}
impl CostStep<OpponentSecurity> {
    pub const fn trash_opponent_security(count: u8) -> Self {
        Self::from_part(CostPart::TrashSecurityTop {
            opponent: true,
            count,
        })
    }
}
impl CostStep<Stored> {
    pub const fn trash_tamer_stored(count: u8) -> Self {
        Self::from_part(CostPart::TrashOwnTamerStored { count })
    }
}
impl CostStep<Trash> {
    pub const fn place_trash_pair(
        first: CostTrashCard,
        second: CostTrashCard,
        host: CostPlacementHost,
    ) -> Self {
        Self::from_part(CostPart::PlaceOwnTrashPairUnder {
            first,
            second,
            host,
            host_first: false,
            include_self: false,
        })
    }
}

impl IndependentCosts {
    pub const fn new<A: IndependentAfter<B>, B>(first: CostStep<A>, second: CostStep<B>) -> Self {
        Self::pair(first.part, second.part)
    }

    const fn pair(first: CostPart, second: CostPart) -> Self {
        Self {
            first,
            then: [second],
        }
    }

    #[cfg(test)]
    pub const fn test_pair(first: CostPart, second: CostPart) -> Self {
        Self::pair(first, second)
    }
}

impl IndependentCosts {
    pub(super) fn select_field_pair(
        &self,
        ctx: &Ctx,
    ) -> Option<Result<(Vec<Op>, PaymentRequirements), NeedDecision>> {
        let choice = |part: &CostPart| -> Option<(&'static PromptRef, Vec<(Iid, Op)>)> {
            match part {
                CostPart::DeleteField { prompt, .. } => Some((
                    prompt,
                    part.candidates(ctx)
                        .into_iter()
                        .map(|iid| (iid.clone(), Op::Delete { iid }))
                        .collect(),
                )),
                CostPart::TrashBreeding { host } => Some((
                    host.prompt()?,
                    part.candidates(ctx)
                        .into_iter()
                        .map(|iid| (iid.clone(), Op::TrashBreedingDigimon { iid }))
                        .collect(),
                )),
                _ => None,
            }
        };
        let (first_prompt, first) = choice(&self.first)?;
        let (second_prompt, second) = choice(&self.then[0])?;
        let first: Vec<_> = first
            .into_iter()
            .filter_map(|(iid, op)| ctx.iid_top_card(&iid).map(|card| (iid, card, op)))
            .collect();
        let second: Vec<_> = second
            .into_iter()
            .filter_map(|(iid, op)| ctx.iid_top_card(&iid).map(|card| (iid, card, op)))
            .collect();
        let offset = first.len();
        let options = first
            .iter()
            .chain(&second)
            .map(|(_, card, _)| card.clone())
            .collect();
        let constraints = MaterialConstraints {
            eligible: (0..offset + second.len())
                .map(|i| vec![usize::from(i >= offset)])
                .collect(),
            capacities: vec![1, 1],
            wildcards: Vec::new(),
            limits: Vec::new(),
            conflicts: first
                .iter()
                .enumerate()
                .flat_map(|(i, (iid, _, _))| {
                    second
                        .iter()
                        .enumerate()
                        .filter(move |(_, (other, _, _))| other == iid)
                        .map(move |(j, _)| [i, offset + j])
                })
                .collect(),
        };
        Some(
            ctx.pick_materials_prompt(
                options,
                vec![CardZone::Battle; offset + second.len()],
                first
                    .iter()
                    .chain(&second)
                    .map(|(iid, _, _)| {
                        Some(PickLocation {
                            iid: iid.clone(),
                            position: None,
                        })
                    })
                    .collect(),
                vec![
                    GroupLabel::Text(first_prompt.text().clone()),
                    GroupLabel::Text(second_prompt.text().clone()),
                ],
                constraints,
                2,
                false,
                first_prompt,
            )
            .map(|selected| {
                let mut ops = Vec::new();
                let mut requirements = PaymentRequirements::default();
                for (start, choices) in [(0, &first), (offset, &second)] {
                    let before = ops.len();
                    if let Some(op) = selected.iter().find_map(|i| {
                        i.checked_sub(start)
                            .and_then(|i| choices.get(i))
                            .map(|(_, _, op)| op.clone())
                    }) {
                        ops.push(op);
                    }
                    requirements.push(before..ops.len());
                }
                (ops, requirements)
            }),
        )
    }
}
