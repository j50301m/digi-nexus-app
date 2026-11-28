use super::*;

pub(super) struct PlacementCandidate {
    pub(super) card: CardId,
    pub(super) zone: CardZone,
    pub(super) location: Option<PickLocation>,
    source: UnderCardPlacement,
}

impl PlacementCandidate {
    pub(super) fn placement(&self, bottom: bool) -> UnderCardPlacement {
        match &self.source {
            UnderCardPlacement::Hand { index, .. } => UnderCardPlacement::Hand {
                index: *index,
                bottom,
            },
            UnderCardPlacement::Trash { player, index, .. } => UnderCardPlacement::Trash {
                player: *player,
                index: *index,
                bottom,
            },
            UnderCardPlacement::Under { card, .. } => UnderCardPlacement::Under {
                card: card.clone(),
                bottom,
            },
            other => other.clone(),
        }
    }
}

impl CostPlacementSources {
    pub(super) fn cards(
        &self,
        ctx: &Ctx,
        accept: fn(LiveCard<'_>) -> bool,
    ) -> Vec<PlacementCandidate> {
        let zones = match self {
            Self::Zones(zones) => zones,
            Self::TrashOrTamerUnder => &CostCardSources::Trash,
        };
        let mut cards: Vec<_> = zones
            .cards(ctx)
            .filter(|(_, _, card)| ctx.registry.get(card).is_some_and(accept))
            .filter_map(|(zone, index, card)| {
                let source = match zone {
                    CardZone::Hand => UnderCardPlacement::Hand {
                        index,
                        bottom: true,
                    },
                    CardZone::Trash => UnderCardPlacement::Trash {
                        player: ctx.controller,
                        index,
                        bottom: true,
                    },
                    _ => return None,
                };
                Some(PlacementCandidate {
                    card: card.clone(),
                    zone,
                    location: None,
                    source,
                })
            })
            .collect();
        if matches!(self, Self::TrashOrTamerUnder) {
            for inst in ctx.game.battle(ctx.controller) {
                let host = inst.iid();
                if !CostPart::affected(ctx, &host)
                    || !ctx
                        .game
                        .live_field_top(ctx.registry.raw(), &host)
                        .is_some_and(|card| card.is_tamer())
                {
                    continue;
                }
                for (position, card) in inst
                    .under_cards(ctx.registry.raw())
                    .filter(|(_, card)| accept(*card))
                {
                    let Some(selected) = ctx.selected_under(&host, position) else {
                        continue;
                    };
                    if cards.iter().any(|candidate| {
                        matches!(&candidate.source,
                        UnderCardPlacement::Under { card, .. } if *card == selected)
                    }) {
                        continue;
                    }
                    cards.push(PlacementCandidate {
                        card: card.definition().number.to_owned(),
                        zone: CardZone::UnderTamer,
                        location: Some(PickLocation {
                            iid: host.clone(),
                            position: Some(position),
                        }),
                        source: UnderCardPlacement::Under {
                            card: selected,
                            bottom: true,
                        },
                    });
                }
            }
        }
        cards
    }
}

pub(super) fn trash_cards(
    ctx: &Ctx,
    accept: fn(LiveCard<'_>) -> bool,
) -> Vec<(Pid, usize, CardId)> {
    [ctx.controller, 1 - ctx.controller]
        .into_iter()
        .flat_map(|owner| {
            ctx.game
                .trash(owner)
                .iter()
                .enumerate()
                .filter(|(_, card)| ctx.registry.get(card).is_some_and(accept))
                .map(move |(index, card)| (owner, index, card.clone()))
        })
        .collect()
}

pub(super) fn select_trashes(
    ctx: &Ctx,
    accept: fn(LiveCard<'_>) -> bool,
    count: u8,
    prompt: &'static PromptRef,
) -> Result<Vec<Op>, NeedDecision> {
    let cards = trash_cards(ctx, accept);
    if count == 0 || cards.len() < usize::from(count) {
        return Ok(Vec::new());
    }
    let own = PromptRef::engine(PromptText::new(
        "Your trash",
        "自分のトラッシュ",
        "我方廢卡區",
        "我方废弃区",
    ));
    let opponent = PromptRef::engine(PromptText::new(
        "Opponent's trash",
        "相手のトラッシュ",
        "對方廢卡區",
        "对方废弃区",
    ));
    let groups = [(ctx.controller, &own), (1 - ctx.controller, &opponent)]
        .into_iter()
        .map(|(owner, label)| {
            PromptGroup::selection(
                label,
                cards
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (p, _, _))| (*p == owner).then_some(i))
                    .collect(),
                (0, count),
            )
        })
        .collect();
    let selected = ctx.for_ordered_placement(
        ctx.pick_grouped_total_prompt(
            cards.iter().map(|(_, _, card)| card.clone()).collect(),
            groups,
            vec![CardZone::Trash; cards.len()],
            count,
            vec![PickZoneLimit {
                zone: CardZone::Trash,
                max: usize::from(count),
            }],
            prompt,
        ),
        &[],
    )?;
    if selected.len() != usize::from(count) {
        return Ok(Vec::new());
    }
    let selections = [ctx.controller, 1 - ctx.controller]
        .into_iter()
        .map(|owner| {
            (
                owner,
                selected
                    .iter()
                    .filter_map(|&i| cards.get(i))
                    .filter_map(|(p, index, _)| (*p == owner).then_some(*index))
                    .collect(),
            )
        })
        .collect();
    Ok(vec![Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
        order: PlacementOrder::Selected,
        selections,
        bottom: true,
    })])
}

