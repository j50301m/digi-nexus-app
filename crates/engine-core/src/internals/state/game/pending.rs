//! Only a complete saved Game may restore pending play receipts.
use super::*;

pub(in crate::internals) struct GameRestore(());

pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<PendingEffect>, D::Error> {
    let saved = Vec::<
        PendingEffectData<
            EventData<
                CardPlayFacts,
                crate::internals::zone_placement::CardPlacementData,
                crate::internals::deck_trash::DeckTrashBatchData,
            >,
        >,
    >::deserialize(deserializer)?;
    let permit = GameRestore(());
    Ok(saved
        .into_iter()
        .map(|pending| PendingEffect {
            display_grant: pending.display_grant.clone(),
            processing: pending.processing,
            prior_position: pending.prior_position,
            origin: pending.origin,
            sequence: pending.sequence,
            iid: pending.iid,
            source: pending.source,
            effect_idx: pending.effect_idx,
            controller: pending.controller,
            event: restore_event(pending.event, &permit),
            generation: pending.generation,
            owned_scan: pending.owned_scan,
            added_timing: pending.added_timing,
            granter: pending.granter,
            granted_source: pending.granted_source,
            anchor: pending.anchor,
            kind: pending.kind,
        })
        .collect())
}

fn restore_event(
    event: EventData<
        CardPlayFacts,
        crate::internals::zone_placement::CardPlacementData,
        crate::internals::deck_trash::DeckTrashBatchData,
    >,
    permit: &GameRestore,
) -> Event {
    match event {
        EventData::CardsPlaced { members } => Event::CardsPlaced {
            members: members
                .into_iter()
                .map(|data| CardPlacement::restore(data, permit))
                .collect(),
        },
        EventData::WouldSuspendForDigisorption { player, iid } => {
            Event::WouldSuspendForDigisorption { player, iid }
        }
        EventData::PhaseStarted(value) => Event::PhaseStarted(value),
        EventData::OpponentMainPhaseStarted => Event::OpponentMainPhaseStarted,
        EventData::OpponentTurnStarted => Event::OpponentTurnStarted,
        EventData::Played { play } => Event::Played {
            play: Box::new(CardPlay::restore(*play, permit)),
        },
        EventData::InvokedOnPlay { iid } => Event::InvokedOnPlay { iid },
        EventData::InvokedSecurity { iid } => Event::InvokedSecurity { iid },
        EventData::MainActivated { iid } => Event::MainActivated { iid },
        EventData::Digivolved {
            source_was_digimon,
            iid,
            dna,
            from_trash,
            by_effect,
            levels,
        } => Event::Digivolved {
            source_was_digimon,
            iid,
            dna,
            from_trash,
            by_effect,
            levels,
        },
        EventData::Attacking { facts, iid, target } => Event::Attacking { facts, iid, target },
        EventData::Blocked { iid } => Event::Blocked { iid },
        EventData::DeletedAnother {
            iid,
            deleted,
            cause,
        } => Event::DeletedAnother {
            iid,
            deleted,
            cause,
        },
        EventData::WonBattle { winner, loser_top } => Event::WonBattle { winner, loser_top },
        EventData::BattleWinDetermined { winner, loser } => {
            Event::BattleWinDetermined { winner, loser }
        }
        EventData::Suspended { members } => Event::Suspended { members },
        EventData::Unsuspended { members } => Event::Unsuspended { members },
        EventData::Blocking { blocker, owner } => Event::Blocking { blocker, owner },
        EventData::AllianceSuspended { owner } => Event::AllianceSuspended { owner },
        EventData::WouldBeDeleted { iid, cause } => Event::WouldBeDeleted { iid, cause },
        EventData::LeftBattle { members } => Event::LeftBattle { members },
        EventData::WouldLeave {
            iid,
            by_player,
            battle,
            kind,
        } => Event::WouldLeave {
            iid,
            by_player,
            battle,
            kind,
        },
        EventData::WouldBePlayed { members } => Event::WouldBePlayed { members },
        EventData::WouldBeUsed { player, card } => Event::WouldBeUsed { player, card },
        EventData::WouldLink { members } => Event::WouldLink { members },
        EventData::Deleted { members } => Event::Deleted { members },
        EventData::TurnEnded => Event::TurnEnded,
        EventData::OpponentTurnEnded => Event::OpponentTurnEnded,
        EventData::CardsPlayed { members } => Event::CardsPlayed {
            members: members
                .into_iter()
                .map(|facts| CardPlay::restore(facts, permit))
                .collect(),
        },
        EventData::OptionPlacedInBattle { iid, owner } => {
            Event::OptionPlacedInBattle { iid, owner }
        }
        EventData::OptionTrashedFromBattle { members } => {
            Event::OptionTrashedFromBattle { members }
        }
        EventData::DigiBurstActivated { owner } => Event::DigiBurstActivated { owner },
        EventData::TrashedAsDigiBurstCost { owner, card } => {
            Event::TrashedAsDigiBurstCost { owner, card }
        }
        EventData::UnderPlaced {
            host,
            by,
            origin,
            tamer,
            placed,
            face_down,
            self_cycle,
        } => Event::UnderPlaced {
            host,
            by,
            origin,
            tamer,
            placed,
            face_down,
            self_cycle,
        },
        EventData::SecurityRemoved { players, cause } => Event::SecurityRemoved { players, cause },
        EventData::CardAddedToSecurity { members } => Event::CardAddedToSecurity { members },
        EventData::SecurityFlippedFaceUp { player } => Event::SecurityFlippedFaceUp { player },
        EventData::DeckTrashed { by, player } => Event::DeckTrashed { by, player },
        EventData::TargetSwitched { attacker } => Event::TargetSwitched { attacker },
        EventData::HandTrashedByEffect { player, cards } => {
            Event::HandTrashedByEffect { player, cards }
        }
        EventData::CardAddedToHand { player, count } => Event::CardAddedToHand { player, count },
        EventData::CardReturnedToHand { members } => Event::CardReturnedToHand { members },
        EventData::OptionUsed {
            player,
            card,
            facts,
        } => Event::OptionUsed {
            player,
            card,
            facts,
        },
        EventData::MovedToBattle { iid, owner } => Event::MovedToBattle { iid, owner },
        EventData::Hatched { player } => Event::Hatched { player },
        EventData::Linked { members } => Event::Linked { members },
        EventData::LinkCardsTrashed { host, owner } => Event::LinkCardsTrashed { host, owner },
        EventData::AttackEnded { attacker } => Event::AttackEnded { attacker },
        EventData::UnderTamerTrashed { tamer, player } => {
            Event::UnderTamerTrashed { tamer, player }
        }
        EventData::PlacedUnderTamer {
            tamer,
            player,
            cards,
            face_down,
        } => Event::PlacedUnderTamer {
            tamer,
            player,
            cards,
            face_down,
        },
        EventData::WouldDigivolve {
            iid,
            into,
            origin,
            digimon_sources,
            source_treatments,
            sources,
            dna,
        } => Event::WouldDigivolve {
            iid,
            into,
            origin,
            digimon_sources,
            source_treatments,
            sources,
            dna,
        },
        EventData::WouldLeaveBoard { members } => Event::WouldLeaveBoard { members },
        EventData::DigivolutionCardTrashed { hosts } => Event::DigivolutionCardTrashed { hosts },
        EventData::TopCardTrashed { owner, card } => Event::TopCardTrashed { owner, card },
        EventData::ThisDigivolutionCardTrashed {
            by,
            owner,
            card,
            source_host,
        } => Event::ThisDigivolutionCardTrashed {
            by,
            owner,
            card,
            source_host,
        },
        EventData::WouldBeDeletedSelf {
            iid,
            owner,
            cause,
            by_player,
        } => Event::WouldBeDeletedSelf {
            iid,
            owner,
            cause,
            by_player,
        },
        EventData::WouldTrashDeck { batch, by } => Event::WouldTrashDeck {
            batch: batch.restore(permit),
            by,
        },
        EventData::WouldTrashDigivolution { targets, shape } => {
            Event::WouldTrashDigivolution { targets, shape }
        }
        EventData::DigivolutionCardReturnedToDeckBottom { host, owner, card } => {
            Event::DigivolutionCardReturnedToDeckBottom { host, owner, card }
        }
        EventData::OpponentDigivolvedOrStackAddedTo { digimon, owner } => {
            Event::OpponentDigivolvedOrStackAddedTo { digimon, owner }
        }
        EventData::SecurityChecked {
            attacker,
            owner,
            face_up,
        } => Event::SecurityChecked {
            attacker,
            owner,
            face_up,
        },
        EventData::OwnSecurityCardChecked { owner, card } => {
            Event::OwnSecurityCardChecked { owner, card }
        }
    }
}

