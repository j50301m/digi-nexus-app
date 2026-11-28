use super::*;

/// Sources available to a printed-play-cost selection; private hands belong to the chooser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BudgetSourceData<I: crate::IdentityFamily> {
    Hand,
    Trash(Pid),
    Under(I::Instance),
}

pub type BudgetSource = BudgetSourceData<crate::RuntimeIdentities>;

/// One shared printed-play-cost budget and selected-card count.
#[derive(Clone, Copy, Debug)]
pub struct CardBudget {
    min_total: i32,
    cap: i32,
    min_count: usize,
    max_count: Option<usize>,
}

impl CardBudget {
    pub const fn printed_play_cost(cap: i32) -> Self {
        Self {
            min_total: 0,
            cap,
            min_count: 0,
            max_count: None,
        }
    }

    pub const fn exact_printed_play_cost(total: i32) -> Self {
        Self {
            min_total: total,
            cap: total,
            min_count: 0,
            max_count: None,
        }
    }

    pub const fn count(mut self, min: usize, max: usize) -> Self {
        self.min_count = min;
        self.max_count = Some(max);
        self
    }
}

/// A selected physical copy; only the chooser can issue a source used by settlement.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
pub struct SelectedBudgetCardData<I: crate::IdentityFamily> {
    location: BudgetLocationData<I>,
    reference: I::Card,
    position: usize,
}

pub type SelectedBudgetCard = SelectedBudgetCardData<crate::RuntimeIdentities>;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize"
))]
enum BudgetLocationData<I: crate::IdentityFamily> {
    Hand(Pid),
    Trash(Pid),
    Under(I::Instance),
}

type BudgetLocation = BudgetLocationData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> SelectedBudgetCardData<I> {
    /// The original position, for wrapper APIs and display; execution follows the physical copy.
    pub fn position(&self) -> usize {
        self.position
    }
}

impl SelectedBudgetCard {
    pub(in crate::internals) fn resolve(self, game: &Game) -> Option<PlaySource> {
        let (player, zone, cards) = match self.location {
            BudgetLocation::Hand(p) => (p, Zone::Hand, &game.player(p)?.hand),
            BudgetLocation::Trash(p) => (p, Zone::Trash, &game.player(p)?.trash),
            BudgetLocation::Under(host) => {
                let inst = crate::state::field_instance(game, host)?;
                let position = inst
                    .stack
                    .iter()
                    .take(inst.under_len())
                    .position(|slot| !slot.face_down && slot.card.identity == self.reference)?;
                return Some(PlaySource::Under {
                    card: SelectedUnderCard::at(game, host, position),
                });
            }
        };
        let index = cards
            .iter()
            .position(|card| card.identity == self.reference)?;
        Some(PlaySource::Zone {
            player,
            zone,
            index,
        })
    }
}