struct UnderPayment {
    cards: Vec<(CardId, CardZone, Option<PickLocation>, UnderCardPlacement)>,
    hosts: Vec<Iid>,
    fixed_host: Option<Iid>,
    constraints: MaterialConstraints,
    count: usize,
}

impl UnderPayment {
    fn new(
        ctx: &Ctx,
        accept: fn(LiveCard<'_>) -> bool,
        count: u8,
        host: &CostPlacementHost,
    ) -> Self {
        let mut cards = Vec::new();
        for iid in ctx.all_digimons(Filter::your_digimon()) {
            let Some(inst) = ctx.game.instance(&iid) else {
                continue;
            };
            if let Some(card) = ctx.iid_top_card(&iid).filter(|_| {
                CostPart::movable(ctx, &iid)
                    && ctx
                        .game
                        .live_top(ctx.registry.raw(), &iid)
                        .is_some_and(|card| accept(card.into_card()))
            }) {
                cards.push((
                    card,
                    CardZone::Battle,
                    Some(PickLocation {
                        iid: iid.clone(),
                        position: None,
                    }),
                    UnderCardPlacement::Field { iid: iid.clone() },
                ));
            }
            for (position, card) in inst
                .link_cards(ctx.registry.raw())
                .filter(|(_, card)| accept(*card))
            {
                cards.push((
                    card.definition().number.to_owned(),
                    CardZone::Link,
                    Some(PickLocation {
                        iid: iid.clone(),
                        position: Some(position),
                    }),
                    UnderCardPlacement::Link {
                        source: iid.clone(),
                        index: position,
                    },
                ));
            }
        }
        for (index, card) in ctx
            .game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, card)| ctx.registry.get(card).is_some_and(accept))
        {
            cards.push((
                card.clone(),
                CardZone::Trash,
                None,
                UnderCardPlacement::Trash {
                    player: ctx.controller,
                    index,
                    bottom: true,
                },
            ));
        }
        let hosts = host.candidates(ctx);
        let fixed_host = matches!(host, CostPlacementHost::This)
            .then(|| hosts.first().cloned())
            .flatten();
        if let Some(host) = fixed_host.as_ref() {
            cards.retain(
                |(_, _, _, card)| !matches!(card, UnderCardPlacement::Field { iid } if iid == host),
            );
        }
        let mut eligible = vec![vec![0]; cards.len()];
        let mut capacities = vec![usize::from(count)];
        let mut conflicts = Vec::new();
        if fixed_host.is_none() {
            capacities.push(1);
            for (j, host) in hosts.iter().enumerate() {
                eligible.push(vec![1]);
                for (i, (_, _, _, card)) in cards.iter().enumerate() {
                    if matches!(card, UnderCardPlacement::Field { iid } if iid == host) {
                        conflicts.push([i, cards.len() + j]);
                    }
                }
            }
        }
        let constraints = MaterialConstraints {
            eligible,
            capacities,
            conflicts,
            wildcards: Vec::new(),
            limits: vec![MaterialLimit {
                indices: (0..cards.len()).collect(),
                min: usize::from(count),
                max: usize::from(count),
            }],
        };
        Self {
            cards,
            hosts,
            fixed_host,
            constraints,
            count: usize::from(count),
        }
    }

    fn available(&self) -> bool {
        self.count > 0
            && !self.hosts.is_empty()
            && self
                .constraints
                .complete_selection(&[], self.count + usize::from(self.fixed_host.is_none()))
                .is_some()
    }

    fn select(
        self,
        ctx: &Ctx,
        host: &CostPlacementHost,
        prompt: &'static PromptRef,
    ) -> Result<Vec<Op>, NeedDecision> {
        if !self.available() {
            return Ok(Vec::new());
        }
        let mut options: Vec<_> = self
            .cards
            .iter()
            .map(|(card, _, _, _)| card.clone())
            .collect();
        let mut zones: Vec<_> = self.cards.iter().map(|(_, zone, _, _)| *zone).collect();
        let mut locations: Vec<_> = self
            .cards
            .iter()
            .map(|(_, _, location, _)| location.clone())
            .collect();
        let mut requirements = vec![GroupLabel::Text(prompt.text().clone())];
        if self.fixed_host.is_none() {
            for iid in &self.hosts {
                let Some(card) = ctx.iid_top_card(iid) else {
                    return Ok(Vec::new());
                };
                options.push(card);
                zones.push(CardZone::Battle);
                locations.push(Some(PickLocation {
                    iid: iid.clone(),
                    position: None,
                }));
            }
            requirements.push(GroupLabel::Text(
                host.prompt().unwrap_or(prompt).text().clone(),
            ));
        }
        let selected = ctx
            .pick_materials_prompt(
                options,
                zones,
                locations,
                requirements,
                self.constraints,
                self.count + usize::from(self.fixed_host.is_none()),
                false,
                prompt,
            )
            .map_err(|mut needed| {
                needed.0.prompt.selection_order = (0..self.cards.len()).collect();
                needed
            })?;
        let chosen_host = self.fixed_host.or_else(|| {
            selected.iter().find_map(|i| {
                i.checked_sub(self.cards.len())
                    .and_then(|i| self.hosts.get(i).cloned())
            })
        });
        let Some(host) = chosen_host else {
            return Ok(Vec::new());
        };
        let cards: Vec<_> = selected
            .into_iter()
            .filter_map(|i| self.cards.get(i).map(|(_, _, _, card)| card.clone()))
            .collect();
        if cards.len() != self.count {
            return Ok(Vec::new());
        }
        Ok(Simultaneous::PlaceCardsUnder {
            order: PlacementOrder::Selected,
            host,
            cards,
        }
        .into_ops())
    }
}

pub(super) fn under_available(
    ctx: &Ctx,
    accept: fn(LiveCard<'_>) -> bool,
    count: u8,
    host: &CostPlacementHost,
) -> bool {
    UnderPayment::new(ctx, accept, count, host).available()
}
pub(super) fn select_under(
    ctx: &Ctx,
    accept: fn(LiveCard<'_>) -> bool,
    count: u8,
    host: &CostPlacementHost,
    prompt: &'static PromptRef,
) -> Result<Vec<Op>, NeedDecision> {
    UnderPayment::new(ctx, accept, count, host).select(ctx, host, prompt)
}