#[cfg(test)]
pub(crate) fn test_pending_from_save(pending: serde_json::Value) -> PendingEffect {
    let mut saved = serde_json::to_value(Game::new()).unwrap();
    saved["pending"] = serde_json::json!([pending]);
    let restored: Game = serde_json::from_value(saved).unwrap();
    restored.pending.into_iter().next().unwrap()
}

#[cfg(test)]
pub(crate) fn test_event_from_save(event: serde_json::Value) -> Event {
    test_pending_from_save(serde_json::json!({
        "iid": null, "source": "fixture", "effect_idx": 0, "controller": 0,
        "event": event, "generation": 0
    }))
    .event
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_continuation_restores_play_receipts_and_pending_metadata() {
        let play = crate::CardPlay::test_receipt(crate::CardPlayFactsData {
            iid: 7,
            player: 1,
            card: "BT10-066".into(),
            facts: None,
            is_digimon: true,
            is_tamer: false,
            from_zone: Some(PlayedFrom::Trash),
            by_effect: true,
            by_decode: true,
            material_count: Some(2),
        });
        let mut game = Game::new();
        game.memory = 3;
        game.pending = [
            crate::LiveEvent::Played {
                play: Box::new(play.clone()),
            },
            crate::LiveEvent::CardsPlayed {
                members: vec![play],
            },
            crate::LiveEvent::TurnEnded,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, event)| PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: index as u64 + 1,
            iid: Some(7),
            source: "BT10-066".into(),
            effect_idx: 2,
            controller: 1,
            event,
            generation: 3,
            owned_scan: true,
            added_timing: Some(When::OnPlay),
            granter: Some(0),
            granted_source: None,
            anchor: None,
            kind: PendingKind::Effect,
        })
        .collect();
        let continuation = Continuation {
            committed: game,
            in_flight: Some(Action::Pass),
            answers: vec![Answer::Bool(true)],
            pregame: None,
        };
        let saved = serde_json::to_value(&continuation).unwrap();
        let restored: Continuation = serde_json::from_value(saved.clone()).unwrap();
        assert!(restored.committed == continuation.committed);
        assert_eq!(serde_json::to_value(&restored).unwrap(), saved);
        assert_eq!(
            restored.committed.pending[0]
                .event
                .digixros_material_count(),
            Some(2)
        );
        let [member] = restored.committed.pending[1].event.plays() else {
            panic!("saved batch retains its play receipt");
        };
        assert!(member.by_decode && member.by_effect);
    }
}
