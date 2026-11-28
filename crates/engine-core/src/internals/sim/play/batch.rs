use super::*;

struct DeclaredPlay {
    position: usize,
    player: Pid,
    card: CardInstance,
    zone: Zone,
    entry: DeclaredEntry,
    source: DeclaredSource,
}

enum DeclaredSource {
    Zone {
        zone: ZoneId,
        index: usize,
    },
    Reserved(zone_exit::ReservedPlayCard),
    Revealed {
        batch: RevealBatch,
        offset: DeckOffset,
    },
}

impl Sim<'_> {
    fn declare_batch_play(
        &mut self,
        source: &PlaySource,
        position: usize,
        effect: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<Option<DeclaredPlay>, NeedDecision> {
        let (player, card, zone, from, source) = match *source {
            PlaySource::Selected { card } => {
                let Some(source) = card.resolve(self.game) else {
                    return Ok(None);
                };
                return self.declare_batch_play(&source, position, effect, controller);
            }
            PlaySource::Zone {
                player,
                zone,
                index,
            } => {
                let Some(owner) = self.game.players.get(player) else {
                    return Ok(None);
                };
                let (source, from, card) = match zone {
                    Zone::Hand => (
                        ZoneId::Hand(player),
                        Some(PlayedFrom::Hand),
                        owner.hand.get(index),
                    ),
                    Zone::Trash => (
                        ZoneId::Trash(player),
                        Some(PlayedFrom::Trash),
                        owner.trash.get(index),
                    ),
                    Zone::DeckTop | Zone::DeckBottom => (
                        ZoneId::Deck(player),
                        Some(PlayedFrom::Deck),
                        owner.deck.get(index),
                    ),
                    Zone::Security => (
                        ZoneId::Security(player),
                        Some(PlayedFrom::Security),
                        owner.security.get(index).map(|s| &s.card),
                    ),
                    _ => return Ok(None),
                };
                let card = card.cloned();
                self.probe_read_card(source, index)?;
                let Some(card) = card else {
                    return Ok(None);
                };
                (
                    player,
                    card,
                    zone,
                    from,
                    DeclaredSource::Zone {
                        zone: source,
                        index,
                    },
                )
            }
            PlaySource::Under { card } => {
                let host = card.host;
                if self.read_query(|r| r.immune_to_current_effect(host, effect, controller))? {
                    self.refuse_immune(host, effect);
                    return Ok(None);
                }
                let Some(stack_index) = card.resolve(self.game) else {
                    return Ok(None);
                };
                let Some((player, field, ix)) = self.find_field_instance(host) else {
                    return Ok(None);
                };
                let from = self
                    .read_query(|r| r.is_field_digimon(host))?
                    .then_some(PlayedFrom::DigivolutionCards);
                let stack = self.field_stack(player, field, ix);
                if stack_index >= stack.len().saturating_sub(1) {
                    return Ok(None);
                }
                let Some(card) = stack
                    .get(stack_index)
                    .and_then(StackCard::face_up_copy)
                    .cloned()
                else {
                    return Ok(None);
                };
                (
                    player,
                    card,
                    Zone::BattleArea,
                    from,
                    DeclaredSource::Zone {
                        zone: ZoneId::Under(host, UnderPile::Stack),
                        index: stack_index,
                    },
                )
            }
            PlaySource::Revealed { batch, offset } => {
                let Some(held) = self.game.owned_deck_reveal(batch.0) else {
                    return Ok(None);
                };
                let Some(card) = held.slots.get(offset.0).and_then(Option::as_ref).cloned() else {
                    return Ok(None);
                };
                (
                    held.player,
                    card,
                    Zone::DeckTop,
                    Some(PlayedFrom::Deck),
                    DeclaredSource::Revealed { batch, offset },
                )
            }
        };
        if !self.registry.get(&card).is_some_and(|d| {
            matches!(
                d.card_type,
                CardType::Digimon | CardType::DigiEgg | CardType::Tamer
            ) && !d.cant_be_played_to_the_field()
        }) {
            return Ok(None);
        }
        if self.effect_play_is_blocked(player, &card, zone)? {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(None);
        }
        if let DeclaredSource::Zone { zone, index } = source {
            self.disclose_cards(zone, &[index], Recipients::Public)?;
        }
        Ok(Some(DeclaredPlay {
            position,
            player,
            entry: PlayOrigin::effect(from).declare(player, card.clone()),
            card,
            zone,
            source,
        }))
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::internals::sim) fn play_without_paying_together(
        &mut self,
        sources: Vec<PlaySource>,
        trigger_on_play: bool,
        enters_suspended: bool,
        then_grant: Option<KeywordGrant>,
        effect: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut reports = vec![OpReport::Failed; sources.len()];
        let mut declared = Vec::new();
        let mut slots = Vec::new();
        for (position, source) in sources.iter().enumerate() {
            if sources[..position].contains(source) {
                continue;
            }
            if let Some(play) = self.declare_batch_play(source, position, effect, controller)? {
                if let DeclaredSource::Zone { zone, index } = play.source {
                    if slots.contains(&(zone, index)) {
                        continue;
                    }
                    slots.push((zone, index));
                }
                declared.push(play);
            }
        }
        // Remove high slots first, while preserving the effect's member/report order.
        declared.sort_by_key(|play| {
            std::cmp::Reverse(match play.source {
                DeclaredSource::Zone { index, .. } => index,
                _ => 0,
            })
        });
        let mut reserved = Vec::new();
        for mut play in declared {
            if let DeclaredSource::Zone { zone, index } = play.source {
                let Some(source) = self.reserve_effect_play_card(play.player, zone, index) else {
                    continue;
                };
                play.card = source.card.clone();
                play.source = DeclaredSource::Reserved(source);
            }
            reserved.push(play);
        }
        reserved.sort_by_key(|play| play.position);
        if reserved.is_empty() {
            return Ok(reports);
        }
        let event = Event::WouldBePlayed {
            members: reserved
                .iter()
                .map(|play| PlayDeclaration {
                    from_zone: play.entry.from(),
                    player: play.player,
                    card: play.card.number().clone(),
                })
                .collect(),
        };
        let board = match self.read_query(|r| r.collect_responders(&event, Category::Immediate)) {
            Ok(board) => board,
            Err(question) => {
                self.return_interrupted_effect_plays(
                    reserved
                        .into_iter()
                        .filter_map(|play| {
                            if let DeclaredSource::Reserved(source) = play.source {
                                Some(source)
                            } else {
                                None
                            }
                        })
                        .collect(),
                );
                return Err(question);
            }
        };
        let mut programs: Vec<_> = board
            .into_iter()
            .map(|r| self.play_responder(r, event.clone(), (reserved.len() == 1).then_some(0)))
            .collect();
        for (index, play) in reserved.iter().enumerate() {
            let own = Event::WouldBePlayed {
                members: vec![PlayDeclaration {
                    from_zone: play.entry.from(),
                    player: play.player,
                    card: play.card.number().clone(),
                }],
            };
            programs.extend(
                self.would_be_played_on_card_responders(&play.card, play.player)
                    .into_iter()
                    .map(|r| self.play_responder(r, own.clone(), Some(index))),
            );
        }
        let parent = std::mem::take(&mut self.game.pending_play_under_cards);
        let prepared = self.poll_play_programs(
            programs,
            vec![PlayWindow::default(); reserved.len()],
            None,
            [false; 2],
            generation,
        );
        let orphaned = std::mem::replace(&mut self.game.pending_play_under_cards, parent);
        let (windows, mut materials) = match prepared {
            Ok(prepared) => prepared,
            Err(question) => {
                self.game.pending_play_under_cards.extend(orphaned);
                self.return_interrupted_effect_plays(
                    reserved
                        .into_iter()
                        .filter_map(|play| {
                            if let DeclaredSource::Reserved(source) = play.source {
                                Some(source)
                            } else {
                                None
                            }
                        })
                        .collect(),
                );
                return Err(question);
            }
        };
        if self.game.result.is_some() {
            self.game.pending_play_under_cards.extend(orphaned);
            self.game
                .pending_play_under_cards
                .extend(materials.into_iter().flatten());
            self.return_interrupted_effect_plays(
                reserved
                    .into_iter()
                    .filter_map(|play| {
                        if let DeclaredSource::Reserved(source) = play.source {
                            Some(source)
                        } else {
                            None
                        }
                    })
                    .collect(),
            );
            return Ok(reports);
        }
        let plays: Vec<_> = reserved
            .iter()
            .zip(&windows)
            .map(
                |(play, window)| super::super::xros_link::SpecialPlayRequest {
                    player: play.player,
                    card: play.card.number().clone(),
                    allowances: (window.under_tamer, window.trash),
                    payment: Payment::WithoutPaying,
                    reduction: window.reduction,
                    destination: Zone::BattleArea,
                },
            )
            .collect();
        let xros = match self.effect_play_materials(&plays, generation) {
            Ok(groups) => groups,
            Err(question) => {
                self.game
                    .pending_play_under_cards
                    .extend(materials.into_iter().flatten());
                self.return_interrupted_effect_plays(
                    reserved
                        .into_iter()
                        .filter_map(|play| match play.source {
                            DeclaredSource::Reserved(source) => Some(source),
                            _ => None,
                        })
                        .collect(),
                );
                return Err(question);
            }
        };
        let counts: Vec<_> = xros.iter().map(|materials| materials.xros_count).collect();
        for (under_cards, special) in materials.iter_mut().zip(xros) {
            under_cards.extend(special.cards);
        }
        // Returning a failed source can change a host's effects, just like landing a new card.
        let eligibility = reserved
            .iter()
            .map(|play| {
                let blocked = self.effect_play_is_blocked(play.player, &play.card, play.zone)?;
                let present = match play.source {
                    DeclaredSource::Revealed { batch, offset } => {
                        self.game
                            .owned_deck_reveal(batch.0)
                            .and_then(|held| held.slots.get(offset.0))
                            .and_then(Option::as_ref)
                            == Some(&play.card)
                    }
                    _ => true,
                };
                Ok(!blocked && present)
            })
            .collect::<Result<Vec<_>, NeedDecision>>();
        let eligibility = match eligibility {
            Ok(eligibility) => eligibility,
            Err(question) => {
                self.game
                    .pending_play_under_cards
                    .extend(materials.into_iter().flatten());
                self.return_interrupted_effect_plays(
                    reserved
                        .into_iter()
                        .filter_map(|play| {
                            if let DeclaredSource::Reserved(source) = play.source {
                                Some(source)
                            } else {
                                None
                            }
                        })
                        .collect(),
                );
                return Err(question);
            }
        };
        let mut ready = Vec::new();
        for (((play, under_cards), count), eligible) in reserved
            .into_iter()
            .zip(materials)
            .zip(counts)
            .zip(eligibility)
        {
            if eligible {
                ready.push((play, under_cards, count));
            } else {
                self.trash_or_remove_stack(play.player, under_cards);
                if let DeclaredSource::Reserved(source) = play.source {
                    self.return_failed_effect_play(source);
                }
            }
        }
        let mut sources_to_restore = Vec::new();
        let mut under_to_restore = Vec::new();
        let mut positions = Vec::new();
        let landed = self.atomic_step(|sim| {
            let mut entries = Vec::new();
            for (play, under_cards, count) in ready {
                under_to_restore.extend(under_cards.iter().cloned());
                match play.source {
                    DeclaredSource::Reserved(source) => {
                        sources_to_restore.push(source);
                    }
                    DeclaredSource::Revealed { batch, offset } => {
                        let Some(_card) = sim
                            .game
                            .owned_reveal_slot_mut(batch.0)
                            .and_then(Option::as_mut)
                            .and_then(|held| held.slots.get_mut(offset.0))
                            .and_then(Option::take)
                        else {
                            continue;
                        };
                    }
                    DeclaredSource::Zone { .. } => continue,
                };
                positions.push(play.position);
                entries.push(play.entry.ready(
                    PlayPreparation {
                        reduction: 0,
                        under_tamer: 0,
                        trash: 0,
                        under_cards,
                        xros_material_count: count,
                    },
                    trigger_on_play,
                    enters_suspended,
                ));
            }
            let entered = sim.enter_play_batch(entries, generation)?;
            for (iid, position) in entered.into_iter().zip(&positions) {
                if let Some(report) = reports.get_mut(*position) {
                    *report = OpReport::Played(iid);
                }
                sim.apply_then_grant(iid, then_grant.clone());
            }
            Ok(())
        });
        if let Err(question) = landed {
            self.game.pending_play_under_cards.extend(under_to_restore);
            self.return_interrupted_effect_plays(sources_to_restore);
            return Err(question);
        }
        Ok(reports)
    }
}
