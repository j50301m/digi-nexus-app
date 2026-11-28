//! Effect-box ops — granting a box to another instance and activating a box on
//! a field or security card as the acting card's own effect.

use super::*;

/// Choose the printed effect to invoke.
pub(super) use crate::decision::prompt::catalog::engine_sim_effect_box::ACTIVATE_BOX_PICK;

impl<'a> Sim<'a> {
    pub(super) fn invoked_effect_label(&self, card: &str, registration: usize) -> PromptText {
        let Some(text) = self.registry.get(card).and_then(|def| {
            def.effect_texts
                .iter()
                .find(|text| text.registrations.contains(&registration))
        }) else {
            return PromptText::uniform(card);
        };
        PromptText::owned(
            format!("{card} · {}", text.text.en),
            format!("{card} · {}", text.text.ja),
            format!("{card} · {}", text.text.zh_hant),
            format!("{card} · {}", text.text.zh_hans),
        )
    }

    /// Resolve held or borrowed printed boxes through the shared resolver, without
    /// draining ordinary pending effects or running a rule check before the parent.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn activate_effect_box(
        &mut self,
        target_iid: Iid,
        invocation: EffectInvocation,
        invoking_source: Option<EffectSource<'_>>,
        when: When,
        include_under: bool,
        only_bottom: bool,
        only_top_under: bool,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some((p, ix)) = self.find_instance(target_iid) else {
            self.refuse(Some(target_iid), FailReason::Gone);
            return Ok(false);
        };
        let stack = self.game.players[p].battle[ix].stack.clone();
        let top_ix = stack.len().saturating_sub(1);
        // M4: the TOP-UNDER position (`stack[len-2]`), or `None` for a <2-card stack.
        let top_under_ix = top_ix.checked_sub(1).filter(|_| stack.len() >= 2);
        let owns_boxes =
            !include_under && !only_bottom && !only_top_under && invocation.under_card.is_none();
        let mut candidates = if owns_boxes {
            self.read_op_query(|reader| reader.held_effect_boxes(target_iid, when))?
        } else {
            Vec::new()
        };
        for (i, card) in stack.iter().enumerate() {
            if owns_boxes {
                break;
            }
            let is_top = i == top_ix;
            if let Some(selected) = invocation.under_card
                && (selected.host != target_iid || Some(i) != selected.resolve(self.game) || is_top)
            {
                continue;
            }
            // M2: `only_bottom` restricts candidates to the bottom card (index 0) — the card
            // Apocalymon just placed there. M4: `only_top_under` restricts to `stack[len-2]`
            // — the card just placed as the TOP digivolution card. Both take precedence over
            // `include_under`/the top default (and each other → `only_bottom` first, arbitrary; no card
            // sets both).
            if only_bottom {
                if i != 0 {
                    continue;
                }
            } else if only_top_under {
                if Some(i) != top_under_ix {
                    continue;
                }
            } else if !is_top && !include_under && invocation.under_card.is_none() {
                continue;
            }
            // BT10-112 invokes the just-placed UNDER-card's TOP-box, so an under-card candidate is
            // matched at `ActiveAt::Top` (the box is the under-card's own printed top effect), not at
            // `ActiveAt::Inherited`. The top card's candidate is likewise its `ActiveAt::Top` box.
            // §4-7-9: a face-down slot has no printed box to invoke.
            let Some(def) = card.face_up().and_then(|c| self.registry.get(c)) else {
                continue;
            };
            for (idx, eff) in def.effects.iter().enumerate() {
                if eff.when.includes_timing(when) && eff.active_at == ActiveAt::Top {
                    candidates.push(Responder {
                        display_grant: None,
                        origin: Some(EffectOrigin::Card(card.card.identity)),
                        iid: Some(target_iid),
                        source: card.card.number().clone(),
                        effect_idx: idx,
                        controller,
                        owned: false,
                        granter: None,
                        granted_source: None,
                        anchor: None,
                    });
                }
            }
        }
        if candidates.is_empty() {
            self.refuse(Some(target_iid), FailReason::NotEligible);
            return Ok(false);
        }
        let mut any_activated = false;
        while !candidates.is_empty() {
            if owns_boxes {
                let held = self.read_query(|reader| reader.held_effect_boxes(target_iid, when))?;
                candidates.retain(|candidate| {
                    held.iter().any(|current| {
                        candidate.origin == current.origin
                            && candidate.source == current.source
                            && candidate.effect_idx == current.effect_idx
                            && candidate.granter == current.granter
                    })
                });
                if candidates.is_empty() {
                    break;
                }
            }
            let mut labels: Vec<PromptText> = candidates
                .iter()
                .map(|r| self.invoked_effect_label(&r.source, r.effect_idx))
                .collect();
            let src = self.top_face(target_iid).unwrap_or_default();
            let decline = invocation.optional.then_some(labels.len());
            if decline.is_some() {
                labels.push(PromptText::uniform("decline"));
            }
            let chosen = self.ask_mode_labeled_targets_scoped(
                controller,
                labels,
                Vec::new(),
                &src,
                &ACTIVATE_BOX_PICK,
                DecisionScope::default(),
                decline,
            )?;
            if Some(chosen) == decline {
                return Ok(any_activated);
            }
            let Some(_) = candidates.get(chosen) else {
                self.refuse(None, FailReason::Malformed);
                return Ok(false);
            };
            let chosen = candidates.remove(chosen);
            // Invoke through the shared resolver before the parent continues, with full pause /
            // pick / chain support, attributed to the chosen card and keyed at `target_iid`. The
            // synthetic carrier event MATCHES the invoked `when` (M2,): an `[On Deletion]` box
            // (BT11-097) gets `Event::Deleted`, an `[On Play]` box (BT11-029, a Tamer) gets
            // `Event::Played`, a `[When Digivolving]` box (BT10-110/112) keeps `Event::Digivolved` —
            // unchanged for the existing callers. A box's `run` that destructures `ctx.event` therefore
            // sees the event shape its `when` implies, and a `box's self_iid`-relative reads point at
            // `target_iid`. Any other `when` falls back to the digivolve carrier (no BT card uses it).
            let actor = invocation.as_this_effect.unwrap_or(target_iid);
            let owner = self.find_instance(actor).map_or(p, |(owner, _)| owner);
            let event = self.synthetic_box_event(when, actor, owner)?;
            let activated = self.run_effect_inline(
                &PendingEffect {
                    display_grant: chosen.display_grant.clone(),
                    processing: None,
                    prior_position: None,
                    origin: chosen.origin,
                    sequence: 0,
                    iid: Some(actor),
                    source: chosen.source.clone(),
                    effect_idx: chosen.effect_idx,
                    controller,
                    event,
                    generation,
                    owned_scan: owns_boxes && chosen.owned,
                    added_timing: None,
                    granter: chosen.granter,
                    granted_source: chosen.granted_source,
                    anchor: None,
                    kind: PendingKind::Effect,
                },
                invocation,
                invoking_source,
            )?;
            any_activated |= activated;
            if !invocation.all_boxes {
                break;
            }
        }
        Ok(any_activated)
    }

    pub(super) fn activate_own_security_effect_box(
        &mut self,
        actor: Iid,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let candidates = self.read_op_query(|reader| reader.own_security_boxes(actor))?;
        if candidates.is_empty() {
            self.refuse(Some(actor), FailReason::NotEligible);
            return Ok(false);
        }
        let selected = if candidates.len() == 1 {
            0
        } else {
            let labels = candidates
                .iter()
                .map(|r| self.invoked_effect_label(&r.source, r.effect_idx))
                .collect();
            let src = candidates
                .first()
                .map(|r| r.source.clone())
                .unwrap_or_default();
            self.ask_mode_prompts(controller, labels, &src, &ACTIVATE_BOX_PICK)?
        };
        let Some(chosen) = candidates.get(selected) else {
            self.refuse(Some(actor), FailReason::Malformed);
            return Ok(false);
        };
        let mut pending = chosen
            .clone()
            .into_pending(Event::InvokedSecurity { iid: actor });
        pending.controller = controller;
        pending.generation = generation;
        self.run_effect_inline(&pending, EffectInvocation::default(), None)
    }

    /// Resolve the face-up card's printed box with explicit actor/source authority.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn activate_security_effect_box(
        &mut self,
        player: Pid,
        sec_index: usize,
        invocation: EffectInvocation,
        invoking_source: Option<EffectSource<'_>>,
        when: When,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        // Fail-closed re-validation: the card must exist AND be face up (§15-14-5 — only a public
        // face-up card's boxes are reachable); an index-driven op never trusts a stale pick.
        let Some(sec) = self
            .game
            .players
            .get(player)
            .and_then(|pl| pl.security.get(sec_index))
        else {
            let reason = if self.game.players.get(player).is_none() {
                FailReason::Malformed
            } else {
                FailReason::Gone
            };
            self.refuse(None, reason);
            return Ok(false);
        };
        if !sec.faceup {
            self.refuse(None, FailReason::NotEligible);
            return Ok(false);
        }
        let card = sec.card.clone();
        let Some(def) = self.registry.get(&card) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(false);
        };
        let candidates: Vec<usize> = def
            .effects
            .iter()
            .enumerate()
            .filter(|(_, eff)| eff.when.includes_timing(when) && eff.active_at == ActiveAt::Top)
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            self.refuse(None, FailReason::NotEligible);
            return Ok(false);
        }
        let chosen = if candidates.len() == 1 {
            0
        } else {
            let labels = candidates
                .iter()
                .map(|index| self.invoked_effect_label(&card, *index))
                .collect();
            self.ask_mode_prompts(controller, labels, &card, &ACTIVATE_BOX_PICK)?
        };
        let Some(&effect_idx) = candidates.get(chosen) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(false);
        };
        // Resolve inline with the shared pause / pick / chain support. The
        // synthetic carrier matches the invoked `when` (an `[On Play]` box gets `Event::Played`);
        // its iid is the `Iid::MAX` sentinel — there is no field instance behind this box.
        let actor = invocation.as_this_effect;
        let owner = actor
            .and_then(|iid| self.find_instance(iid))
            .map_or(player, |(p, _)| p);
        let event = self.synthetic_box_event(when, actor.unwrap_or(crate::Iid::MAX), owner)?;
        self.run_effect_inline(
            &PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: Some(EffectOrigin::Card(card.identity)),
                sequence: 0,
                iid: actor,
                source: card.number().clone(),
                effect_idx,
                controller,
                event,
                generation,
                owned_scan: false,
                added_timing: None,
                granter: None,
                granted_source: None,
                // 拷問定案・預設 1: deliberately NO anchor — this is an engine-synthesized
                // carrier for the security card being resolved RIGHT NOW; no card of it lies in a
                // zone the exit choke tracks, and its lifetime crosses no removal. If this carrier
                // ever starts living past the §13 resolution window, revisit this line.
                anchor: None,
                kind: PendingKind::Effect,
            },
            invocation,
            invoking_source,
        )
    }

    /// Supply the invoked timing with the acting host's current information.
    fn synthetic_box_event(
        &mut self,
        when: When,
        target: Iid,
        owner: Pid,
    ) -> Result<Event, NeedDecision> {
        Ok(match when {
            When::OnPlay => Event::InvokedOnPlay { iid: target },
            When::OnDeletion => Event::Deleted {
                members: vec![Deletion {
                    battle_opponent: None,
                    iid: target,
                    top: self.top_face(target).unwrap_or_default(),
                    owner,
                    cause: Cause::Effect,
                    had_digivolution: self
                        .board(owner)
                        .instance(target)
                        .is_some_and(|inst| inst.digivolution_len() > 0),
                    // Invocation does not move any card into trash.
                    digivolution_cards: Vec::new(),
                    facts: self.capture_card_at_event(target)?,
                    by: None,
                }],
            },
            _ => Event::Digivolved {
                iid: target,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,
                source_was_digimon: false,
            },
        })
    }

    /// Expiring one grant must not transfer its use count to the next installation.
    pub(super) fn remove_installed_effect(&mut self, iid: Iid, index: usize) {
        let Some((owner, zone, at)) = self.find_field_instance(iid) else {
            return;
        };
        let inst = self.game.field_state_mut(owner, zone, at);
        if index >= inst.installed.len() {
            return;
        }
        inst.installed.remove(index);
        self.forget_installed_observer(iid, index);
    }

    /// The [`Op::GrantEffect`] arm of [`Sim::apply_op`].
    pub(super) fn op_grant_effect(
        &mut self,
        targets: Vec<Iid>,
        source: CardId,
        effect_idx: usize,
        expires: Duration,
        controller: Pid,
        rules_source: Option<EffectSource<'_>>,
    ) -> OpReport {
        // An installed box is live by MEMBERSHIP — the installed scans fire it without
        // re-checking `active_at` — so an OFF-FIELD-scoped box is refused HERE, at the
        // one write site, instead of in each of the scans (see
        // `ActiveAt::live_in_battle_area`). Unresolvable `(source, idx)` is likewise not
        // installed: every scan already skips it, so the entry would be inert anyway.
        let Some(eff) = self.resolve(&source, effect_idx) else {
            self.refuse(None, FailReason::Malformed);
            return OpReport::counted(CountSubject::Targets, 0, false);
        };
        if !eff.active_at.live_in_battle_area() {
            self.refuse(None, FailReason::NotEligible);
            return OpReport::counted(CountSubject::Targets, 0, false);
        }
        let expires = self.resolve_duration(expires, controller);
        let granted_source = rules_source
            .map(|source| source.granted_source(self.board(self.game.turn), self.registry));
        let display_origin = rules_source.map(|src| src.field_origin(self.registry, controller));
        let requested = targets.len();
        let mut landed = 0usize;
        for t in targets {
            if let Some((p, ix)) = self.find_instance(t) {
                landed += 1;
                let id = self.game.allocate_grant_id();
                self.game
                    .field_state_mut(p, FieldZone::Battle, ix)
                    .installed
                    .push(Installed {
                        display_origin: display_origin.clone(),
                        id,
                        source: source.clone(),
                        effect_idx,
                        expires,
                        // The granting effect's controller — the box will RUN as the
                        // recipient's own, so this is the only record of the donor's side.
                        granter: Some(controller),
                        granted_source,
                    });
            } else {
                self.refuse(Some(t), FailReason::Gone);
            }
        }
        self.grant_complete(requested, landed)
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::{PROBE_EFFECT, ProbeRun, Sim};
    use crate::*;

    #[test]
    fn invoking_one_of_two_same_card_boxes_names_each_effect() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT20-079".into()]));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let question = sim
            .activate_effect_box(
                1,
                crate::EffectInvocationData::default(),
                None,
                When::OnPlay,
                false,
                false,
                false,
                0,
                0,
            )
            .unwrap_err();
        let DecisionKind::ChooseMode { labels, .. } = question.0.kind else {
            panic!("two invocable effects require a choice");
        };
        assert_eq!(labels.len(), 2);
        assert_ne!(labels[0], labels[1]);
        assert!(labels[0].en.contains("Delete"));
        assert!(labels[1].en.contains("Play"));
        for label in labels {
            for text in [&label.en, &label.ja, &label.zh_hant, &label.zh_hans] {
                assert!(text.starts_with("BT20-079 · "));
                assert!(text.chars().count() > "BT20-079 · ".chars().count());
            }
        }
    }

    // A granted box is live by MEMBERSHIP: every `Instance::installed` scan fires it without
    // re-checking `active_at` (it must not — a plain grant may install a `Top`-authored box).
    // So an OFF-FIELD-scoped box reaching `installed` would answer on-field windows that the
    // off-field self-card pools reserve for a card actually sitting in that zone — the exact
    // guarantee `would_be_played_on_card_responders` & co. buy by keying `ActiveAt::Hand`.
    // `Op::GrantEffect` is the one write site, so the scope is checked there.
    // (Revert the `live_in_battle_area` gate → the hand/security boxes install and this fails.)
    #[test]
    fn grant_effect_installs_only_battle_area_scoped_boxes() {
        let reg = crate::card_registry();
        // BT11-103 carries one box per relevant scope: [0] Hand, [1] Security, [2] Granted.
        let def = reg.get("BT11-103").expect("BT11-103 registered");
        let idx_of = |a: ActiveAt| {
            def.effects
                .iter()
                .position(|e| e.active_at == a)
                .unwrap_or_else(|| panic!("BT11-103 must keep a {a:?} box for this test"))
        };
        let (hand, security, granted) = (
            idx_of(ActiveAt::Hand),
            idx_of(ActiveAt::Security),
            idx_of(ActiveAt::Granted),
        );

        let mut g = Game::new();
        g.players[0].battle.push(Instance {
            iid: 7,
            stack: vec!["ST1-07".into()],
            links: vec![],
            suspended: false,
            played_this_turn: false,
            installed: vec![],
            buffs: vec![],
            entered_by_effect: false,
            digivolved_by_effect: false,
            entered_turn: 0,
        });
        let mut sim = Sim::new(&mut g, &reg, &[]);
        // The trailing pair is unresolvable (idx past the end): every scan already skips such an
        // entry, so it must not be written either — the gate's second, quieter effect.
        for (source, effect_idx) in [
            ("BT11-103", hand),
            ("BT11-103", security),
            ("BT11-103", granted),
            ("BT11-103", def.effects.len()),
        ] {
            sim.apply_op(
                crate::OpData::GrantEffect {
                    targets: vec![7],
                    source: source.into(),
                    effect_idx,
                    expires: crate::DurationData::Permanent,
                },
                None,
                0,
                1,
            )
            .expect("GrantEffect never pauses");
        }
        let got: Vec<usize> = (sim.game.players[0].battle[0].installed.iter())
            .map(|ins| ins.effect_idx)
            .collect();
        assert_eq!(
            got,
            vec![granted],
            "only the battle-area-scoped box installs; the hand/security and unresolvable \
             boxes are refused"
        );
    }
    static CHILD_GATE: PromptRef = PromptRef::new("Child", "子", "子", "子");
    static PARENT_GATE: PromptRef = PromptRef::new("Parent", "親", "父", "父");
    static INLINE_VICTIM: CardDef = CardDef {
        number: "T-464-INLINE-VICTIM",
        name: "Inline victim",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static INLINE_CHILD: CardDef = CardDef {
        number: "T-464-INLINE-CHILD",
        name: "Inline child",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let iid = ctx.self_iid.clone().unwrap();
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::Suspend { iid }],
                        |ctx, _| {
                            Ok(crate::OutcomeData::then_sequence(
                                vec![
                                    crate::OpData::Draw {
                                        player: ctx.controller,
                                        n: 2,
                                    },
                                    crate::OpData::ModifyDp {
                                        iid: ctx.game.test_reference(3),
                                        delta: -3000,
                                        duration: crate::DurationData::ThisTurn,
                                    },
                                ],
                                |ctx, _| {
                                    let yes = ctx.pick_yesno_prompt(&CHILD_GATE)?;
                                    Ok(crate::OutcomeData::Sequence(if yes {
                                        vec![crate::OpData::GainMemory {
                                            player: ctx.controller,
                                            delta: 1,
                                        }]
                                    } else {
                                        vec![]
                                    }))
                                },
                            ))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static INLINE_PARENT: CardDef = CardDef {
        number: "T-464-INLINE-PARENT",
        name: "Inline parent",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::ActivateEffectBox {
                            invocation: crate::EffectInvocationData::default(),
                            target_iid: _ctx.game.test_reference(2),
                            when: When::WhenDigivolving,
                            include_under: false,
                            only_bottom: false,
                            only_top_under: false,
                        }],
                        |ctx, _| {
                            let yes = ctx.pick_yesno_prompt(&PARENT_GATE)?;
                            Ok(crate::OutcomeData::Sequence(if yes {
                                vec![crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: 2,
                                }]
                            } else {
                                vec![]
                            }))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inline_op() -> Op {
        crate::OpData::ActivateEffectBox {
            invocation: crate::EffectInvocationData {
                ..crate::EffectInvocationData::default()
            },
            target_iid: 2,
            when: When::WhenDigivolving,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
        }
    }

    fn inline_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 10;
        for (iid, card) in [(1, INLINE_PARENT.number), (2, INLINE_CHILD.number)] {
            g.players[0].battle.push(Instance {
                iid,
                stack: vec![card.into()],
                links: vec![],
                suspended: false,
                played_this_turn: false,
                installed: vec![],
                buffs: vec![],
                entered_by_effect: false,
                digivolved_by_effect: false,
                entered_turn: 0,
            });
        }
        g.players[1]
            .battle
            .push(Instance::new(3, vec![INLINE_VICTIM.number.into()]));
        g.players[0].deck = vec![INLINE_CHILD.number.into(); 3];
        g
    }

    #[test]
    fn invoked_paid_then_finishes_before_parent_question_and_restores() {
        let reg = Registry::new(vec![&INLINE_PARENT, &INLINE_CHILD, &INLINE_VICTIM]);
        let mut e = Engine::new(inline_game(), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(CHILD_GATE.text())
        );
        assert_eq!(e.game().players[0].hand.len(), 2);
        assert!(e.game().players[0].battle[1].suspended);
        assert_eq!(crate::effective_dp(e.game(), &reg, 3), 0);
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 3));
        let before = serde_json::to_string(e.game()).unwrap();
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![99])),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_string(e.game()).unwrap(), before);
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(CHILD_GATE.text())
        );
        let saved = serde_json::to_string(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
        for engine in [&mut e, &mut restored] {
            assert_eq!(
                engine.answer_choice(Answer::Bool(false)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(PARENT_GATE.text())
            );
            assert_eq!(engine.game().players[0].hand.len(), 2);
            assert!(
                engine.game().players[1].battle.iter().any(|i| i.iid == 3),
                "no child-end rule check before parent finishes"
            );
            assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(engine.committed().memory, 3);
            assert!(
                !engine.committed().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3)
            );
            assert_eq!(engine.committed().players[0].hand.len(), 2);
            assert_eq!(
                engine
                    .committed()
                    .used_counts
                    .iter()
                    .find(|((_, card, index), _)| card == INLINE_CHILD.number && *index == 0)
                    .map(|(_, count)| count),
                Some(&1)
            );
        }
        assert_eq!(
            serde_json::to_string(e.committed()).unwrap(),
            serde_json::to_string(restored.committed()).unwrap()
        );
    }

    #[test]
    fn invoked_failed_paid_cost_does_not_stop_independent_parent() {
        let reg = Registry::new(vec![&INLINE_PARENT, &INLINE_CHILD, &INLINE_VICTIM]);
        let mut g = inline_game();
        g.players[0].battle[1].suspended = true;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(PARENT_GATE.text())
        );
        assert!(e.game().players[0].hand.is_empty());
        assert_eq!(
            e.game()
                .used_counts
                .iter()
                .find(|((_, card, index), _)| card == INLINE_CHILD.number && *index == 0)
                .map(|(_, count)| count),
            Some(&1)
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(e.committed().memory, 5);
        assert!(e.committed().players[0].hand.is_empty());
    }
    #[test]
    fn single_invocation_is_complete_without_settle_and_keeps_child_report_local() {
        let reg = Registry::new(vec![&INLINE_PARENT, &INLINE_CHILD, &INLINE_VICTIM]);
        let mut g = inline_game();
        let answers = [Answer::Bool(false)];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        let applied = sim
            .apply_sequence(vec![inline_op()], None, 0, 0)
            .expect("child answered");
        assert_eq!(
            sim.game.players[0].hand.len(),
            2,
            "invocation must finish inline"
        );
        assert!(sim.game.pending.is_empty(), "no deferred invocation row");
        assert!(applied.took_effect(0));
        assert_eq!(
            applied.count(0),
            1,
            "one invocation, not the child Draw of two cards"
        );
        assert_eq!(applied.deleted_count(), 0);
    }

    #[test]
    fn invoked_probe_stops_at_child_completion_without_rule_check() {
        let reg = Registry::new(vec![&INLINE_PARENT, &INLINE_CHILD, &INLINE_VICTIM]);
        let initial = inline_game();
        let mut actual = initial.clone();
        let mut live = Sim::new(&mut actual, &reg, &[]);
        assert!(live.apply_sequence(vec![inline_op()], None, 0, 0).is_err());
        let scope = live.asking_read_scope;
        assert!(scope.is_some());
        let answers = [Answer::Bool(false)];
        let mut draft = initial;
        let mut sim = Sim::new(&mut draft, &reg, &answers);
        let mut probe = ProbeRun::new(0, 0);
        probe.asking_read_scope = scope;
        sim.probe = Some(probe);
        let pause = sim
            .apply_sequence(vec![inline_op()], None, 0, 0)
            .unwrap_err();
        assert_eq!(pause.0.prompt.label.as_ref().unwrap().en, PROBE_EFFECT.en);
        assert_eq!(sim.game.players[0].hand.len(), 2);
        assert_eq!(crate::effective_dp(sim.game, &reg, 3), 0);
        assert!(sim.game.players[1].battle.iter().any(|i| i.iid == 3));
        assert_eq!(sim.game.memory, 3);
        assert!(sim.apply_frames.is_empty());
    }

    #[test]
    fn held_query_rechecks_public_board_grant_and_carrier_removal() {
        static HOST: CardDef = CardDef {
            number: "T-464-QUERY-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
            }],
            ..CardDef::EMPTY
        };
        static GRANTER: CardDef = CardDef {
            number: "T-464-QUERY-GRANTER",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Granted,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            granted_board_effects: &[BoardEffectGrant {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                side: GrantSide::Yours,
                recipient: |d| d.dp().raw().is_some_and(|dp| dp >= 4000),
                grant_effect_idx: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&HOST, &GRANTER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.players[0].battle = vec![
            Instance::new(1, vec![HOST.number.into()]),
            Instance::new(2, vec![GRANTER.number.into()]),
        ];
        g.players[0].deck = vec![HOST.number.into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        assert!(sim.reader().has_invocable_held_effect(1, When::Main));
        assert!(
            sim.activate_effect_box(
                1,
                crate::EffectInvocationData::default(),
                None,
                When::Main,
                false,
                false,
                false,
                0,
                0,
            )
            .unwrap()
        );
        assert_eq!(sim.game.players[0].hand.len(), 1);
        sim.apply_sequence(vec![crate::OpData::Delete { iid: 2 }], None, 0, 0)
            .unwrap();
        assert!(!sim.reader().has_invocable_held_effect(1, When::Main));
        assert!(
            !sim.activate_effect_box(
                1,
                crate::EffectInvocationData::default(),
                None,
                When::Main,
                false,
                false,
                false,
                0,
                0,
            )
            .unwrap()
        );
        assert_eq!(sim.game.players[0].hand.len(), 1);
    }

    #[test]
    fn borrowed_top_cause_keeps_actor_after_its_cost_removes_it() {
        static DONOR: CardDef = CardDef {
            number: "T-INVOKED-DONOR",
            name: "Invoked Donor",
            card_type: CardType::Digimon,
            effect_texts: &[EffectText {
                passive: &[],
                id: "borrowed-on-play",
                registrations: &[0],
                section: EffectSection::Main,
                heading: None,

                text: PromptText::new(
                    "Borrowed on-play body",
                    "借用する登場時効果",
                    "借用的登場時效果",
                    "借用的登场时效果",
                ),
            }],
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![if ctx.game.memory() == 3 {
                                crate::OpData::Delete {
                                    iid: ctx.self_iid.clone().unwrap(),
                                }
                            } else {
                                crate::OpData::Suspend {
                                    iid: ctx.self_iid.clone().unwrap(),
                                }
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(3),
                                }]))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static DONOR_DP: CardDef = CardDef {
            number: "T-INVOKED-DONOR-DP",
            name: "Invoked Donor DP",
            card_type: CardType::Digimon,
            effect_texts: &[EffectText {
                passive: &[],
                id: "borrowed-on-play",
                registrations: &[0],
                section: EffectSection::Main,
                heading: None,

                text: PromptText::new(
                    "Borrowed on-play body",
                    "借用する登場時効果",
                    "借用的登場時效果",
                    "借用的登场时效果",
                ),
            }],
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::paid_sequence(
                            vec![if ctx.game.memory() == 3 {
                                crate::OpData::Delete {
                                    iid: ctx.self_iid.clone().unwrap(),
                                }
                            } else {
                                crate::OpData::Suspend {
                                    iid: ctx.self_iid.clone().unwrap(),
                                }
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::ModifyDp {
                                        iid: ctx.game.test_reference(3),
                                        delta: -5000,
                                        duration: crate::DurationData::ThisTurn,
                                    },
                                ]))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static ACTOR: CardDef = CardDef {
            number: "T-INVOKED-ACTOR",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ActivateEffectBox {
                                target_iid: ctx.self_iid.clone().unwrap(),
                                when: When::OnPlay,
                                include_under: true,
                                only_bottom: true,
                                only_top_under: false,
                                invocation: crate::EffectInvocationData {
                                    as_this_effect: ctx.self_iid.clone(),

                                    ..crate::EffectInvocationData::default()
                                },
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static HELD_ACTOR: CardDef = CardDef {
            number: "T-HELD-ACTOR",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            effect_acquisitions: &[EffectAcquisition {
                turn: TurnScope::Unmarked,
                subset: EffectSubset::Upper,
                active_at: ActiveAt::Top,
                donors: EffectDonors::Names(AbsorbedNames::Contains(&["Invoked Donor"])),
            }],
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ActivateEffectBox {
                                target_iid: ctx.self_iid.clone().unwrap(),
                                when: When::OnPlay,
                                include_under: false,
                                only_bottom: false,
                                only_top_under: false,
                                invocation: crate::EffectInvocationData::default(),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static SAME_CARD: CardDef = CardDef {
            number: "T-SAME-INVOKER-DONOR",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            effect_texts: &[EffectText {
                passive: &[],
                id: "borrowed-on-play",
                registrations: &[1],
                section: EffectSection::Main,
                heading: None,

                text: PromptText::new(
                    "Borrowed on-play body",
                    "借用する登場時効果",
                    "借用的登場時效果",
                    "借用的登场时效果",
                ),
            }],
            effects: &[
                Effect::new(
                    When::Main,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: ACTOR.effects[0].definition().run,
                    },
                ),
                Effect::new(
                    When::OnPlay,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: DONOR.effects[0].definition().run,
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        static GUARDED: CardDef = CardDef {
            number: "T-INVOKED-GUARDED",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            effects: &[Effect::new(
                When::WouldBeDeleted,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if ctx.pick_yesno_prompt(&CHILD_GATE)? {
                            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![],
                                replace: crate::ReplaceData::PreventLeave,
                            }))
                        } else {
                            Ok(crate::OutcomeData::Nothing)
                        }
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &ACTOR,
            &HELD_ACTOR,
            &SAME_CARD,
            &DONOR,
            &DONOR_DP,
            &GUARDED,
        ]);
        for (actor, donor, keep_actor) in [&ACTOR, &HELD_ACTOR]
            .into_iter()
            .flat_map(|actor| {
                [&DONOR, &DONOR_DP]
                    .into_iter()
                    .map(move |donor| (actor, donor))
            })
            .chain(std::iter::once((&SAME_CARD, &SAME_CARD)))
            .flat_map(|(actor, donor)| {
                [false, true]
                    .into_iter()
                    .map(move |keep| (actor, donor, keep))
            })
        {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 2;
            game.memory = if keep_actor { 4 } else { 3 };
            game.next_iid = 4;
            game.players[0].battle.push(Instance::new(
                1,
                vec![donor.number.into(), actor.number.into()],
            ));
            game.players[1]
                .battle
                .push(Instance::new(3, vec![GUARDED.number.into()]));
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.game().players[0].battle.is_empty(), !keep_actor);
            let prompt = &engine.decision().unwrap().prompt;
            assert_eq!(prompt.cause.as_deref(), Some(actor.number));
            assert_eq!(
                prompt.cause_invoked_from.as_deref(),
                (actor.number != donor.number).then_some(donor.number)
            );
            assert_eq!(
                prompt.cause_effect_ref,
                Some(EffectRef {
                    card: donor.number.into(),
                    id: "borrowed-on-play".into(),
                })
            );
            assert_eq!(prompt.cause_owner, Some(0));
            assert_eq!(prompt.cause_timing, Some(EffectTiming::OnPlay));
            assert!(!prompt.cause_inherited && !prompt.cause_link && !prompt.cause_granted);
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
            assert_eq!(restored.decision().unwrap().prompt, *prompt);
            for e in [&mut engine, &mut restored] {
                assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
                assert!(e.committed().players[1].battle.is_empty());
            }
        }
    }

    #[test]
    fn held_boxes_follow_chosen_order_and_main_opt_keeps_inherited_origin() {
        static UNDER: CardDef = CardDef {
            number: "T-HELD-UNDER",
            effects: &[
                Effect::new(
                    When::OnPlay,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Inherited,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 1,
                            }]))
                        },
                    },
                ),
                Effect::new(
                    When::Main,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Inherited,
                        uses_per_turn: 1,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 1,
                            }]))
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        static TOP: CardDef = CardDef {
            number: "T-HELD-TOP",
            card_type: CardType::Digimon,
            dp: CardNumber::new(5000),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashDigivolutionAt {
                                iid: ctx.self_iid.clone().unwrap(),
                                stack_indices: vec![0]
                                    .into_iter()
                                    .map(|position| {
                                        crate::SelectedUnderCardData::test_selected(
                                            ctx.self_iid.clone().unwrap(),
                                            position,
                                        )
                                    })
                                    .collect(),
                                count: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&UNDER, &TOP]);
        let mut initial = Game::new();
        initial.players[0].battle.push(Instance::new(
            1,
            vec![UNDER.number.into(), TOP.number.into()],
        ));
        initial.players[0].deck = vec![TOP.number.into(); 2];
        let invoke = |when, all_boxes| crate::OpData::ActivateEffectBox {
            target_iid: 1,
            when,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
            invocation: crate::EffectInvocationData {
                all_boxes,
                ..crate::EffectInvocationData::default()
            },
        };
        assert!(
            crate::sim::Reader::new(&initial, &registry).has_invocable_held_effect(1, When::Main)
        );
        for choice in [0, 1] {
            let mut game = initial.clone();
            let answers = [Answer::Number(choice)];
            let mut sim = Sim::new(&mut game, &registry, &answers);
            assert!(
                sim.apply_sequence(vec![invoke(When::OnPlay, true)], None, 0, 0)
                    .unwrap()
                    .took_effect(0)
            );
            assert_eq!(sim.game.players[0].hand.len(), usize::from(choice == 0));
            assert_eq!(sim.game.players[0].trash, [UNDER.number]);
            assert!(sim.game.pending.is_empty());
        }
        let mut game = initial;
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert!(
            sim.apply_sequence(vec![invoke(When::Main, false)], None, 0, 0)
                .unwrap()
                .took_effect(0)
        );
        assert!(
            !sim.apply_sequence(vec![invoke(When::Main, false)], None, 0, 0)
                .unwrap()
                .took_effect(0)
        );
        assert!(!sim.reader().has_invocable_held_effect(1, When::Main));
        assert_eq!(sim.game.players[0].hand.len(), 1);
        assert_eq!(
            sim.game
                .used_counts
                .iter()
                .find(|((_, card, index), _)| card == UNDER.number && *index == 1)
                .map(|(_, count)| count),
            Some(&1)
        );
        assert!(sim.events.iter().any(|event| matches!(event,
            ClientEvent::EffectActivated { source, inherited_from: Some(from), invoked_from: None, .. }
            if source.card.as_deref() == Some(TOP.number) && from.card.as_deref() == Some(UNDER.number))));
    }
    #[test]
    fn invoked_attack_waits_for_parent_and_ordinary_would_questions() {
        static DONOR: CardDef = CardDef {
            number: "T-464-ATTACK-CHILD",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ForceAttack {
                                attacker: ctx.self_iid.clone().unwrap(),
                                end_of_turn: true,
                                suspend: true,
                                digimon_only: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static HOST: CardDef = CardDef {
            number: "T-464-ATTACK-PARENT",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            dp: CardNumber::new(12000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::ActivateEffectBox {
                                target_iid: _ctx.game.test_reference(1),
                                when: When::Main,
                                include_under: true,
                                only_bottom: true,
                                only_top_under: false,
                                invocation: crate::EffectInvocationData {
                                    as_this_effect: Some(_ctx.game.test_reference(1)),

                                    all_boxes: false,
                                    under_card: None,
                                    optional: false,
                                },
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::then_sequence(
                                    vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(2),
                                    }],
                                    |ctx, _| {
                                        let yes = ctx.pick_yesno_prompt(&PARENT_GATE)?;
                                        Ok(crate::OutcomeData::Sequence(if yes {
                                            vec![crate::OpData::GainMemory {
                                                player: 0,
                                                delta: 1,
                                            }]
                                        } else {
                                            vec![]
                                        }))
                                    },
                                ))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static GUARDED: CardDef = CardDef {
            number: "T-464-ATTACK-GUARDED",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WouldBeDeleted,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if ctx.pick_yesno_prompt(&CHILD_GATE)? {
                            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![],
                                replace: crate::ReplaceData::PreventLeave,
                            }))
                        } else {
                            Ok(crate::OutcomeData::Nothing)
                        }
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static OPTION: CardDef = CardDef {
            number: "T-464-ATTACK-OPTION",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: HOST.effects[0].definition().run,
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&HOST, &DONOR, &GUARDED, &INLINE_VICTIM, &OPTION]);
        for option in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 3;
            g.players[0].battle.push(Instance::new(
                1,
                vec![DONOR.number.into(), HOST.number.into()],
            ));
            g.players[1]
                .battle
                .push(Instance::new(2, vec![GUARDED.number.into()]));
            g.players[1].security = vec![INLINE_VICTIM.number.into(); 4];
            g.players[0].hand.push(OPTION.number.into());
            let mut engine = Engine::new(g, &reg);
            assert_eq!(
                engine.act(if option {
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    }
                } else {
                    Action::ActivateMain { iid: 1 }
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(CHILD_GATE.text())
            );
            assert_eq!(engine.game().players[1].security.len(), 4);
            assert!(engine.game().current_attack.is_some());
            assert_eq!(
                engine.answer_choice(Answer::Bool(false)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(PARENT_GATE.text())
            );
            assert_eq!(engine.game().players[1].security.len(), 4);
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
            let before = engine.decision().cloned();
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![99])),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.decision(), before.as_ref());
            for (e, yes) in [(&mut engine, false), (&mut restored, true)] {
                assert_eq!(e.answer_choice(Answer::Bool(yes)), StepResult::Idle);
                assert_eq!(e.committed().memory, if yes { 4 } else { 3 });
                assert_eq!(e.committed().players[1].security.len(), 3);
                assert!(e.committed().current_attack.is_none());
                assert_eq!(
                    e.events()
                        .iter()
                        .filter(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
                        .count(),
                    1
                );
            }
        }
    }

    #[test]
    fn jimmy_gains_after_main_attack_declaration_before_security() {
        let reg = Registry::new(
            ["BT22-092", "BT22-010", "ST1-03", "ST1-02"]
                .into_iter()
                .map(|id| crate::cards::card(id).unwrap())
                .collect(),
        );
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 6;
        game.next_iid = 3;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["ST1-03".into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["BT22-092".into()]));
        game.players[0].hand = vec!["BT22-010".into()];
        game.players[0].deck = vec!["ST1-02".into(); 6];
        game.players[1].security = vec!["ST1-03".into(); 3];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().memory, 3);
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().memory, 1);
        assert_eq!(engine.answer_choice(Answer::Number(1)), StepResult::Idle);
        let sequence: Vec<_> = engine
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::MemoryChanged { to } => Some(("memory", *to)),
                ClientEvent::AttackDeclared { .. } => Some(("attack", 1)),
                ClientEvent::SecurityChecked { .. } => Some(("check", 1)),
                _ => None,
            })
            .collect();
        assert_eq!(
            sequence,
            vec![
                ("memory", 3),
                ("memory", 1),
                ("attack", 1),
                ("memory", 2),
                ("check", 1)
            ]
        );
        assert!(engine.committed().players[0].battle[1].suspended);
    }

    #[test]
    fn gx_declares_blitz_before_nested_sistermon_on_play_draws() {
        let reg = Registry::new(
            [
                "BT10-112", "BT10-016", "BT6-082", "ST1-11", "ST1-12", "ST1-02", "ST1-03",
            ]
            .into_iter()
            .map(|id| crate::cards::card(id).unwrap())
            .collect(),
        );
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 4;
        game.next_iid = 3;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["ST1-11".into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["ST1-12".into()]));
        game.players[0].hand = vec!["BT10-112".into(), "BT10-016".into(), "BT6-082".into()];
        game.players[0].deck = vec!["ST1-02".into(); 6];
        game.players[1].deck = vec!["ST1-02".into(); 4];
        game.players[1].security = vec!["ST1-03".into(); 4];
        let mut engine = Engine::new(game, &reg);
        let mut step = engine.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        for _ in 0..20 {
            if step == StepResult::Idle {
                break;
            }
            assert_eq!(step, StepResult::AwaitDecision);
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { options, .. } => {
                    let desired = if options.iter().any(|c| c == "BT6-082") {
                        "BT6-082"
                    } else {
                        "BT10-016"
                    };
                    Answer::Indices(vec![
                        options
                            .iter()
                            .position(|c| c == desired)
                            .expect("desired card"),
                    ])
                }
                DecisionKind::ChooseMode { labels, .. } => Answer::Number(
                    labels
                        .iter()
                        .position(|label| label.en == "BT10-016" || label.en == "player")
                        .expect("desired mode") as i32,
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            step = engine.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        let events = engine.events();
        let played = events.iter().position(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some("BT6-082"))).expect("Sistermon played");
        let drew = events
            .iter()
            .enumerate()
            .find_map(|(index, event)| {
                (index > played && matches!(event, ClientEvent::Drew { player: 0, .. }))
                    .then_some(index)
            })
            .expect("Sistermon drew");
        let declared = events
            .iter()
            .position(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
            .expect("Blitz declared inside the original effect");
        assert!(
            played < declared && declared < drew,
            "Sistermon OnPlay follows Blitz declaration"
        );
    }

    #[test]
    fn jimmy_invokes_boltmons_flame_main_after_real_digivolution() {
        let reg = Registry::new(
            ["BT22-092", "BT22-078", "BT22-010", "ST1-09", "ST1-03"]
                .into_iter()
                .map(|id| crate::cards::card(id).unwrap())
                .collect(),
        );
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 10;
        game.next_iid = 3;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT22-010".into(), "ST1-09".into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["BT22-092".into()]));
        game.players[0].hand = vec!["BT22-078".into()];
        game.players[0].deck = vec!["ST1-03".into()];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision,
            "after Jimmy actually suspends, Boltmon must offer its held Meramon Main cost"
        );
        assert!(engine.game().players[0].battle[1].suspended);
        let prompt = &engine.decision().unwrap().prompt;
        assert_eq!(prompt.source.as_deref(), Some("BT22-078"));
        assert_eq!(prompt.invoked_from.as_deref(), Some("BT22-010"));
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(engine.committed().memory, 6);
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
        );
    }
    #[test]
    fn trait_absorbed_main_is_top_and_turn_scoped_and_shares_ordinary_opt() {
        static DONOR: CardDef = CardDef {
            number: "T-TRAIT-MAIN",
            card_type: CardType::Digimon,
            traits: &[crate::TypeTrait::FLAME],
            dp: CardNumber::new(4000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static ABSORBER: CardDef = CardDef {
            number: "T-TRAIT-ABSORBER",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            effect_acquisitions: &[EffectAcquisition {
                active_at: ActiveAt::Top,
                turn: TurnScope::YourTurn,
                donors: EffectDonors::Traits {
                    traits: &["火炎型"],
                    level: None,
                },
                subset: EffectSubset::Main,
            }],
            ..CardDef::EMPTY
        };
        static COVER: CardDef = CardDef {
            number: "T-TRAIT-COVER",
            card_type: CardType::Digimon,
            dp: CardNumber::new(7000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&DONOR, &ABSORBER, &COVER]);
        let mut initial = Game::new();
        initial.phase = Phase::Main;
        initial.turn_count = 2;
        initial.memory = 3;
        initial.players[0].battle.push(Instance::new(
            1,
            vec![DONOR.number.into(), ABSORBER.number.into()],
        ));
        initial.players[0].deck = vec![COVER.number.into(); 2];
        let invoke = || crate::OpData::ActivateEffectBox {
            target_iid: 1,
            when: When::Main,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
            invocation: crate::EffectInvocationData::default(),
        };
        for ordinary_first in [false, true] {
            let mut game = initial.clone();
            let mut sim = Sim::new(&mut game, &reg, &[]);
            if ordinary_first {
                sim.activate_main(1).unwrap();
            }
            let result = sim.apply_sequence(vec![invoke()], None, 0, 0).unwrap();
            assert_eq!(result.took_effect(0), !ordinary_first);
            if !ordinary_first {
                sim.activate_main(1).unwrap();
            }
            assert_eq!(sim.game.players[0].hand.len(), 1);
            assert_eq!(
                sim.game
                    .used_counts
                    .iter()
                    .find(|((_, card, index), _)| card == DONOR.number && *index == 0)
                    .map(|(_, count)| count),
                Some(&1)
            );
        }
        for (opponent_turn, buried) in [(true, false), (false, true)] {
            let mut game = initial.clone();
            if opponent_turn {
                game.turn = 1;
            }
            if buried {
                game.players[0].battle[0]
                    .stack_mut()
                    .push(COVER.number.into());
            }
            let mut sim = Sim::new(&mut game, &reg, &[]);
            assert!(
                !sim.apply_sequence(vec![invoke()], None, 0, 0)
                    .unwrap()
                    .took_effect(0)
            );
            assert!(sim.game.players[0].hand.is_empty());
        }
    }
}
