use super::*;
use crate::state::PendingProcessing;

impl Sim<'_> {
    /// §18-1-2: collect the timing before resolving any of its effects.
    pub(super) fn queue_end_turn_processing(&mut self) -> Result<(), NeedDecision> {
        let turn = self.game.turn;
        let now = self.game.turn_count;
        for burst in std::mem::take(&mut self.game.burst_pending) {
            if let Some((controller, _)) = self.find_instance(burst.iid) {
                self.queue_processing(PendingProcessing::Burst {
                    iid: burst.iid,
                    controller,
                    origin: burst.origin,
                })?;
            }
        }
        // Q5524/Q5525 by analogy: this-turn processing repeats until actual handover.
        for memory in self.game.pending_eot_memory.clone() {
            self.queue_processing(PendingProcessing::Memory(memory))?;
        }
        let returns = std::mem::take(&mut self.game.pending_eot_returns);
        for returning in returns {
            if self.find_field_instance(returning.iid).is_some() {
                self.game.pending_eot_returns.push(returning.clone());
                self.queue_processing(PendingProcessing::Return(returning))?;
            }
        }
        let plays = std::mem::take(&mut self.game.pending_future_play);
        for play in plays {
            if play.when_turn_count == now && play.controller != turn {
                self.queue_processing(PendingProcessing::Play(play))?;
            } else {
                self.game.pending_future_play.push(play);
            }
        }
        let leaves = std::mem::take(&mut self.game.pending_future_leaves);
        for leave in leaves {
            if self.find_field_instance(leave.iid).is_none() {
                continue;
            }
            let due = leave.when_turn_count <= now
                && match leave.at {
                    FutureLeaveAt::OpponentTurnEnd => leave.controller != turn,
                    FutureLeaveAt::OwnTurnEnd => leave.controller == turn,
                };
            if due {
                if leave.repeat {
                    self.game.pending_future_leaves.push(leave.clone());
                }
                self.queue_processing(PendingProcessing::Leave(leave))?;
            } else {
                self.game.pending_future_leaves.push(leave);
            }
        }
        // Q5741: protection does not erase a recurring turn-end deletion.
        let deletes = std::mem::take(&mut self.game.pending_eot_deletes);
        for delete in deletes {
            if self.find_field_instance(delete.iid).is_some()
                && delete.expires_turn.is_none_or(|last| now <= last)
            {
                self.game.pending_eot_deletes.push(delete.clone());
                self.queue_processing(PendingProcessing::Delete(delete))?;
            }
        }
        Ok(())
    }

    fn queue_processing(&mut self, processing: PendingProcessing) -> Result<(), NeedDecision> {
        let (controller, iid, source) = match &processing {
            PendingProcessing::Burst {
                iid, controller, ..
            } => (
                *controller,
                Some(*iid),
                self.top_face(*iid).unwrap_or_default(),
            ),
            PendingProcessing::Return(returning) => (
                returning.controller,
                Some(returning.iid),
                returning
                    .by
                    .as_ref()
                    .map(|by| by.source.clone())
                    .or_else(|| self.top_face(returning.iid))
                    .unwrap_or_default(),
            ),
            PendingProcessing::Memory(memory) => (
                memory.by.as_ref().map_or(memory.player, |by| by.controller),
                memory.by.as_ref().and_then(|by| by.actor),
                memory
                    .by
                    .as_ref()
                    .map(|by| by.source.clone())
                    .unwrap_or_default(),
            ),
            PendingProcessing::Play(play) => (
                play.controller,
                None,
                play.source.clone().unwrap_or_else(|| play.card.clone()),
            ),
            PendingProcessing::Leave(leave) => (
                leave.controller,
                Some(leave.iid),
                leave
                    .by
                    .as_ref()
                    .map(|by| by.source.clone())
                    .or_else(|| self.top_face(leave.iid))
                    .unwrap_or_default(),
            ),
            PendingProcessing::Delete(delete) => (
                delete.by_player.unwrap_or(self.game.turn),
                Some(delete.iid),
                delete
                    .by
                    .as_ref()
                    .map(|by| by.source.clone())
                    .or_else(|| self.top_face(delete.iid))
                    .unwrap_or_default(),
            ),
        };
        if controller >= 2 {
            return Ok(());
        }
        self.queue_pending(PendingEffect {
            display_grant: None,
            processing: Some(processing),
            prior_position: None,
            origin: None,
            sequence: 0,
            iid,
            source,
            effect_idx: 0,
            controller,
            event: if controller == self.game.turn {
                Event::TurnEnded
            } else {
                Event::OpponentTurnEnded
            },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: None,
            kind: PendingKind::Processing,
        })
    }

    pub(super) fn pending_processing_view(
        &self,
        pending: &PendingEffect,
        processing: &PendingProcessing,
    ) -> PendingEffectView {
        let by = match processing {
            PendingProcessing::Burst { .. } => None,
            PendingProcessing::Play(play) => play.by.as_ref(),
            PendingProcessing::Leave(leave) => leave.by.as_ref(),
            PendingProcessing::Delete(delete) => delete.by.as_ref(),
            PendingProcessing::Memory(memory) => memory.by.as_ref(),
            PendingProcessing::Return(returning) => returning.by.as_ref(),
        };
        let label = processing.label();
        let actor_card = pending
            .iid
            .and_then(|iid| self.top_face(iid))
            .unwrap_or_else(|| pending.source.clone());
        let effect_ref = by.and_then(|by| by.effect_ref.clone());
        let printed = effect_ref.as_ref().and_then(|reference| {
            self.registry
                .get(&reference.card)?
                .effect_texts
                .iter()
                .find(|text| text.id == reference.id)
        });
        let link = printed.is_some_and(|text| text.section == EffectSection::Link);
        let granted = by.is_some_and(|by| by.granter.is_some());
        let donor = effect_ref
            .as_ref()
            .map(|reference| &reference.card)
            .or_else(|| by.map(|by| &by.source));
        let inherited_from = donor
            .filter(|donor| {
                **donor != actor_card
                    || link
                    || granted
                    || printed.is_some_and(|text| text.section == EffectSection::Inherited)
            })
            .cloned();
        PendingEffectView {
            processing_label: Some(label),
            effect_ref,
            card: actor_card,
            copy_position: self.effect_copy_position(None, pending.iid),
            iid: pending.iid,
            timing: Some(if pending.controller == self.game.turn {
                EffectTiming::EndOfYourTurn
            } else {
                EffectTiming::EndOfOpponentTurn
            }),
            inherited_from,
            link,
            granted,
            granter: by.and_then(|by| by.granter),
            keyword: None,
        }
    }

    pub(super) fn run_pending_processing(
        &mut self,
        pending: &PendingEffect,
        gate: Option<bool>,
    ) -> Result<(), NeedDecision> {
        if !matches!(pending.processing, Some(PendingProcessing::Play(_))) {
            self.push_processing_started(pending);
        }
        let by = match pending.processing.as_ref() {
            Some(PendingProcessing::Play(play)) => play.by.as_ref(),
            Some(PendingProcessing::Return(v)) => v.by.as_ref(),
            Some(PendingProcessing::Leave(v)) => v.by.as_ref(),
            Some(PendingProcessing::Delete(v)) => v.by.as_ref(),
            Some(PendingProcessing::Memory(v)) => v.by.as_ref(),
            _ => None,
        };
        let cause = by
            .cloned()
            .map_or(PlacementCause::Rule, PlacementCause::Effect);
        let result = self.apply_with_placements(cause, pending.generation, |sim| {
            sim.execute_pending_processing(pending, gate)
        });
        result.map_err(|mut question| {
            if question.0.prompt.processing_label.is_none()
                && question.0.prompt.cause.is_none()
                && !self.probe.as_ref().is_some_and(|probe| probe.hidden_exit)
                && let Some(processing) = &pending.processing
            {
                let view = self.pending_processing_view(pending, processing);
                question.0.prompt.cause_inherited =
                    view.effect_ref.as_ref().is_some_and(|reference| {
                        self.registry.get(&reference.card).is_some_and(|card| {
                            card.effect_texts.iter().any(|text| {
                                text.id == reference.id && text.section == EffectSection::Inherited
                            })
                        })
                    });
                question.0.prompt.cause_effect_ref = view.effect_ref;
                question.0.prompt.cause = Some(pending.source.clone());
                question.0.prompt.cause_owner = Some(view.granter.unwrap_or(pending.controller));
                question.0.prompt.cause_timing = view.timing;
                question.0.prompt.cause_granted = view.granted;
                question.0.prompt.cause_link = view.link;
            }
            question
        })
    }

    fn execute_pending_processing(
        &mut self,
        pending: &PendingEffect,
        gate: Option<bool>,
    ) -> Result<(), NeedDecision> {
        match pending.processing.as_ref() {
            Some(PendingProcessing::Burst { iid, .. }) => {
                self.process_burst_pending(*iid).map(|_| ())
            }
            Some(PendingProcessing::Return(returning)) => self
                .apply_op(
                    Op::ReturnToDeckBottom {
                        iid: returning.iid,
                        top: false,
                    },
                    returning
                        .by
                        .as_ref()
                        .map(|by| EffectSource::scheduled(by, self.registry)),
                    returning.controller,
                    pending.generation,
                )
                .map(|_| ()),
            Some(PendingProcessing::Memory(memory)) => self
                .apply_op(
                    Op::GainMemory {
                        player: memory.player,
                        delta: memory.delta,
                    },
                    None,
                    pending.controller,
                    pending.generation,
                )
                .map(|_| ()),
            Some(PendingProcessing::Play(play)) => self.play_scheduled_future(
                play,
                gate,
                DecisionScope::pending(pending.controller, pending.sequence),
                pending.generation,
                pending,
            ),
            Some(PendingProcessing::Leave(leave)) => match leave.kind {
                FutureLeaveKind::Delete => self
                    .delete_scheduled(
                        leave.iid,
                        Some(leave.controller),
                        leave.by.clone(),
                        pending.generation,
                    )
                    .map(|_| ()),
                FutureLeaveKind::ReturnTopToHand => self
                    .apply_op(
                        Op::ReturnToHand { iid: leave.iid },
                        leave
                            .by
                            .as_ref()
                            .map(|by| EffectSource::scheduled(by, self.registry)),
                        leave.controller,
                        pending.generation,
                    )
                    .map(|_| ()),
            },
            Some(PendingProcessing::Delete(delete)) => self
                .delete_scheduled(
                    delete.iid,
                    delete.by_player,
                    delete.by.clone(),
                    pending.generation,
                )
                .map(|_| ()),
            None => Ok(()),
        }
    }

    pub(super) fn stamp_processing_prompt(
        &self,
        pending: &PendingEffect,
        mut question: NeedDecision,
    ) -> NeedDecision {
        if let Some(processing) = &pending.processing {
            let view = self.pending_processing_view(pending, processing);
            question.0.prompt.processing_label = view.processing_label;
            question.0.prompt.effect_ref = view.effect_ref;
            question.0.prompt.timing = view.timing;
        }
        question
    }

    pub(super) fn push_processing_started(&mut self, pending: &PendingEffect) {
        let Some(processing) = &pending.processing else {
            return;
        };
        let view = self.pending_processing_view(pending, processing);
        self.events.push(ClientEvent::EffectActivated {
            processing_label: view.processing_label,
            effect_ref: view.effect_ref,
            source: CardRef {
                iid: view.iid,
                card: Some(view.card),
            },
            owner: pending.controller,
            timing: view.timing,
            inherited_from: view.inherited_from.map(CardRef::named),
            invoked_from: None,
            granted: view.granted,
            link: view.link,
            prevent_kw: None,
        });
    }

    pub(super) fn ask_processing_gate(
        &mut self,
        chooser: Pid,
        source: &str,
        label: &PromptText,
        gate: Option<bool>,
        scope: DecisionScope,
    ) -> Result<bool, NeedDecision> {
        if let Some(answer) = self.read_answer(
            scope,
            chooser,
            Some(Answer::Bool(false)),
            gate.map(Answer::Bool),
            |answer| match answer {
                Answer::Bool(value) => Some(*value),
                _ => None,
            },
        ) {
            return Ok(answer);
        }
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::YesNo,
            prompt: DecisionPrompt::system_labeled(
                PickIntent::MayActivate,
                source.to_owned(),
                label.clone(),
            ),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static TARGET: CardDef = CardDef {
        number: "SCHEDULE-TARGET",
        name: "Schedule target",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static MEMORY: CardDef = CardDef {
        number: "SCHEDULE-MEMORY",
        name: "End-turn memory",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 4,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 3;
        game.next_iid = 100;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![TARGET.number.into()]));
        game.players[0].deck = vec![TARGET.number.into(); 10];
        game.players[1].deck = vec![TARGET.number.into(); 10];
        game
    }

    fn assert_schedule_replay(a: &Engine<'_>, b: &Engine<'_>, registry: &Registry) {
        assert_eq!(
            serde_json::to_value(a.snapshot()).unwrap(),
            serde_json::to_value(b.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(a.decision()).unwrap(),
            serde_json::to_value(b.decision()).unwrap()
        );
        assert_eq!(a.events(), b.events());
        for viewer in [0, 1] {
            assert_eq!(
                serde_json::to_value(player_view(a.game(), viewer, registry).unwrap()).unwrap(),
                serde_json::to_value(player_view(b.game(), viewer, registry).unwrap()).unwrap()
            );
        }
    }

    fn assert_scheduled_projection(engine: &Engine<'_>, registry: &Registry, count: usize) {
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        assert_eq!(
            serde_json::to_value(engine.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(engine.decision()).unwrap(),
            serde_json::to_value(restored.decision()).unwrap()
        );
        for seat in [0, 1] {
            let view = player_view(engine.game(), seat, registry).unwrap();
            assert_eq!(
                serde_json::to_value(&view).unwrap(),
                serde_json::to_value(player_view(restored.game(), seat, registry).unwrap())
                    .unwrap()
            );
            let rows: Vec<_> = view
                .players
                .iter()
                .flat_map(|side| &side.battle)
                .filter(|card| card.iid == 1)
                .flat_map(|card| &card.lasting_effects)
                .filter(|row| matches!(row.kind, crate::InstanceEffectKind::Processing(_)))
                .collect();
            assert_eq!(rows.len(), count);
            assert!(
                rows.iter()
                    .all(|row| matches!(row.state, crate::InstanceEffectState::Scheduled))
            );
        }
    }

    fn schedule_action<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
    ) -> StepResult {
        assert!(
            legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action)
        );
        let wire = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut replay = Engine::restore(serde_json::from_slice(&wire).unwrap(), registry);
        let result = engine.act(action.clone());
        assert_eq!(replay.act(action), result);
        assert_schedule_replay(engine, &replay, registry);
        *engine = replay;
        result
    }

    fn schedule_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> StepResult {
        let selected = engine.decision().unwrap().kind.selected_answer(raw);
        let wire = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut replay = Engine::restore(serde_json::from_slice(&wire).unwrap(), registry);
        let result = engine.resume(selected.clone());
        assert_eq!(replay.resume(selected), result);
        assert_schedule_replay(engine, &replay, registry);
        *engine = replay;
        result
    }

    fn finish_schedule<'r>(engine: &mut Engine<'r>, registry: &'r Registry, mut step: StepResult) {
        for _ in 0..10 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                    options
                        .iter()
                        .position(|option| option.card == MEMORY.number)
                        .unwrap_or(0) as i32,
                ),
                other => panic!("unexpected boundary fixture decision: {other:?}"),
            };
            step = schedule_answer(engine, registry, raw);
        }
        panic!("boundary fixture did not finish");
    }

    #[test]
    fn future_leave_serialized_floor_waits_for_matching_side_even_when_overdue() {
        // Artificial saved schedules test the wire contract, not a formal card's reachability.
        let registry = Registry::new(vec![&TARGET]);
        for (controller, at) in [
            (0, FutureLeaveAt::OpponentTurnEnd),
            (1, FutureLeaveAt::OwnTurnEnd),
        ] {
            for repeat in [false, true] {
                let mut g = game();
                g.turn_count = 6;
                g.pending_future_leaves.push(FutureLeave {
                    repeat,
                    controller,
                    at,
                    when_turn_count: 5,
                    iid: 1,
                    kind: FutureLeaveKind::Delete,
                    by: None,
                });
                let mut engine = Engine::new(g, &registry);
                let original = serde_json::to_value(engine.snapshot()).unwrap();
                let wire = serde_json::to_vec(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_slice(&wire).unwrap(), &registry);
                assert_eq!(serde_json::to_value(engine.snapshot()).unwrap(), original);
                assert_eq!(
                    engine.committed().pending_future_leaves[0].when_turn_count,
                    5
                );
                assert_eq!(
                    schedule_action(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert_eq!(engine.committed().turn, 1);
                assert_eq!(engine.committed().players[0].battle.len(), 1);
                assert_eq!(engine.committed().pending_future_leaves.len(), 1);
                assert_eq!(
                    schedule_action(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert!(engine.committed().players[0].battle.is_empty());
                assert!(engine.committed().pending_future_leaves.is_empty());
            }
        }

        let mut g = game();
        g.turn_count = 6;
        g.pending_future_leaves.push(FutureLeave {
            repeat: false,
            controller: 0,
            at: FutureLeaveAt::OpponentTurnEnd,
            when_turn_count: 8,
            iid: 1,
            kind: FutureLeaveKind::Delete,
            by: None,
        });
        let mut engine = Engine::new(g, &registry);
        for _ in 0..3 {
            assert_eq!(
                schedule_action(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(engine.committed().players[0].battle.len(), 1);
            assert_eq!(
                engine.committed().pending_future_leaves[0].when_turn_count,
                8
            );
        }
        assert_eq!(
            schedule_action(&mut engine, &registry, Action::Pass),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].battle.is_empty());
        assert!(engine.committed().pending_future_leaves.is_empty());
    }

    #[test]
    fn future_leave_first_attempt_is_consumed_but_repeat_reaches_a_postponed_second_end() {
        static ONCE_PROTECTED: CardDef = CardDef {
            number: "SCHEDULE-ONCE-PROTECTED",
            name: "Once protected",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WouldBeDeleted,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: Vec::new(),
                            replace: crate::ReplaceData::PreventLeave,
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // Artificial protection and memory effects isolate two end timings in the same turn.
        let registry = Registry::new(vec![&TARGET, &MEMORY, &ONCE_PROTECTED]);
        for repeat in [false, true] {
            let mut g = game();
            g.players[0].battle = vec![
                Instance::new(1, vec![ONCE_PROTECTED.number.into()]),
                Instance::new(2, vec![MEMORY.number.into()]),
            ];
            g.pending_future_leaves.push(FutureLeave {
                repeat,
                controller: 0,
                at: FutureLeaveAt::OwnTurnEnd,
                when_turn_count: 0,
                iid: 1,
                kind: FutureLeaveKind::Delete,
                by: None,
            });
            let mut engine = Engine::new(g, &registry);
            assert_scheduled_projection(&engine, &registry, 1);
            let step = schedule_action(&mut engine, &registry, Action::Pass);
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(
                engine.game().pending_future_leaves.len(),
                usize::from(repeat)
            );
            assert!(
                engine
                    .game()
                    .pending
                    .iter()
                    .any(|pending| matches!(pending.processing, Some(PendingProcessing::Leave(_))))
            );
            assert_scheduled_projection(&engine, &registry, 1);
            finish_schedule(&mut engine, &registry, step);
            assert_eq!(engine.committed().turn, 0);
            assert_eq!(engine.committed().memory, 1);
            assert!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .any(|card| card.iid == 1)
            );
            assert_eq!(
                engine.committed().pending_future_leaves.len(),
                usize::from(repeat)
            );
            assert_scheduled_projection(&engine, &registry, usize::from(repeat));
            let step = schedule_action(&mut engine, &registry, Action::Pass);
            finish_schedule(&mut engine, &registry, step);
            assert_eq!(engine.committed().turn, 1);
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .any(|card| card.iid == 1),
                !repeat
            );
            assert!(engine.committed().pending_future_leaves.is_empty());
            assert_scheduled_projection(&engine, &registry, 0);
        }
    }

    #[test]
    fn future_leave_does_not_attach_to_a_same_number_copy_after_the_target_departs() {
        static REMOVE: CardDef = CardDef {
            number: "SCHEDULE-REMOVE",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        // The remove effect and initial schedule are artificial; every action uses public Engine.
        let registry = Registry::new(vec![&REMOVE, &crate::cards::card_st1_03::CARD]);
        let mut g = game();
        g.turn_count = 6;
        g.players[0].battle = vec![Instance::new(1, vec!["ST1-03".into()])];
        g.players[0].hand = vec![REMOVE.number.into(), "ST1-03".into()];
        for side in &mut g.players {
            side.deck = vec!["ST1-03".into(); 10];
        }
        g.pending_future_leaves.push(FutureLeave {
            repeat: false,
            controller: 1,
            at: FutureLeaveAt::OpponentTurnEnd,
            when_turn_count: 6,
            iid: 1,
            kind: FutureLeaveKind::Delete,
            by: None,
        });
        let mut engine = Engine::new(g, &registry);
        assert_eq!(
            schedule_action(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }
            ),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].battle.is_empty());
        assert_eq!(
            schedule_action(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 }
            ),
            StepResult::Idle
        );
        let replacement = engine.committed().players[0].battle[0].iid;
        assert_ne!(replacement, 1);
        assert_eq!(
            schedule_action(&mut engine, &registry, Action::Pass),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].battle[0].iid, replacement);
        assert!(engine.committed().pending_future_leaves.is_empty());
    }

    #[test]
    fn future_return_tracks_normal_evolution_and_returns_only_the_actual_top_copy() {
        // Artificial schedule; the cards and normal evolution are formal, legal actions.
        let registry = Registry::new(vec![
            &crate::cards::card_st1_03::CARD,
            &crate::cards::card_st1_07::CARD,
        ]);
        let mut g = game();
        g.turn_count = 6;
        g.players[0].battle = vec![Instance::new(1, vec!["ST1-03".into()])];
        g.players[0].hand = vec!["ST1-07".into()];
        for side in &mut g.players {
            side.deck = vec!["ST1-03".into(); 10];
        }
        g.pending_future_leaves.push(FutureLeave {
            repeat: false,
            controller: 1,
            at: FutureLeaveAt::OpponentTurnEnd,
            when_turn_count: 6,
            iid: 1,
            kind: FutureLeaveKind::ReturnTopToHand,
            by: None,
        });
        let mut engine = Engine::new(g, &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        let top_cid = &before["players"][0]["hand"][0]["identity"]["cid"];
        let under_cid = &before["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"];
        assert!(top_cid.as_u64().is_some() && under_cid.as_u64().is_some());
        assert_ne!(top_cid, under_cid);
        assert_eq!(
            schedule_action(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }
            ),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].battle[0].iid, 1);
        assert_eq!(
            schedule_action(&mut engine, &registry, Action::Pass),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].battle.is_empty());
        let after = serde_json::to_value(engine.committed()).unwrap();
        assert!(
            after["players"][0]["hand"]
                .as_array()
                .unwrap()
                .iter()
                .any(|card| &card["identity"]["cid"] == top_cid)
        );
        assert!(
            after["players"][0]["trash"]
                .as_array()
                .unwrap()
                .iter()
                .any(|card| &card["identity"]["cid"] == under_cid)
        );
        for viewer in [
            EventViewer::Seat(0),
            EventViewer::Seat(1),
            EventViewer::Public,
        ] {
            assert!(engine.event_log().project(viewer).iter().any(|event| matches!(event,
                ClientEvent::LeftField { card, to: Zone::Hand, .. } if card.iid == Some(1) && card.card.as_deref() == Some("ST1-07")
            )));
        }
    }

    #[test]
    fn metalgreymon_repayment_repeats_until_actual_handover() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.next_iid = 100;
        game.players[0].deck = vec!["BT1-021".into(); 10];
        game.players[1].deck = vec!["BT1-021".into(); 10];
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT1-021".into()]));
        let mut stack = vec!["BT9-109".into(); 4];
        stack.extend(vec!["BT8-069".into(); 3]);
        stack.push("BT9-111".into());
        game.players[0].battle.push(Instance::new(2, stack));
        game.players[1]
            .battle
            .push(Instance::new(3, vec!["BT1-010".into()]).with_suspended(true));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 3);
        assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
            panic!("repayment and Ouryuken must share the ordering window");
        };
        let repayment = options
            .iter()
            .position(|o| o.processing_label.is_some())
            .unwrap();
        assert_eq!(
            engine.answer_choice(Answer::Number(repayment as i32)),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::ChooseCards { .. }
        ));
        assert_eq!(
            crate::cards::common::resume_with_placement_order(
                &mut engine,
                Answer::Indices((0..7).collect()),
            ),
            StepResult::Idle
        );
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.committed().memory, 1);
        assert_eq!(engine.committed().pending_eot_memory.len(), 1);
        assert_eq!(engine.act(Action::Pass), StepResult::Idle);
        assert_eq!(engine.committed().memory, -6);
        assert_eq!(engine.committed().turn, 1);
        assert!(engine.committed().pending_eot_memory.is_empty());
        assert_eq!(engine.act(Action::Pass), StepResult::Idle);
        assert_eq!(
            engine.committed().memory,
            3,
            "no repayment leaks into the next turn"
        );
    }

    #[test]
    fn each_scheduled_memory_change_survives_its_source_leaving() {
        let registry = Registry::new(vec![&TARGET, &MEMORY]);
        let mut game = game();
        // Two separate activations, with both sources already gone.
        for actor in [20, 21] {
            game.pending_eot_memory.push(crate::state::PendingMemory {
                player: 0,
                delta: -3,
                by: Some(crate::EventEffectData {
                    display_origin: None,
                    source_iid: None,
                    source_types: None,
                    effect_ref: None,
                    source: TARGET.number.into(),
                    actor: Some(actor),
                    actor_facts: None,
                    controller: 0,
                    granter: None,
                }),
            });
        }
        let mut engine = Engine::new(game, &registry);
        crate::cards::common::act_scripted(&mut engine, Action::Pass, &[Answer::Number(2)]);
        assert_eq!(engine.committed().memory, -9);
        assert!(engine.committed().pending_eot_memory.is_empty());
    }

    #[test]
    fn phantom_pain_pending_disappears_when_brachiomon_gains_option_immunity() {
        let mut cards = crate::cards::all_cards();
        cards.push(&MEMORY);
        let registry = Registry::new(cards);
        let mut game = game();
        game.turn = 1;
        game.turn_count = 3;
        game.memory = -5;
        game.players[0].battle = vec![
            Instance::new(1, vec!["BT25-019".into()]),
            Instance::new(2, vec![MEMORY.number.into()]),
        ];
        game.players[1].battle = vec![Instance::new(3, vec!["BT3-077".into()])];
        game.players[1].hand = vec!["EX6-070".into()];
        game.players[0].deck = vec!["BT1-010".into(); 10];
        game.players[1].deck = vec!["BT1-010".into(); 10];
        let mut engine = Engine::new(game, &registry);
        crate::cards::common::act_scripted(
            &mut engine,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        assert_eq!(engine.act(Action::Pass), StepResult::Idle);
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
            panic!("immunity, granted deletion and memory must be independently sortable");
        };
        assert_eq!(options.len(), 3);
        let granted = options.iter().find(|option| option.granted).unwrap();
        assert_eq!(
            granted.effect_ref,
            registry.get("EX6-070").unwrap().effect_ref(1)
        );
        assert_eq!(granted.effect_ref.as_ref().unwrap().id, "granted-1");
        let immunity = options
            .iter()
            .position(|o| o.card == "BT25-019" && !o.granted)
            .unwrap();
        assert_eq!(
            engine.answer_choice(Answer::Number(immunity as i32)),
            StepResult::Idle,
            "the invalid granted effect must disappear before another ordering menu"
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.committed().memory, 1);
        assert!(
            !engine
                .events()
                .iter()
                .any(|e| matches!(e, ClientEvent::EffectActivated { granted: true, .. }))
        );
    }

    #[test]
    fn phantom_pain_grant_checks_immunity_to_its_donor_at_trigger_time() {
        let registry = Registry::new(crate::cards::all_cards());
        for (immunity, survives) in [
            (Immunity::OpponentOptionEffects, true),
            (Immunity::OpponentDigimonEffects, false),
        ] {
            let mut game = game();
            let mut host = Instance::new(1, vec!["BT1-010".into()]);
            host.installed.push(Installed {
                display_origin: None,
                id: 1,
                source: "EX6-070".into(),
                effect_idx: 1,
                expires: crate::DurationData::Permanent,
                granter: Some(1),
                granted_source: None,
            });
            host.buffs.push(Buff::rule(
                BuffKind::Immune(immunity),
                crate::DurationData::Permanent,
            ));
            game.players[0].battle = vec![host];
            game.players[0].deck = vec!["BT1-010".into(); 10];
            game.players[1].deck = vec!["BT1-010".into(); 10];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert_eq!(
                engine.committed().players[0].battle.len(),
                usize::from(survives)
            );
            assert_eq!(
                engine.events().iter().any(|event| matches!(
                    event,
                    ClientEvent::EffectActivated { granted: true, .. }
                )),
                !survives
            );
        }
    }

    #[test]
    fn reserved_processing_keeps_its_target_and_printed_donor_separate() {
        static DONOR: CardDef = CardDef {
            number: "RESERVED-DONOR",
            effect_texts: &[EffectText {
                passive: &[],
                id: "reserved-delete",
                registrations: &[0],
                section: EffectSection::Link,
                heading: None,

                text: PromptText::new("Delete later", "後で消滅", "稍後消滅", "稍后消灭"),
            }],
            ..CardDef::EMPTY
        };
        let reference = EffectRef {
            card: DONOR.number.into(),
            id: "reserved-delete".into(),
        };
        let registry = Registry::new(vec![&TARGET, &DONOR]);
        let mut game = game();
        game.pending_eot_deletes.push(PendingEotDelete {
            expires_turn: None,
            iid: 1,
            by_player: Some(0),
            by: Some(crate::EventEffectData {
                display_origin: None,
                source_iid: None,
                source_types: None,
                effect_ref: Some(reference.clone()),
                source: DONOR.number.into(),
                actor: Some(1),
                actor_facts: None,
                controller: 0,
                granter: None,
            }),
        });
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.queue_end_turn_processing().unwrap();
        let pending = &sim.game.pending[0];
        let view = sim.pending_processing_view(pending, pending.processing.as_ref().unwrap());
        assert_eq!(view.card, TARGET.number);
        assert_eq!(view.iid, Some(1));
        assert_eq!(view.effect_ref, Some(reference));
        assert_eq!(view.inherited_from.as_deref(), Some(DONOR.number));
        assert!(view.link);
        assert!(!view.granted);
    }

    #[test]
    fn scheduled_deletion_keeps_the_prevention_prompt_and_its_cause_separate() {
        static PROTECTED: CardDef = CardDef {
            number: "RESERVED-PROTECTED",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            effect_texts: &[EffectText {
                passive: &[],
                id: "protect",
                registrations: &[0],
                section: EffectSection::Main,
                heading: None,

                text: PromptText::new("Prevent", "防ぐ", "防止", "防止"),
            }],
            effects: &[Effect::new(
                When::WouldBeDeleted,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.pick_yesno()? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::Delete {
                                iid: ctx.game.test_reference(2),
                            }],
                            replace: crate::ReplaceData::PreventLeave,
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TARGET, &PROTECTED, &MEMORY]);
        let mut game = game();
        game.players[0].battle = vec![
            Instance::new(1, vec![PROTECTED.number.into()]),
            Instance::new(2, vec![TARGET.number.into()]),
        ];
        let cause = EffectRef {
            card: MEMORY.number.into(),
            id: "scheduled-delete".into(),
        };
        game.pending_eot_deletes.push(PendingEotDelete {
            expires_turn: None,
            iid: 1,
            by_player: Some(1),
            by: Some(crate::EventEffectData {
                display_origin: None,
                source_iid: None,
                source_types: None,
                effect_ref: Some(cause.clone()),
                source: MEMORY.number.into(),
                actor: None,
                actor_facts: None,
                controller: 1,
                granter: None,
            }),
        });
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
        let prompt = &engine.decision().unwrap().prompt;
        assert_eq!(
            prompt.effect_ref,
            Some(EffectRef {
                card: PROTECTED.number.into(),
                id: "protect".into()
            })
        );
        assert_eq!(prompt.cause_effect_ref, Some(cause));
        assert_eq!(prompt.cause.as_deref(), Some(MEMORY.number));
        assert_eq!(prompt.cause_owner, Some(1));
        assert!(prompt.processing_label.is_none());
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(engine.committed().players[0].battle[0].iid, 2);
    }

    #[test]
    fn scheduled_delete_is_ordered_with_turn_end_effects_even_if_memory_postpones_handover() {
        let registry = Registry::new(vec![&TARGET, &MEMORY]);
        let mut game = game();
        game.players[0]
            .battle
            .push(Instance::new(2, vec![MEMORY.number.into()]));
        game.pending_eot_deletes.push(PendingEotDelete {
            expires_turn: None,
            iid: 1,
            by_player: Some(0),
            by: None,
        });
        let mut engine = Engine::new(game, &registry);
        assert_scheduled_projection(&engine, &registry, 1);
        assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
        assert_eq!(engine.game().pending_eot_deletes.len(), 1);
        assert!(
            engine
                .game()
                .pending
                .iter()
                .any(|pending| matches!(pending.processing, Some(PendingProcessing::Delete(_))))
        );
        assert_scheduled_projection(&engine, &registry, 1);
        let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
            panic!("turn-end processing must share the effect ordering window");
        };
        assert_eq!(options.len(), 2);
        let memory = options
            .iter()
            .position(|option| option.card == MEMORY.number)
            .unwrap();
        assert_eq!(
            engine.answer_choice(Answer::Number(memory as i32)),
            StepResult::Idle
        );
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.committed().memory, 1);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|card| card.iid == 1)
        );
        assert_scheduled_projection(&engine, &registry, 0);
    }

    #[test]
    fn memory_repayment_shares_the_ordering_window_and_applies_before_handover() {
        for (gain_first, expected) in [(true, -9), (false, -6)] {
            let registry = Registry::new(vec![&TARGET, &MEMORY]);
            let mut game = game();
            game.players[0]
                .battle
                .push(Instance::new(2, vec![MEMORY.number.into()]));
            game.pending_eot_memory.push(crate::state::PendingMemory {
                player: 0,
                delta: -10,
                by: None,
            });
            let mut engine = Engine::new(game, &registry);
            assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
            let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind
            else {
                panic!("memory processing must share the effect ordering window");
            };
            assert_eq!(options.len(), 2);
            let selected = options
                .iter()
                .position(|option| option.processing_label.is_none() == gain_first)
                .unwrap();
            assert_eq!(
                engine.answer_choice(Answer::Number(selected as i32)),
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, expected);
            assert_eq!(engine.committed().turn, 1);
            assert!(engine.committed().pending_eot_memory.is_empty());
        }
    }

    #[test]
    fn burst_trash_shares_the_batch_and_runs_before_postponed_handover() {
        let registry = Registry::new(vec![&TARGET, &MEMORY]);
        let mut game = game();
        game.players[0].battle[0].stack.push(TARGET.number.into());
        game.players[0]
            .battle
            .push(Instance::new(2, vec![MEMORY.number.into()]));
        game.burst_pending.push(1.into());
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
            panic!("burst processing must share the turn-end batch");
        };
        assert_eq!(options.len(), 2);
        for seat in 0..2 {
            let view = crate::player_view(engine.game(), seat, &registry).unwrap();
            let reserved: Vec<_> = view.players[0].battle[0]
                .lasting_effects
                .iter()
                .filter(|row| matches!(row.kind, crate::InstanceEffectKind::Processing(_)))
                .collect();
            assert_eq!(
                reserved.len(),
                1,
                "the drained one-shot reservation remains in its real pending batch"
            );
        }
        let memory = options
            .iter()
            .position(|option| option.card == MEMORY.number)
            .unwrap();
        assert_eq!(
            engine.answer_choice(Answer::Number(memory as i32)),
            StepResult::Idle
        );
        let game = engine.committed();
        assert_eq!(game.turn, 0);
        assert_eq!(game.memory, 1);
        assert_eq!(
            game.players[0].battle[0]
                .stack
                .iter()
                .map(|card| card.card.number().as_str())
                .collect::<Vec<_>>(),
            vec![TARGET.number]
        );
        assert_eq!(game.players[0].trash, vec![TARGET.number.to_owned()]);
        assert!(game.burst_pending.is_empty());
        assert!(
            crate::player_view(game, 0, &registry).unwrap().players[0].battle[0]
                .lasting_effects
                .is_empty()
        );
    }

    #[test]
    fn recurring_delete_survives_protection_but_next_turn_leave_expires() {
        for recurring in [true, false] {
            let registry = Registry::new(vec![&TARGET]);
            let mut game = game();
            game.players[0].battle[0].buffs.push(Buff::rule(
                BuffKind::Immune(Immunity::DeletionByOpponentEffects),
                crate::DurationData::Permanent,
            ));
            if recurring {
                game.pending_eot_deletes.push(PendingEotDelete {
                    expires_turn: None,
                    iid: 1,
                    by_player: Some(1),
                    by: None,
                });
            } else {
                game.pending_future_leaves.push(FutureLeave {
                    repeat: false,
                    controller: 1,
                    when_turn_count: game.turn_count,
                    iid: 1,
                    kind: FutureLeaveKind::Delete,
                    at: FutureLeaveAt::OpponentTurnEnd,
                    by: None,
                });
            }
            let mut engine = Engine::new(game, &registry);
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert_eq!(engine.committed().players[0].battle.len(), 1);
            let mut next = engine.committed().clone();
            next.players[0].battle[0].buffs.clear();
            next.phase = Phase::Main;
            let mut engine = Engine::new(next, &registry);
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert_eq!(engine.committed().players[0].battle.is_empty(), recurring);
        }
    }
}
