//! Prepared plays share one landing and one immutable receipt per successful member.

use super::*;

/// A read-only receipt of a completed entry. Serialized only as part of saved game state.
#[derive(Clone, Debug, serde::Serialize, PartialEq)]
#[serde(transparent)]
#[serde(bound(serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize"))]
pub struct CardPlayData<I: crate::IdentityFamily>(CardPlayFactsData<I>);

pub type CardPlay = CardPlayData<crate::RuntimeIdentities>;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub struct CardPlayFactsData<I: crate::IdentityFamily> {
    pub iid: I::Instance,
    pub player: Pid,
    pub card: CardId,
    pub facts: Option<CardAtEventData<I>>,
    pub is_digimon: bool,
    pub is_tamer: bool,
    pub from_zone: Option<PlayedFrom>,
    pub by_effect: bool,
    pub by_decode: bool,
    pub material_count: Option<usize>,
}

pub type CardPlayFacts = CardPlayFactsData<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> std::ops::Deref for CardPlayData<I> {
    type Target = CardPlayFactsData<I>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<I: crate::IdentityFamily> CardPlayData<I> {
    pub fn receipt(&self) -> &CardPlayFactsData<I> {
        &self.0
    }

    pub fn from_digivolution(&self) -> bool {
        self.from_zone == Some(PlayedFrom::DigivolutionCards)
    }
}

impl CardPlay {
    pub(in crate::internals) fn restore(
        facts: CardPlayFacts,
        _: &crate::state::GameRestore,
    ) -> Self {
        Self(facts)
    }

    #[cfg(test)]
    pub fn test_receipt(facts: CardPlayFacts) -> Self {
        Self(facts)
    }
}

/// Captured before preparation; landing cannot override the source or cause.
pub(in crate::internals::sim) struct PlayOrigin {
    from: Option<PlayedFrom>,
    cause: PlayCause,
}

enum PlayCause {
    Normal,
    Effect,
    Decode,
}

impl PlayOrigin {
    pub(in crate::internals::sim) fn normal(from: PlayedFrom) -> Self {
        Self {
            from: Some(from),
            cause: PlayCause::Normal,
        }
    }

    pub(in crate::internals::sim) fn effect(from: Option<PlayedFrom>) -> Self {
        Self {
            from,
            cause: PlayCause::Effect,
        }
    }

    pub(in crate::internals::sim) fn decode(from: Option<PlayedFrom>) -> Self {
        Self {
            from,
            cause: PlayCause::Decode,
        }
    }

    pub(in crate::internals::sim) fn from(&self) -> Option<PlayedFrom> {
        self.from
    }

    pub(in crate::internals::sim) fn by_effect(&self) -> bool {
        !matches!(self.cause, PlayCause::Normal)
    }

    pub(in crate::internals::sim) fn declare(
        self,
        player: Pid,
        card: CardInstance,
    ) -> DeclaredEntry {
        DeclaredEntry {
            origin: self,
            player,
            card,
        }
    }
}

pub(in crate::internals::sim) struct DeclaredEntry {
    player: Pid,
    card: CardInstance,
    origin: PlayOrigin,
}

impl DeclaredEntry {
    pub(in crate::internals::sim) fn player(&self) -> Pid {
        self.player
    }
    pub(in crate::internals::sim) fn card(&self) -> &CardInstance {
        &self.card
    }
    pub(in crate::internals::sim) fn from(&self) -> Option<PlayedFrom> {
        self.origin.from()
    }

    pub(in crate::internals::sim::play) fn ready(
        self,
        preparation: PlayPreparation,
        trigger_on_play: bool,
        suspended: bool,
    ) -> PreparedEntry {
        PreparedEntry {
            destination: EntryDestination::Battle,
            player: self.player,
            card: self.card,
            origin: self.origin,
            under: preparation.under_cards,
            material_count: preparation.xros_material_count,
            trigger_on_play,
            suspended,
        }
    }

    pub(in crate::internals::sim::play) fn ready_in_breeding(
        self,
        preparation: PlayPreparation,
    ) -> Option<PreparedEntry> {
        let from = match self.origin.from {
            Some(PlayedFrom::Hand) => Zone::Hand,
            Some(PlayedFrom::Trash) => Zone::Trash,
            _ => return None,
        };
        Some(PreparedEntry {
            destination: EntryDestination::Breeding(from),
            player: self.player,
            card: self.card,
            origin: self.origin,
            under: preparation.under_cards,
            material_count: preparation.xros_material_count,
            trigger_on_play: false,
            suspended: false,
        })
    }
}

#[derive(Clone, Copy)]
enum EntryDestination {
    Battle,
    Breeding(Zone),
}

/// Only preparation can produce this value; entry consumes it without replacement flags.
pub(in crate::internals::sim) struct PreparedEntry {
    destination: EntryDestination,
    player: Pid,
    card: CardInstance,
    origin: PlayOrigin,
    under: Vec<CardInstance>,
    material_count: Option<usize>,
    trigger_on_play: bool,
    suspended: bool,
}

impl Sim<'_> {
    fn capture_entered_card(
        &mut self,
        iid: Iid,
        player: Pid,
        origin: &PlayOrigin,
        material_count: Option<usize>,
    ) -> Result<CardPlay, NeedDecision> {
        let facts = self.capture_card_at_event(iid)?;
        Ok(CardPlayData::<crate::RuntimeIdentities>(CardPlayFacts {
            iid,
            player,
            card: self.top_face(iid).unwrap_or_default(),
            is_digimon: facts.as_ref().is_some_and(|facts| facts.is_digimon),
            is_tamer: facts.as_ref().is_some_and(|facts| facts.is_tamer),
            facts,
            from_zone: origin.from,
            by_effect: origin.by_effect(),
            by_decode: matches!(origin.cause, PlayCause::Decode),
            material_count,
        }))
    }

    pub(in crate::internals::sim::play) fn enter_play_batch(
        &mut self,
        entries: Vec<PreparedEntry>,
        generation: u32,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let mut landed = Vec::new();
        let mut iids = Vec::new();
        for entry in entries {
            let Some(iid) = self.allocate_instance_id(&entry.card) else {
                return Ok(Vec::new());
            };
            let zone = match entry.destination {
                EntryDestination::Battle => {
                    self.events.push(ClientEvent::Played {
                        player: entry.player,
                        card: CardRef {
                            iid: Some(iid),
                            card: Some(entry.card.number().clone()),
                        },
                    });
                    FieldZone::Battle
                }
                EntryDestination::Breeding(from) => {
                    self.events.push(ClientEvent::Moved {
                        player: entry.player,
                        from,
                        to: Zone::Breeding,
                        cards: vec![Some(entry.card.number().clone())],
                        from_iid: None,
                    });
                    FieldZone::Breeding
                }
            };
            let stack = self.prepared_play_stack(iid, entry.card, entry.under);
            self.game
                .land_field(crate::state::FieldArrival::Play(PlayArrival(
                    entry.player,
                    zone,
                    Instance {
                        iid,
                        stack: stack.into_iter().map(StackCard::up).collect(),
                        links: Vec::new(),
                        suspended: entry.suspended,
                        installed: Vec::new(),
                        buffs: Vec::new(),
                        played_this_turn: true,
                        entered_turn: self.game.turn_count,
                        entered_by_effect: entry.origin.by_effect(),
                        digivolved_by_effect: false,
                    },
                )));
            if entry.suspended {
                let card = self.card_ref(iid);
                self.events.push(ClientEvent::SuspendChanged {
                    card,
                    suspended: true,
                });
            }
            iids.push(iid);
            // Q2530–Q2531: breeding plays do not trigger On Play or played observers.
            if matches!(entry.destination, EntryDestination::Breeding(_)) {
                continue;
            }
            landed.push((
                iid,
                entry.player,
                entry.origin,
                entry.material_count,
                entry.trigger_on_play,
            ));
        }
        // All members must exist before effective facts or responders are read.
        let mut members = Vec::new();
        for (iid, player, origin, material_count, _) in &landed {
            members.push(self.capture_entered_card(*iid, *player, origin, *material_count)?);
        }
        for (play, (_, _, _, _, trigger_on_play)) in members.iter().zip(&landed) {
            let blocked = play.is_tamer
                && self.read_query(|r| r.opponent_tamer_on_play_suppressed(play.player))?;
            if *trigger_on_play && !blocked {
                self.emit_trigger(
                    Event::Played {
                        play: Box::new(play.clone()),
                    },
                    generation,
                )?;
            } else if *trigger_on_play && blocked {
                #[cfg(test)]
                crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                    holder != play.player && matches!(lock, RuleLock::OpponentTamerOnPlay)
                });
            }
        }
        if !members.is_empty() {
            self.emit_trigger(Event::CardsPlayed { members }, generation)?;
        }
        Ok(iids)
    }
}

