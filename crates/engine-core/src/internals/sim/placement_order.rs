//! Placement order is independent of source-slot removal order.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum PlacementDestination {
    DeckTop(Pid),
    DeckBottom(Pid),
    EggDeckTop(Pid),
    EggDeckBottom(Pid),
    Under,
    Security(Pid),
}

impl<'a> Sim<'a> {
    pub(super) fn order_placement_cards(
        &mut self,
        cards: Vec<(usize, CardId)>,
        chooser: Pid,
        source: Option<EffectSource<'_>>,
        destination: PlacementDestination,
        from: CardZone,
    ) -> Result<Vec<usize>, NeedDecision> {
        if cards.len() <= 1 {
            return Ok(cards.into_iter().map(|(i, _)| i).collect());
        }
        let n = cards.len();
        let constraints = MaterialConstraints {
            eligible: vec![vec![0]; n],
            capacities: vec![n],
            wildcards: vec![],
            conflicts: vec![],
            limits: vec![],
        };
        let selected: Vec<_> = (0..n).collect();
        if let Some(order) = self.read_answer(
            DecisionScope::default(),
            chooser,
            None,
            None,
            |answer| match answer {
                Answer::Indices(indices)
                    if indices.len() == n
                        && constraints.complete_order(&selected, indices).as_ref()
                            == Some(indices) =>
                {
                    Some(indices.clone())
                }
                _ => None,
            },
        ) {
            return Ok(order
                .into_iter()
                .filter_map(|i| cards.get(i).map(|(offset, _)| *offset))
                .collect());
        }
        let label = if let PlacementDestination::Under = destination {
            crate::decision::prompt::catalog::engine_sim_placement_order::ORDER_UNDERNEATH
                .text()
                .clone()
        } else {
            let (owner, en, ja, hant, hans) = match destination {
                PlacementDestination::DeckTop(p) => {
                    (p, "deck top", "デッキの上", "卡組上面", "卡组最上方")
                }
                PlacementDestination::DeckBottom(p) => {
                    (p, "deck bottom", "デッキの下", "卡組下面", "卡组最下方")
                }
                PlacementDestination::EggDeckTop(p) => (
                    p,
                    "Digi-Egg deck top",
                    "デジタマデッキの上",
                    "數碼蛋卡組上面",
                    "数码蛋卡组最上方",
                ),
                PlacementDestination::EggDeckBottom(p) => (
                    p,
                    "Digi-Egg deck bottom",
                    "デジタマデッキの下",
                    "數碼蛋卡組下面",
                    "数码蛋卡组最下方",
                ),
                PlacementDestination::Security(p) => {
                    (p, "security", "セキュリティ", "安全區", "安防区")
                }
                PlacementDestination::Under => unreachable!(),
            };
            let own = owner == chooser;
            PromptText::owned(
                format!(
                    "{} {en}: order top to bottom",
                    if own { "Your" } else { "Opponent's" }
                ),
                format!(
                    "{}{ja}：上から順に並べる",
                    if own { "自分の" } else { "相手の" }
                ),
                format!("{}{hant}：由上到下排列", if own { "我方" } else { "對方" }),
                format!("{}{hans}：从上到下排列", if own { "我方" } else { "对方" }),
            )
        };
        let mut prompt = self.effect_prompt(source, PickIntent::Choose, &label);
        prompt.reveal_rest = match destination {
            PlacementDestination::DeckTop(_) => Some(RevealRemainder::DeckTop),
            PlacementDestination::DeckBottom(_) => Some(RevealRemainder::DeckBottom),
            _ => None,
        };
        prompt.revealed = crate::decision::reveal_order_views(&cards);
        prompt.revealed.retain(|card| !card.card.is_empty());
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::OrderCards {
                options: cards.into_iter().map(|(_, card)| card).collect(),
                zones: vec![from; n],
                locations: vec![None; n],
                constraints,
                selected,
            },
            prompt,
        }))
    }

    /// Preserve physical slots while asking only about information the chooser already knows.
    pub(super) fn order_placement_slots(
        &mut self,
        slots: Vec<(ZoneId, usize)>,
        chooser: Pid,
        source: Option<EffectSource<'_>>,
        destination: PlacementDestination,
    ) -> Result<Vec<(ZoneId, usize)>, NeedDecision> {
        self.resolve_placement_slots(slots, chooser, source, destination, PlacementOrder::Choose)
    }

    pub(super) fn resolve_placement_slots(
        &mut self,
        slots: Vec<(ZoneId, usize)>,
        chooser: Pid,
        source: Option<EffectSource<'_>>,
        destination: PlacementDestination,
        order: PlacementOrder,
    ) -> Result<Vec<(ZoneId, usize)>, NeedDecision> {
        let mut valid = Vec::new();
        let mut cards = Vec::new();
        let mut zones = Vec::new();
        let mut locations = Vec::new();
        for (zone, index) in slots {
            if valid.contains(&(zone, index)) {
                continue;
            }
            let Some(known) = self.decisions.information.capture(self.game, zone, index) else {
                continue;
            };
            let number = if known.visible_to(chooser) {
                self.probe_read_card(zone, index)?;
                super::zone_exit::card_at(self.game, zone, index)
                    .map(|c| c.number().clone())
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let top = matches!(zone, ZoneId::Under(_, UnderPile::Stack))
                && super::zone_exit::zone_len(self.game, zone) == Some(index + 1);
            cards.push((valid.len(), number));
            zones.push(match zone {
                ZoneId::Hand(_) => CardZone::Hand,
                ZoneId::Trash(_) => CardZone::Trash,
                ZoneId::Deck(_) => CardZone::Deck,
                ZoneId::EggDeck(_) => CardZone::EggDeck,
                ZoneId::Security(_) => CardZone::Security,
                ZoneId::Under(_, _) if top => CardZone::Battle,
                ZoneId::Under(_, _) => CardZone::Under,
            });
            locations.push(match zone {
                ZoneId::Under(iid, _) => Some(crate::decision::PickLocation {
                    iid,
                    position: (!top).then_some(index),
                }),
                _ => None,
            });
            valid.push((zone, index));
        }
        let order = match order {
            PlacementOrder::Selected => (0..valid.len()).collect(),
            PlacementOrder::Choose => self
                .order_placement_cards(cards, chooser, source, destination, CardZone::Resolving)
                .map_err(|mut pending| {
                    if let DecisionKind::OrderCards {
                        zones: z,
                        locations: l,
                        ..
                    } = &mut pending.0.kind
                    {
                        *z = zones;
                        *l = locations;
                    }
                    pending
                })?,
        };
        let ordered: Vec<_> = order
            .into_iter()
            .filter_map(|i| valid.get(i).copied())
            .collect();
        // §3-1-3-6: public identities are disclosed in the chosen destination order.
        let public: Vec<_> = ordered
            .iter()
            .filter_map(|&(zone, index)| {
                self.decisions
                    .information
                    .capture(self.game, zone, index)
                    .filter(|known| known.is_public())
                    .and_then(|_| super::zone_exit::card_at(self.game, zone, index))
                    .map(|card| card.number().clone())
            })
            .collect();
        if public.len() > 1 {
            self.events.push(ClientEvent::Revealed {
                player: chooser,
                cards: public,
            });
        }
        Ok(ordered)
    }

    /// Remove arbitrary source slots without letting index maintenance choose their order.
    pub(super) fn take_placement_slots(
        &mut self,
        slots: &[(ZoneId, usize)],
    ) -> Vec<(ZoneId, CardInstance, KnownIdentity)> {
        let mut removed = Vec::new();
        let mut cards = Vec::new();
        for &(zone, index) in slots {
            if removed.contains(&(zone, index)) {
                continue;
            }
            let shifted = index.saturating_sub(
                removed
                    .iter()
                    .filter(|&&(z, i)| z == zone && i < index)
                    .count(),
            );
            if let Some((card, known)) = self.take_known_card(zone, shifted) {
                removed.push((zone, index));
                cards.push((zone, card, known));
            }
        }
        cards
    }
    /// Apply an already chosen order without changing copy identity or firing zone exits.
    pub(super) fn arrange_placed_cards(&mut self, zone: ZoneId, copies: &[CardRefId]) {
        let slots: Vec<_> = copies
            .iter()
            .filter_map(|id| {
                (0..super::zone_exit::zone_len(self.game, zone).unwrap_or(0)).find(|&i| {
                    super::zone_exit::card_ref_at(self.game, zone, i)
                        .is_some_and(|r| r.cid == id.cid)
                })
            })
            .collect();
        self.reorder_zone_slots(zone, &slots);
    }

    pub(super) fn resolve_placement_copies(
        &mut self,
        slots: Vec<(ZoneId, usize)>,
        chooser: Pid,
        source: Option<EffectSource<'_>>,
        destination: PlacementDestination,
        order: PlacementOrder,
    ) -> Result<Vec<CardRefId>, NeedDecision> {
        let slots = self.resolve_placement_slots(slots, chooser, source, destination, order)?;
        Ok(slots
            .into_iter()
            .filter_map(|(zone, i)| super::zone_exit::card_ref_at(self.game, zone, i))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_order_validates_slots_and_reveals_only_public_identities() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.players[0].trash = vec!["ST1-02".into(), "ST1-03".into(), "ST1-04".into()];
        game.players[1].deck = vec!["ST2-03".into()];
        game.ensure_card_ids();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let hidden = sim
            .decisions
            .information
            .capture(sim.game, ZoneId::Deck(1), 0)
            .unwrap();
        let slots = sim
            .resolve_placement_slots(
                vec![
                    (ZoneId::Trash(0), 2),
                    (ZoneId::Trash(0), 0),
                    (ZoneId::Trash(0), 2),
                    (ZoneId::Trash(0), 99),
                    (ZoneId::Deck(1), 0),
                ],
                0,
                None,
                PlacementDestination::DeckBottom(0),
                PlacementOrder::Selected,
            )
            .unwrap();
        assert_eq!(
            slots,
            vec![
                (ZoneId::Trash(0), 2),
                (ZoneId::Trash(0), 0),
                (ZoneId::Deck(1), 0)
            ]
        );
        assert!(
            matches!(sim.events.as_slice(), [ClientEvent::Revealed { player: 0, cards }]
            if cards == &["ST1-04", "ST1-02"])
        );
        assert_eq!(
            sim.decisions
                .information
                .capture(sim.game, ZoneId::Deck(1), 0)
                .unwrap(),
            hidden
        );
        assert!(
            sim.order_placement_slots(slots, 0, None, PlacementDestination::DeckBottom(0))
                .is_err()
        );
    }
}