pub(super) fn pick(
    ctx: &Ctx,
    sources: &[(BudgetSource, CardFilter)],
    budget: CardBudget,
    prompt: &PromptRef,
    accepts: impl Fn(LiveCard<'_>) -> bool,
) -> Result<Vec<SelectedBudgetCard>, NeedDecision> {
    let mut choices = Vec::new();
    let mut options = Vec::new();
    let mut zones = Vec::new();
    let mut owners = Vec::new();
    let mut values = Vec::new();
    let mut locations = Vec::new();
    for &(source, filter) in sources {
        let (location, zone, owner, cards): (_, _, _, Vec<(usize, &CardInstance)>) = match source {
            BudgetSource::Hand => {
                let allowed =
                    ctx.inspect_zone_cards(ctx.controller, ctx.controller, CardZone::Hand);
                if allowed.is_empty() {
                    continue;
                }
                let Some(player) = ctx.runtime_board().raw().player(ctx.controller) else {
                    continue;
                };
                (
                    BudgetLocation::Hand(ctx.controller),
                    CardZone::Hand,
                    ctx.controller,
                    player.hand.iter().enumerate().collect(),
                )
            }
            BudgetSource::Trash(owner) => {
                let Some(player) = ctx.runtime_board().raw().player(owner) else {
                    continue;
                };
                (
                    BudgetLocation::Trash(owner),
                    CardZone::Trash,
                    owner,
                    player.trash.iter().enumerate().collect(),
                )
            }
            BudgetSource::Under(host) => {
                let Some((owner, _, _)) =
                    crate::state::find_field_instance(ctx.runtime_board().raw(), host)
                else {
                    continue;
                };
                let Some(inst) = crate::state::field_instance(ctx.runtime_board().raw(), host)
                else {
                    continue;
                };
                let zone = if inst
                    .stack
                    .last()
                    .and_then(StackCard::face_up)
                    .and_then(|card| ctx.registry.raw().get(card))
                    .is_some_and(|def| def.card_type == CardType::Tamer)
                {
                    CardZone::UnderTamer
                } else {
                    CardZone::Under
                };
                (
                    BudgetLocation::Under(host),
                    zone,
                    owner,
                    inst.stack
                        .iter()
                        .take(inst.under_len())
                        .enumerate()
                        .filter_map(|(i, slot)| slot.face_up_copy().map(|card| (i, card)))
                        .collect(),
                )
            }
        };
        for (position, card) in cards {
            let Some(def) = ctx.registry.get(card.number()) else {
                continue;
            };
            // §2-6/2-7: an Option's stored numeric cost is a use cost.
            if def.is_option_card() {
                continue;
            }
            let Some(value) = def.printed_play_cost().raw() else {
                continue;
            };
            let chosen = SelectedBudgetCard {
                location,
                reference: card.identity,
                position,
            };
            if value < 0
                || !filter.matches(Some(def))
                || !accepts(def)
                || choices
                    .iter()
                    .any(|c: &SelectedBudgetCard| c.reference == chosen.reference)
            {
                continue;
            }
            choices.push(chosen);
            options.push(card.number().clone());
            values.push(value);
            zones.push(zone);
            owners.push(owner);
            locations.push(if let BudgetLocation::Under(host) = location {
                Some(PickLocation {
                    iid: host,
                    position: Some(position),
                })
            } else {
                None
            });
        }
    }
    let homogeneous_pile = !locations.is_empty() && locations.iter().all(Option::is_some);
    let piles = if homogeneous_pile {
        locations
            .iter()
            .filter_map(|l| l.as_ref().map(|l| l.iid))
            .collect()
    } else {
        Vec::new()
    };
    let positions = if homogeneous_pile {
        locations
            .iter()
            .filter_map(|l| l.as_ref().and_then(|l| l.position))
            .collect()
    } else {
        Vec::new()
    };
    let picks = ctx.pick_card_sum(
        DecisionKind::ChooseCardsSumCapped {
            options,
            values,
            zones,
            owners,
            cap: budget.cap,
            min_total: budget.min_total,
            min_count: budget.min_count,
            max_count: budget.max_count,
            axis: SumAxis::PrintedPlayCost,
            piles,
            positions,
            locations,
        },
        prompt,
    )?;
    Ok(picks
        .into_iter()
        .filter_map(|i| choices.get(i).copied())
        .collect())
}

impl<I: crate::IdentityFamily + Copy> Copy for BudgetSourceData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> BudgetSourceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<BudgetSourceData<J>, M::Error> {
        Ok(match self {
            Self::Hand => BudgetSourceData::Hand,
            Self::Trash(field0) => BudgetSourceData::Trash(field0),
            Self::Under(field0) => BudgetSourceData::Under(mapper.instance(field0)?),
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for SelectedBudgetCardData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> SelectedBudgetCardData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<SelectedBudgetCardData<J>, M::Error> {
        let Self {
            location,
            reference,
            position,
        } = self;
        Ok(SelectedBudgetCardData::<J> {
            location: (location).map_references(mapper)?,
            reference: mapper.card(reference)?,
            position: mapper.position_hint(position)?,
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for BudgetLocationData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> BudgetLocationData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<BudgetLocationData<J>, M::Error> {
        Ok(match self {
            Self::Hand(field0) => BudgetLocationData::Hand(field0),
            Self::Trash(field0) => BudgetLocationData::Trash(field0),
            Self::Under(field0) => BudgetLocationData::Under(mapper.instance(field0)?),
        })
    }
}