pub(in crate::internals) struct PlayArrival(Pid, FieldZone, Instance);
impl PlayArrival {
    pub(in crate::internals) fn into_parts(self) -> (Pid, FieldZone, Instance) {
        (self.0, self.1, self.2)
    }
}

impl<I: crate::IdentityFamily> CardPlayFactsData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<CardPlayFactsData<J>, M::Error> {
        let Self {
            iid,
            player,
            card,
            facts,
            is_digimon,
            is_tamer,
            from_zone,
            by_effect,
            by_decode,
            material_count,
        } = self;
        Ok(CardPlayFactsData::<J> {
            iid: mapper.instance(iid)?,
            player,
            card,
            facts: (facts)
                .map(|value| value.map_references(mapper))
                .transpose()?,
            is_digimon,
            is_tamer,
            from_zone,
            by_effect,
            by_decode,
            material_count,
        })
    }
}

impl<I: crate::IdentityFamily> CardPlayData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<CardPlayData<J>, M::Error> {
        let Self(field0) = self;
        Ok(CardPlayData::<J>((field0).map_references(mapper)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const fn observer(active_at: ActiveAt, when: When) -> Effect {
        Effect::new(
            when,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::test_from_active_at(active_at),
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )
    }

    #[test]
    fn exhausted_entry_identity_fails_without_a_success_fact() {
        static CARD: CardDef = CardDef {
            number: "ENTRY-LIMIT",
            card_type: CardType::Digimon,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        let mut game = Game::new();
        game.next_iid = Iid::MAX;
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let declared = PlayOrigin::effect(Some(PlayedFrom::Hand)).declare(0, CARD.number.into());
        let prepared = declared.ready(
            PlayPreparation {
                reduction: 0,
                under_tamer: 0,
                trash: 0,
                under_cards: Vec::new(),
                xros_material_count: None,
            },
            true,
            false,
        );
        assert!(sim.enter_play_batch(vec![prepared], 0).unwrap().is_empty());
        assert_eq!(sim.take_fault(), Some(EngineFault::InvalidCardIdentity));
        assert!(sim.events.is_empty());
        assert!(sim.game.players[0].battle.is_empty());
    }

    #[test]
    fn play_broadcasts_share_the_actual_entry_identity() {
        static WATCHER: CardDef = CardDef {
            number: "FIELD-PLAY-WATCHER",
            card_type: CardType::Tamer,
            effects: &[
                observer(ActiveAt::Top, When::WhenPlayed),
                observer(ActiveAt::Top, When::WhenPlayedByEffect),
                observer(ActiveAt::Top, When::WhenTamerPlayed),
            ],
            ..CardDef::EMPTY
        };
        static EGG: CardDef = CardDef {
            number: "T-EGG",
            card_type: CardType::DigiEgg,
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        static DIGIMON: CardDef = CardDef {
            number: "T-DIGIMON",
            card_type: CardType::Digimon,
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&EGG, &DIGIMON, &WATCHER]);
        for (target, treated, digimon, tamer) in [
            (&EGG, false, true, false),
            (&DIGIMON, false, true, false),
            (&WATCHER, false, false, true),
            (&WATCHER, true, true, true),
        ] {
            for by_effect in [false, true] {
                let mut game = Game::new();
                game.players[0]
                    .battle
                    .push(Instance::new(1, vec![target.number.into()]));
                game.players[0]
                    .battle
                    .push(Instance::new(2, vec![WATCHER.number.into()]));
                if treated {
                    game.players[0].battle[0].buffs.push(Buff::rule(
                        BuffKind::TreatTamerAsDigimon { dp: 3000 },
                        crate::DurationData::ThisTurn,
                    ));
                }
                let mut sim = super::Sim::new(&mut game, &registry, &[]);
                let origin = if by_effect {
                    PlayOrigin::effect(Some(PlayedFrom::DigivolutionCards))
                } else {
                    PlayOrigin::normal(PlayedFrom::Hand)
                };
                let play = sim.capture_entered_card(1, 0, &origin, None).unwrap();
                sim.emit_trigger(
                    crate::LiveEvent::CardsPlayed {
                        members: vec![play],
                    },
                    0,
                )
                .unwrap();
                let pending: Vec<_> = sim
                    .game
                    .pending
                    .iter()
                    .filter(|effect| effect.iid == Some(2))
                    .collect();
                for (when, expected) in [
                    (When::WhenPlayed, digimon),
                    (When::WhenPlayedByEffect, digimon && by_effect),
                    (When::WhenTamerPlayed, tamer),
                ] {
                    assert_eq!(
                        pending
                            .iter()
                            .filter(|effect| WATCHER.effects[effect.effect_idx].when == when)
                            .count(),
                        usize::from(expected)
                    );
                }
                for effect in pending {
                    let [play] = effect.event.plays() else {
                        panic!("expected one actual entry");
                    };
                    let facts = play.facts.as_ref().unwrap();
                    assert_eq!((facts.is_digimon, facts.is_tamer), (digimon, tamer));
                }
            }
        }
    }
}
