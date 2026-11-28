use super::*;

/// A complete payment route selected in the same window as its alternative.
pub enum AlternativeCost {
    DeleteSelf,
    PlaceSelfUnder {
        destinations: fn(&Ctx) -> Vec<Iid>,
    },
    AddOwnSecurityTopToHand,
    TrashOwnTamerStored {
        count: StoredAlternativeCount,
    },
    TrashOwnSecurityTop,
    TrashHand {
        accept: fn(&Ctx, LiveCard<'_>) -> bool,
    },
    PlaceOwnHandFacedownUnder {
        destinations: fn(&Ctx) -> Vec<Iid>,
    },
    ReturnSelfDigivolutionToDeck {
        accept: fn(LiveCard<'_>) -> bool,
    },
    ReturnOwnTrashToDeck {
        accept: fn(LiveCard<'_>) -> bool,
    },
    FieldToSecurity {
        candidates: fn(&Ctx) -> Vec<Iid>,
        top: bool,
        face_up: bool,
    },
}

impl AlternativeCost {
    pub(super) fn part(&self, prompt: &'static PromptRef) -> CostPart {
        match self {
            Self::DeleteSelf => CostPart::DeleteSelf,
            Self::PlaceSelfUnder { destinations } => CostPart::PlaceFieldUnderField {
                source: CostPlacementHost::This,
                destination: CostPlacementHost::Field {
                    candidates: *destinations,
                    prompt,
                    auto_single: false,
                },
            },
            Self::AddOwnSecurityTopToHand => CostPart::AddOwnSecurityTopToHand,
            Self::TrashOwnTamerStored { count } => CostPart::TrashOwnTamerStored {
                count: count.amount(),
            },
            Self::TrashOwnSecurityTop => CostPart::TrashSecurityTop {
                opponent: false,
                count: 1,
            },
            Self::TrashHand { accept } => CostPart::TrashHand {
                accept: *accept,
                count: CostCardCount::Exact(1),
                auto_single: false,
                prompt,
            },
            Self::PlaceOwnHandFacedownUnder { destinations } => {
                CostPart::PlaceOwnHandFacedownUnder {
                    host: CostPlacementHost::Field {
                        candidates: *destinations,
                        prompt,
                        auto_single: false,
                    },
                    prompt,
                }
            }
            Self::ReturnSelfDigivolutionToDeck { accept } => CostPart::ReturnDigivolutionToDeck {
                host: CostPlacementHost::This,
                accept: *accept,
                count: CostCardCount::Exact(1),
                distinct_names: false,
                auto_all: false,
                prompt,
            },
            Self::ReturnOwnTrashToDeck { accept } => CostPart::ReturnTrashToDeck {
                opponent: false,
                accept: *accept,
                count: CostCardCount::Exact(1),
                auto_all: false,
                prompt,
                position: CostPlacementPosition::Bottom,
            },
            Self::FieldToSecurity {
                candidates,
                top,
                face_up,
            } => CostPart::FieldToSecurity {
                host: CostPlacementHost::Field {
                    candidates: *candidates,
                    prompt,
                    auto_single: false,
                },
                top: *top,
                face_up: *face_up,
            },
        }
    }

    fn single_choices(
        &self,
        ctx: &Ctx,
        prompt: &'static PromptRef,
    ) -> Vec<(CardId, CardZone, Option<PickLocation>, Op)> {
        let part = self.part(prompt);
        if !part.available(ctx) {
            return Vec::new();
        }
        let field = |iid: &Iid, op| {
            ctx.iid_top_card(iid).map(|card| {
                (
                    card,
                    CardZone::Battle,
                    Some(PickLocation {
                        iid: iid.clone(),
                        position: None,
                    }),
                    op,
                )
            })
        };
        match self {
            Self::DeleteSelf => ctx
                .self_iid
                .clone()
                .and_then(|iid| field(&iid, Op::Delete { iid: iid.clone() }))
                .into_iter()
                .collect(),
            Self::PlaceSelfUnder { destinations } => {
                let Some(source) = ctx.self_iid.clone() else {
                    return Vec::new();
                };
                destinations(ctx)
                    .into_iter()
                    .filter(|host| host != &source && CostPart::affected(ctx, host))
                    .filter_map(|host| {
                        field(
                            &host,
                            Op::PlaceUnderAsDigivolution {
                                source: source.clone(),
                                host: host.clone(),
                            },
                        )
                    })
                    .collect()
            }
            Self::AddOwnSecurityTopToHand => ctx
                .game
                .security_len(ctx.controller)
                .checked_sub(1)
                .map(|index| {
                    (
                        crate::decision::HIDDEN_OPTION.to_owned(),
                        CardZone::Security,
                        None,
                        Op::MoveToHand {
                            player: ctx.controller,
                            zone: CardZone::Security,
                            indices: vec![index],
                        },
                    )
                })
                .into_iter()
                .collect(),
            Self::TrashOwnTamerStored { .. } | Self::PlaceOwnHandFacedownUnder { .. } => Vec::new(),
            Self::TrashOwnSecurityTop => ctx
                .game
                .security_len(ctx.controller)
                .checked_sub(1)
                .map(|_| {
                    (
                        crate::decision::HIDDEN_OPTION.to_owned(),
                        CardZone::Security,
                        None,
                        Op::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    )
                })
                .into_iter()
                .collect(),
            Self::TrashHand { accept } => ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, card)| ctx.registry.get(card).is_some_and(|d| accept(ctx, d)))
                .map(|(index, card)| {
                    (
                        card.clone(),
                        CardZone::Hand,
                        None,
                        Op::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![index],
                        },
                    )
                })
                .collect(),
            Self::ReturnSelfDigivolutionToDeck { accept } => {
                let Some(host) = ctx.self_iid.clone() else {
                    return Vec::new();
                };
                let Some(inst) = ctx.game.instance(&host) else {
                    return Vec::new();
                };
                inst.under_cards(ctx.registry.raw())
                    .filter(|(_, card)| accept(*card))
                    .filter_map(|(position, card)| {
                        let selected = ctx.selected_under(&host, position)?;
                        Some((
                            card.definition().number.to_owned(),
                            CardZone::Under,
                            Some(PickLocation {
                                iid: host.clone(),
                                position: Some(position),
                            }),
                            Op::ReturnDigivolutionCardsToDeckBottom {
                                order: PlacementOrder::Choose,
                                host: host.clone(),
                                cards: UnderCardSet::Chosen(vec![selected]),
                            },
                        ))
                    })
                    .collect()
            }
            Self::ReturnOwnTrashToDeck { accept } => ctx
                .game
                .trash(ctx.controller)
                .iter()
                .enumerate()
                .filter(|(_, card)| ctx.registry.get(card).is_some_and(accept))
                .map(|(index, card)| {
                    (
                        card.clone(),
                        CardZone::Trash,
                        None,
                        Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
                            order: PlacementOrder::Choose,
                            selections: vec![(ctx.controller, vec![index])],
                            bottom: true,
                        }),
                    )
                })
                .collect(),
            Self::FieldToSecurity { top, face_up, .. } => part
                .candidates(ctx)
                .into_iter()
                .filter_map(|iid| {
                    field(
                        &iid,
                        Op::FieldToSecurity {
                            iid: iid.clone(),
                            top: *top,
                            face_up: *face_up,
                        },
                    )
                })
                .collect(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum StoredAlternativeCount {
    One,
    Two,
}
impl StoredAlternativeCount {
    const fn amount(self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
        }
    }
}

pub(super) struct AlternativeChoices {
    pub tiles: Vec<(CardId, CardZone, Option<PickLocation>)>,
    pub selections: Vec<(Vec<usize>, Vec<Op>)>,
}

impl AlternativeCost {
    pub(super) fn choices(&self, ctx: &Ctx, prompt: &'static PromptRef) -> AlternativeChoices {
        let mut result = AlternativeChoices {
            tiles: Vec::new(),
            selections: Vec::new(),
        };
        if !self.part(prompt).available(ctx) {
            return result;
        }
        match self {
            Self::TrashOwnTamerStored { count } => {
                let mut hosts = Vec::new();
                for (host, _) in CostPart::stored_tamers(ctx) {
                    let Some(key) = ctx.instance_key(&host) else {
                        continue;
                    };
                    let Some(inst) = crate::state::field_instance(ctx.reference_game(), key) else {
                        continue;
                    };
                    let start = result.tiles.len();
                    for (position, slot) in inst
                        .stack
                        .iter()
                        .take(inst.under_len())
                        .enumerate()
                        .filter(|(_, slot)| slot.face_down)
                        .take(usize::from(count.amount()))
                    {
                        result.tiles.push((
                            slot.card.number().clone(),
                            CardZone::UnderTamer,
                            Some(PickLocation {
                                iid: host.clone(),
                                position: Some(position),
                            }),
                        ));
                    }
                    hosts.push((host, start..result.tiles.len()));
                }
                let mut partial = vec![(Vec::new(), Vec::new())];
                for (host, range) in hosts {
                    let mut next = Vec::new();
                    for (indices, ops) in partial {
                        for amount in
                            0..=range.len().min(usize::from(count.amount()) - indices.len())
                        {
                            let mut chosen = indices.clone();
                            chosen.extend(range.clone().take(amount));
                            let mut payment = ops.clone();
                            payment.extend((0..amount).map(|_| {
                                Op::TrashUnderTamerFacedownBottom {
                                    tamer: host.clone(),
                                }
                            }));
                            next.push((chosen, payment));
                        }
                    }
                    partial = next;
                }
                result.selections = partial
                    .into_iter()
                    .filter(|(indices, _)| indices.len() == usize::from(count.amount()))
                    .collect();
            }
            Self::PlaceOwnHandFacedownUnder { destinations } => {
                let hands: Vec<_> = ctx.game.own_hand().iter().enumerate().collect();
                for (_, card) in &hands {
                    result.tiles.push(((*card).clone(), CardZone::Hand, None));
                }
                for host in destinations(ctx)
                    .into_iter()
                    .filter(|host| CostPart::affected(ctx, host))
                {
                    let Some(card) = ctx.iid_top_card(&host) else {
                        continue;
                    };
                    let tile = result.tiles.len();
                    result.tiles.push((
                        card,
                        CardZone::Battle,
                        Some(PickLocation {
                            iid: host.clone(),
                            position: None,
                        }),
                    ));
                    for (i, (index, _)) in hands.iter().enumerate() {
                        result.selections.push((
                            vec![i, tile],
                            vec![Op::PlaceFacedownAsDigivolution {
                                player: ctx.controller,
                                host: host.clone(),
                                source: FacedownSource::Hand { index: *index },
                            }],
                        ));
                    }
                }
            }
            _ => {
                for (card, zone, location, op) in self.single_choices(ctx, prompt) {
                    let index = result.tiles.len();
                    result.tiles.push((card, zone, location));
                    result.selections.push((vec![index], vec![op]));
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod field_security_tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};

    static PICK: PromptRef = PromptRef::new(
        "Choose another Digimon or Tamer and the top or bottom of its owner's security",
        "他のデジモンかテイマーと持ち主のセキュリティの上か下を選ぶ",
        "選擇其他數碼寶貝或馴獸師，及其擁有者安全區的上面或下面",
        "选择其他数码宝贝或驯兽师，及其拥有者安防区的最上方或最下方",
    );
    static TOP: PromptRef = PromptRef::new(
        "Place at the top of its owner's security",
        "持ち主のセキュリティの上に置く",
        "置於其擁有者安全區上面",
        "放置在其拥有者安防区最上方",
    );
    static BOTTOM: PromptRef = PromptRef::new(
        "Place at the bottom of its owner's security",
        "持ち主のセキュリティの下に置く",
        "置於其擁有者安全區下面",
        "放置在其拥有者安防区最下方",
    );

    fn others(ctx: &Ctx) -> Vec<Iid> {
        [ctx.controller, 1 - ctx.controller]
            .into_iter()
            .flat_map(|owner| ctx.game.battle(owner).chain(ctx.game.breeding(owner)))
            .map(|instance| instance.iid())
            .filter(|iid| Some(iid) != ctx.self_iid.as_ref())
            .collect()
    }

    static BENEFIT: EffectStage = EffectStage::Process(|ctx, stage| {
        let paid = stage
            .paid()
            .expect("only actual payment reaches the benefit");
        assert!(paid.applied().took_effect(0));
        assert_eq!(paid.applied().count(0), 1);
        assert!(paid.field_target(0).is_some());
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    });
    const fn payment(face_up: bool) -> EffectStage {
        EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&PICK),
            payment: CostPlan::Either {
                first: (
                    &TOP,
                    AlternativeCost::FieldToSecurity {
                        candidates: others,
                        top: true,
                        face_up,
                    },
                ),
                second: (
                    &BOTTOM,
                    AlternativeCost::FieldToSecurity {
                        candidates: others,
                        top: false,
                        face_up,
                    },
                ),
                prompt: &PICK,
            },
            benefit: &BENEFIT,
        })
    }
    static PAYMENT: EffectStage = payment(false);
    static FACE_UP_PAYMENT: EffectStage = payment(true);
    const fn body(number: &'static str, kind: CardType) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: kind,
            colors: &[Color::White],
            ..CardDef::EMPTY
        }
    }
    const fn main_effect(stages: &'static EffectStage) -> Effect {
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages,
            },
        )
    }
    static DRIVER: CardDef = CardDef {
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[main_effect(&PAYMENT)],
        ..body("T-FIELD-SECURITY", CardType::Digimon)
    };
    static FACE_UP_DRIVER: CardDef = CardDef {
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[main_effect(&FACE_UP_PAYMENT)],
        ..body("T-FIELD-SECURITY-UP", CardType::Digimon)
    };
    static DIGIMON: CardDef = CardDef {
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..body("T-FIELD-SECURITY-DIGIMON", CardType::Digimon)
    };
    static TAMER: CardDef = body("T-FIELD-SECURITY-TAMER", CardType::Tamer);
    static OPTION: CardDef = body("T-FIELD-SECURITY-OPTION", CardType::Option);
    static UNDER: CardDef = CardDef {
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        ..body("T-FIELD-SECURITY-UNDER", CardType::Digimon)
    };
    static LINK: CardDef = body("T-FIELD-SECURITY-LINK", CardType::Digimon);
    static PROTECTED: CardDef = CardDef {
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WouldLeave,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(Outcome::Prevent(PendingReplacement {
                        cost_sequence: vec![],
                        replace: Replace::PreventLeave,
                    }))
                },
            },
        )],
        ..body("T-FIELD-SECURITY-PROTECTED", CardType::Digimon)
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &DRIVER,
            &FACE_UP_DRIVER,
            &DIGIMON,
            &TAMER,
            &OPTION,
            &UNDER,
            &LINK,
            &PROTECTED,
        ])
    }
    fn instance(iid: u32, card: &CardDef) -> Instance {
        let mut instance = Instance::new(iid, vec![UNDER.number.into(), card.number.into()]);
        if card.card_type == CardType::Digimon {
            instance = instance.with_links(vec![LINK.number.into()]);
        } else if card.card_type == CardType::Tamer {
            instance.set_stored_facedown(vec![UNDER.number.into()]);
        }
        instance
    }
    fn board(controller: usize, face_up: bool) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn = controller;
        game.turn_count = 4;
        game.memory = if controller == 0 { 5 } else { -5 };
        game.next_iid = 50;
        for side in &mut game.players {
            side.deck = vec![UNDER.number.into(); 4];
            side.security = vec![
                SecCard::down(UNDER.number.into()),
                SecCard::down(LINK.number.into()),
            ];
        }
        let source = if face_up { &FACE_UP_DRIVER } else { &DRIVER };
        game.players[controller].battle = vec![
            Instance::new(1, vec![source.number.into()]),
            instance(2, &DIGIMON),
            instance(3, &TAMER),
        ];
        game.players[1 - controller].battle = vec![instance(10, &DIGIMON), instance(11, &TAMER)];
        game
    }
    fn start<'r>(engine: &mut Engine<'r>, registry: &'r Registry) -> StepResult {
        input(engine, registry, Ok(Action::ActivateMain { iid: 1 }))
    }
    fn assert_unavailable<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        assert!(
            !crate::legal_actions(engine.game(), registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid: 1 })
        );
        assert!(engine.decision().is_none());
        assert_eq!(input(engine, registry, Ok(Action::Pass)), StepResult::Idle);
        assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(DRIVER.number))));
    }
    fn selection(engine: &Engine<'_>, iid: u32, top: bool) -> Answer {
        let decision = engine.decision().expect("one complete cost choice");
        let DecisionKind::ChooseGrouped {
            options,
            groups,
            locations,
            zones,
            combos,
            headings_always,
            ..
        } = decision.kind.selection_kind()
        else {
            panic!("grouped card and direction choice");
        };
        assert!(*headings_always);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].label, GroupLabel::Text(TOP.text().clone()));
        assert_eq!(groups[1].label, GroupLabel::Text(BOTTOM.text().clone()));
        assert_eq!(options.len(), locations.len());
        assert_eq!(zones, &vec![CardZone::Battle; options.len()]);
        assert!(combos.iter().all(|choice| choice.len() == 1));
        let group = &groups[usize::from(!top)];
        let selected = group
            .eligible
            .iter()
            .copied()
            .find(|index| {
                locations[*index]
                    .as_ref()
                    .is_some_and(|location| location.iid == iid)
            })
            .expect("selected field card in the chosen direction");
        assert_eq!(locations[selected].as_ref().unwrap().position, None);
        assert!(combos.contains(&vec![selected]));
        Answer::Indices(vec![selected])
    }

    #[test]
    fn either_selects_one_card_and_direction_for_both_owners_and_card_types() {
        let registry = registry();
        for controller in [0, 1] {
            for iid in [2, 3, 10, 11] {
                for top in [false, true] {
                    for face_up in [false, true] {
                        let owner = if iid < 10 { controller } else { 1 - controller };
                        let mut engine = Engine::new(board(controller, face_up), &registry);
                        assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
                        let decision = engine.decision().unwrap();
                        assert_eq!(decision.chooser, controller);
                        assert_eq!(decision.prompt.source_iid, Some(1));
                        assert_eq!(
                            decision.prompt.source.as_deref(),
                            Some(if face_up {
                                FACE_UP_DRIVER.number
                            } else {
                                DRIVER.number
                            })
                        );
                        assert_eq!(decision.prompt.processing_label.as_ref(), Some(PICK.text()));
                        let target = engine.game().players[owner]
                            .battle
                            .iter()
                            .find(|i| i.iid == iid)
                            .unwrap();
                        let top_cid = target.stack.last().unwrap().card.identity.cid;
                        let under_cid = target.stack.first().unwrap().card.identity.cid;
                        let link_cid = target.links.first().map(|card| card.identity.cid);
                        let answer_value = selection(&engine, iid, top);
                        assert_eq!(
                            answer(&mut engine, &registry, answer_value),
                            StepResult::Idle,
                            "selection executes the complete payment without another card/direction question"
                        );
                        let game = engine.committed();
                        assert!(game.players[owner].battle.iter().all(|i| i.iid != iid));
                        let placed = &game.players[owner].security[if top { 2 } else { 0 }];
                        assert_eq!(placed.card.identity.cid, top_cid);
                        assert_eq!(placed.faceup, face_up);
                        assert_eq!(game.players[owner].security.len(), 3);
                        assert_eq!(game.players[1 - owner].security.len(), 2);
                        assert!(
                            game.players[owner]
                                .trash
                                .iter()
                                .any(|card| card.identity.cid == under_cid)
                        );
                        if let Some(cid) = link_cid {
                            assert!(
                                game.players[owner]
                                    .trash
                                    .iter()
                                    .any(|card| card.identity.cid == cid)
                            );
                        }
                        assert_eq!(game.players[controller].deck.len(), 3);
                        assert_eq!(game.players[controller].hand.len(), 1);
                        assert_eq!(game.memory, if controller == 0 { 5 } else { -5 });
                        assert!(!engine.events().iter().any(|event| matches!(
                            event,
                            ClientEvent::ProcessingConditionUnmet { .. }
                        )));
                    }
                }
            }
        }
    }

    #[test]
    fn raw_candidates_are_filtered_and_the_caller_excludes_the_source() {
        let registry = registry();
        for controller in [0, 1] {
            let mut game = board(controller, false);
            game.players[controller].breeding = vec![instance(6, &DIGIMON)];
            game.players[1 - controller].breeding = vec![instance(12, &DIGIMON)];
            game.players[controller]
                .battle
                .push(Instance::new(7, vec![OPTION.number.into()]).with_effect_placement());
            for (iid, immunity) in [
                (4, Immunity::ReturnByEffects),
                (5, Immunity::NonDeletionLeave),
            ] {
                let mut target = instance(iid, &DIGIMON);
                target.buffs.push(Buff::rule(
                    BuffKind::Immune(immunity),
                    crate::DurationData::Permanent,
                ));
                game.players[controller].battle.push(target);
            }
            game.players[1 - controller].battle[0]
                .buffs
                .push(Buff::rule(
                    BuffKind::Immune(Immunity::OpponentAllEffects),
                    crate::DurationData::Permanent,
                ));
            let mut engine = Engine::new(game, &registry);
            assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
            let DecisionKind::ChooseGrouped { locations, .. } =
                engine.decision().unwrap().kind.selection_kind()
            else {
                panic!("grouped payment")
            };
            assert_eq!(
                locations
                    .iter()
                    .map(|location| location.as_ref().unwrap().iid)
                    .collect::<Vec<_>>(),
                [2, 3, 11, 2, 3, 11]
            );
            let selected = selection(&engine, 11, false);
            assert_eq!(answer(&mut engine, &registry, selected), StepResult::Idle);
            assert_eq!(engine.committed().players[controller].battle.len(), 6);
            assert_eq!(engine.committed().players[controller].breeding.len(), 1);
            assert_eq!(engine.committed().players[1 - controller].breeding.len(), 1);
        }
    }

    #[test]
    fn known_unpayable_candidates_offer_no_cost_or_benefit() {
        let registry = registry();
        for controller in [0, 1] {
            for immunity in [
                Immunity::ReturnByEffects,
                Immunity::NonDeletionLeave,
                Immunity::OpponentAllEffects,
            ] {
                let mut game = board(controller, false);
                game.players[controller].battle.truncate(1);
                game.players[1 - controller].battle.truncate(1);
                game.players[1 - controller].battle[0]
                    .buffs
                    .push(Buff::rule(
                        BuffKind::Immune(immunity),
                        crate::DurationData::Permanent,
                    ));
                let mut engine = Engine::new(game, &registry);
                assert_unavailable(&mut engine, &registry);
                assert_eq!(engine.committed().players[controller].deck.len(), 4);
                assert_eq!(engine.committed().players[1 - controller].battle.len(), 1);
                assert_eq!(engine.committed().players[1 - controller].security.len(), 2);
            }
        }
    }

    #[test]
    fn decline_and_no_legal_field_card_preserve_the_payment_and_benefit() {
        let registry = registry();
        for controller in [0, 1] {
            let mut engine = Engine::new(board(controller, false), &registry);
            assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
            assert_eq!(
                answer(&mut engine, &registry, Answer::Optional(None)),
                StepResult::Idle
            );
            assert_eq!(engine.committed().players[controller].deck.len(), 4);
            assert_eq!(engine.committed().players[controller].battle.len(), 3);
            assert_eq!(engine.committed().players[1 - controller].battle.len(), 2);
            for side in &engine.committed().players {
                assert_eq!(side.security.len(), 2);
                assert!(side.trash.is_empty());
            }
            let mut game = board(controller, false);
            game.players[controller].battle.truncate(1);
            game.players[1 - controller].battle.clear();
            game.players[controller].breeding = vec![instance(6, &DIGIMON)];
            game.players[controller]
                .battle
                .push(Instance::new(7, vec![OPTION.number.into()]).with_effect_placement());
            let mut engine = Engine::new(game, &registry);
            assert_unavailable(&mut engine, &registry);
            assert_eq!(engine.committed().players[controller].deck.len(), 4);
            assert_eq!(engine.committed().players[controller].battle.len(), 2);
        }
    }

    #[test]
    fn would_leave_prevention_fails_the_actual_fee_and_withholds_the_benefit() {
        let registry = registry();
        for controller in [0, 1] {
            for owner in [controller, 1 - controller] {
                for top in [false, true] {
                    let mut game = board(controller, false);
                    game.players[controller].battle.truncate(1);
                    game.players[1 - controller].battle.clear();
                    game.players[owner].battle.push(instance(2, &PROTECTED));
                    let mut engine = Engine::new(game, &registry);
                    assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
                    let selected = selection(&engine, 2, top);
                    assert_eq!(answer(&mut engine, &registry, selected), StepResult::Idle);
                    let game = engine.committed();
                    assert!(
                        game.players[owner]
                            .battle
                            .iter()
                            .any(|i| i.iid == 2 && i.stack.len() == 2 && i.links.len() == 1)
                    );
                    assert_eq!(game.players[owner].security.len(), 2);
                    assert!(game.players[owner].trash.is_empty());
                    assert_eq!(game.players[controller].deck.len(), 4);
                    assert!(game.players[controller].hand.is_empty());
                    assert!(engine.events().iter().any(|event| matches!(
                        event,
                        ClientEvent::ProcessingConditionUnmet { .. }
                    )));
                    assert!(
                        engine
                            .refusals()
                            .iter()
                            .any(|refusal| refusal.reason == FailReason::Prevented)
                    );
                }
            }
        }
    }

    #[test]
    fn security_add_lock_follows_the_payer_even_when_the_owner_is_the_other_player() {
        let registry = registry();
        for controller in [0, 1] {
            for owner in [controller, 1 - controller] {
                for locked in [None, Some(controller), Some(1 - controller)] {
                    let mut game = board(controller, false);
                    game.no_effect_security_adds_for = locked;
                    game.players[controller].battle.truncate(1);
                    game.players[1 - controller].battle.clear();
                    game.players[owner].battle.push(instance(2, &TAMER));
                    let mut engine = Engine::new(game, &registry);
                    if locked == Some(controller) {
                        assert_unavailable(&mut engine, &registry);
                        assert!(
                            engine.committed().players[owner]
                                .battle
                                .iter()
                                .any(|i| i.iid == 2)
                        );
                        assert_eq!(engine.committed().players[owner].security.len(), 2);
                        assert_eq!(engine.committed().players[controller].deck.len(), 4);
                    } else {
                        assert_eq!(start(&mut engine, &registry), StepResult::AwaitDecision);
                        let selected = selection(&engine, 2, false);
                        assert_eq!(answer(&mut engine, &registry, selected), StepResult::Idle);
                        assert_eq!(engine.committed().players[owner].security.len(), 3);
                        assert_eq!(engine.committed().players[controller].deck.len(), 3);
                    }
                }
            }
        }
    }
}
