//! BT10-104 Immortal Ruler（不死身の王者） — Black/Purple Option, play cost 0, [Twilight].
//! Effect: While you have a [Nene Amano] in play, you may use this card without meeting its color
//!         requirements.
//!         [Main] Trash the top 3 cards of your deck. Then, you may play 1 [DarkKnightmon] from your
//!         trash for its play cost. If you play a Digimon card with DigiXros requirements by this
//!         effect, you may also place cards from your trash in digivolution cards for a DigiXros.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
use crate::card_query::catalog::bt10_104 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_104::PLAY_DK_PICK;
use crate::decision::prompt::catalog::bt10_104::XROS_GATE;

/// "a [Nene Amano] in play" — the controller controls a battle-area card named [Nene Amano].
fn nene_amano_card(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}
fn nene_in_play(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        nene_amano_card(d)
    })
}

/// "1 [DarkKnightmon]" — a Digimon named [DarkKnightmon] (alias-aware).
fn darkknightmon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_EXACT_DARKKNIGHTMON)
}

fn main_immortal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // 1. Trash the top 3 cards of the deck — then read what that left.
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck { player: p, n: 3 }],
        move |ctx, _applied| play_darkknightmon_from_trash(ctx, p),
    ))
}

/// "Then, you may play 1 [DarkKnightmon] from your trash for its play cost. If you play a Digimon
/// card with DigiXros requirements by this effect, you may also place cards from your trash in
/// digivolution cards for a DigiXros." Reads the live trash, so the candidates the player sees and
/// the indices the ops carry are the same list.
fn play_darkknightmon_from_trash(ctx: &Ctx, p: Pid) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let trash: Vec<CardId> = ctx.game.trash(p).to_vec();
    let dk_cands: Vec<(usize, CardId)> = trash
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|card| (darkknightmon)(&card))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !dk_cands.is_empty() {
        let opts: Vec<CardId> = dk_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&j) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_DK_PICK),
            )?
            .first()
            && let Some((trash_idx, dk_card)) = dk_cands.get(j).cloned()
        {
            // "If you play a Digimon card with DigiXros requirements by this effect, you may ALSO
            // place cards from your TRASH as DigiXros materials for a DigiXros." (M9a)
            let dk_def = ctx.registry.get(&dk_card);
            let is_xros = dk_def.is_some_and(|d| !d.digixros().is_empty());
            if is_xros && ctx.pick_yesno_prompt(&XROS_GATE)? {
                return Ok(Outcome::Sequence(vec![Op::DigiXrosFromTrash {
                    player: p,
                    trash_idx,
                    materials: Vec::new(),
                }]));
            }
            // Plain play-from-trash for its play cost (no DigiXros, or DigiXros declined).
            ops.push(Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index: trash_idx,
                payment: Payment::FULL, // "for its play cost"
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

fn security_add_self(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-104",
    name: "不死身の王者",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Purple],
    play_cost: CardNumber::new(0),
    traits: &[crate::TypeTrait::TWILIGHT],
    color_waiver: Some(nene_in_play),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash the top 3 cards of your deck. Then, you may play 1 [DarkKnightmon] from your trash for its play cost. If you play a Digimon card with DigiXros requirements by this effect, you may also place cards from your trash in digivolution cards for a DigiXros.",
                "【メイン】自分のデッキの上から3枚破棄する。その後、自分のトラッシュから、「ダークナイトモン」1枚をコストを支払って登場できる。この効果でデジクロス条件を持つデジモンカードを登場させるとき、トラッシュのカードもデジクロスで進化元に置ける。",
                "【主要】從我方卡組最上面廢除3張卡片。之後，從我方廢卡區中，1張「黑暗騎士獸」不需耗費消耗值即可登場。以此效果使持有數碼合體條件的數碼寶貝卡登場時，廢卡區的卡片也可以透過數碼合體放置在進化元。",
                "【主要】丢弃我方卡组最上方的3张卡牌。此后，可以从我方的废弃区中，支付费用登场1张“黑暗骑士兽”。当通过此效果登场拥有数码合体条件的数码宝贝卡牌时，废弃区中的卡牌也可以通过数码合体置于进化源中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_immortal(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NENE: CardDef = CardDef {
        number: "T-NENE",
        name: "天野ネネ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        ..CardDef::EMPTY
    };
    static DK: CardDef = CardDef {
        number: "T-DK",
        name: "ダークナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // §4-22 colour source for the Black/Purple Option: must carry BOTH colours, since
    // `color_requirement_met` needs every Option colour matched by a field card (without the
    // Nene Amano waiver).
    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // color_waiver: a [Nene Amano] in play waives the colour requirements.
    #[test]
    fn color_waiver_with_nene() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &NENE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-104".into()];
        g.players[0].battle.push(inst(1, "T-NENE"));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "[Nene Amano] in play waives the colour requirements"
        );
    }

    // [Main]: mill 3, then play a milled [DarkKnightmon] from the trash for its cost.
    #[test]
    fn main_mills_then_plays_darkknightmon_for_cost() {
        let reg = Registry::new(vec![&CARD, &NENE, &DK, &FILLER, &PUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-104".into()];
        g.players[0].battle.push(inst(1, "T-PUR")); // §4-22 colour source
        // deck top (tail) → milled: offset0 = DK, offset1 = FILL, offset2 = FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-DK".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DK")),
            "[DarkKnightmon] played from the trash"
        );
        // Paid the DK play cost (3) — option itself is cost 0.
        assert_eq!(
            mem_before - crate::memory_from(c, 0),
            3,
            "paid the [DarkKnightmon] play cost"
        );
        // Two milled FILLER cards remain in the trash.
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2
        );
    }

    // M9a: when the chosen [DarkKnightmon] is a DigiXros card, the player may DigiXros it from the
    // trash placing trash cards as materials → `Op::DigiXrosFromTrash`.
    #[test]
    fn main_digixros_darkknightmon_from_trash() {
        // A [DarkKnightmon] DigiXros card (1 [Twilight] slot, reduction 1), plus a matching material.
        static DK_XROS: CardDef = CardDef {
            number: "T-DKX",
            name: "ダークナイトモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    traits: &["トワイライト"],
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 1,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        static MAT: CardDef = CardDef {
            number: "T-MAT",
            name: "Matmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::TWILIGHT],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NENE, &DK_XROS, &MAT, &PUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-104".into()];
        g.players[0].battle.push(inst(1, "T-PUR")); // §4-22 colour
        // current trash: a [Twilight] material; deck top milled adds the DK xros card on top.
        g.players[0].trash = vec!["T-MAT".into()];
        g.players[0].deck = vec!["T-PUR".into(), "T-PUR".into(), "T-DKX".into()]; // top → T-DKX milled
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // yes to play DK, then yes to DigiXros, then pick the [Twilight] material.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. }
                | DecisionKind::ChooseMaterials { options, .. } => {
                    // first ChooseCards = which DarkKnightmon; later = which material.
                    let i = options.iter().position(|c| c == "T-MAT").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let dk = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DKX"))
            .expect("DarkKnightmon DigiXros'd from trash");
        assert!(
            dk.stack().contains(&"T-MAT".to_string()),
            "[Twilight] trash material placed under it"
        );
        // DigiXros cost = 7 − 1 reduction = 6 paid.
        assert_eq!(
            mem_before - crate::memory_from(c, 0),
            6,
            "reduced DigiXros cost paid"
        );
        // The DK card + the [Twilight] material both left the trash (the 2 milled T-PUR fillers
        // stay — they are not consumed by the DigiXros).
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|x| x == "T-DKX" || x == "T-MAT"),
            "the DK card + the material both left the trash"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-PUR").count(),
            2,
            "the 2 milled fillers remain in the trash"
        );
    }

    // [Main]: declining the play still mills 3.
    #[test]
    fn main_mills_even_when_play_declined() {
        let reg = Registry::new(vec![&CARD, &NENE, &DK, &FILLER, &PUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-104".into()];
        g.players[0].battle.push(inst(1, "T-PUR"));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-DK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The 3 deck cards were milled into the trash (the used Option card itself also lands in the
        // trash per §9-1-5, so the trash holds those 3 milled cards alongside it).
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x == "T-DK" || *x == "T-FILL")
                .count(),
            3,
            "3 milled"
        );
        assert!(c.players[0].deck.is_empty(), "the top 3 left the deck");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DK")),
            "no play"
        );
    }

    // [Security]: add this card to the owner's hand.
    #[test]
    fn security_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &PUR]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-PUR")); // p1 attacker
        g.players[0].security = vec!["BT10-104".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|x| x == "BT10-104"),
            "[Security] added the Option to hand"
        );
    }
    #[test]
    fn real_effect_xros_keeps_cause_source_and_materials_through_replay() {
        let registry = Registry::new(crate::cards::all_cards());
        for material_ids in [["BT7-058", "BT7-059"], ["BT10-061", "BT10-061"]] {
            for by_effect in [false, true] {
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.turn_count = 3;
                game.memory = 10;
                game.next_iid = 100;
                game.players[0].battle = vec![
                    inst(1, "BT25-077"),
                    Instance::new(2, vec!["EX1-060".into(), "BT4-087".into()]),
                ];
                // Cost > 5 isolates Bacchusmon's mandatory delete from DarkKnightmon's tail.
                game.players[1].battle = vec![inst(10, "ST1-10"), inst(11, "ST1-10")];
                let action = if by_effect {
                    game.players[0].hand = vec!["BT10-104".into()];
                    game.players[0].trash = material_ids.iter().map(|id| (*id).into()).collect();
                    game.players[0].deck =
                        vec!["ST1-03".into(), "ST1-03".into(), "BT10-066".into()];
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    }
                } else {
                    game.players[0].hand = vec![
                        "BT10-066".into(),
                        material_ids[0].into(),
                        material_ids[1].into(),
                    ];
                    Action::DigiXros {
                        player: 0,
                        hand_idx: 0,
                        materials: vec![
                            crate::XrosMaterialData::Hand(1),
                            crate::XrosMaterialData::Hand(2),
                        ],
                    }
                };
                let initial = crate::Continuation {
                    committed: game.clone(),
                    in_flight: Some(action.clone()),
                    answers: Vec::new(),
                    pregame: None,
                };
                let mut engine = Engine::new(game, &registry);
                let mut result = engine.act(action);
                let mut answers = Vec::new();
                let mut saw_receipt = false;
                let mut decision_steps = 0;
                while result == StepResult::AwaitDecision {
                    decision_steps += 1;
                    assert!(decision_steps <= 32, "decision loop did not advance");
                    assert!(answers.len() < 40, "decision loop: {:?}", engine.decision());
                    // Both self and observer contexts must retain the same facts at every pause.
                    let pending_effects: Vec<_> =
                        serde_json::to_value(engine.game()).unwrap()["pending"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .cloned()
                            .map(crate::state::test_pending_from_save)
                            .collect();
                    for pending in &pending_effects {
                        let receipt = match &pending.event {
                            crate::LiveEvent::Played { play } if play.card == "BT10-066" => {
                                Some(play.as_ref())
                            }
                            crate::LiveEvent::CardsPlayed { members } => {
                                members.iter().find(|p| p.card == "BT10-066")
                            }
                            _ => None,
                        };
                        if let Some(play) = receipt {
                            saw_receipt = true;
                            assert_eq!(play.by_effect, by_effect);
                            assert_eq!(
                                play.from_zone,
                                Some(if by_effect {
                                    PlayedFrom::Trash
                                } else {
                                    PlayedFrom::Hand
                                })
                            );
                            assert_eq!(play.material_count, Some(2));
                        }
                    }
                    let restored = Engine::restore(
                        serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap())
                            .unwrap(),
                        &registry,
                    );
                    assert_eq!(
                        serde_json::to_value(engine.game()).unwrap(),
                        serde_json::to_value(restored.game()).unwrap()
                    );
                    assert_eq!(
                        serde_json::to_value(engine.decision()).unwrap(),
                        serde_json::to_value(restored.decision()).unwrap()
                    );
                    engine = restored;
                    let decision = engine.decision().unwrap();
                    let answer = match decision.kind.selection_kind() {
                        DecisionKind::OrderCards {
                            constraints,
                            selected,
                            ..
                        } => {
                            let order = constraints.complete_order(selected, &[]).unwrap();
                            assert_eq!(order.len(), 2);
                            Answer::Indices(order)
                        }
                        DecisionKind::YesNo | DecisionKind::Confirm => {
                            Answer::Bool(decision.prompt.source.as_deref() == Some("BT10-104"))
                        }
                        DecisionKind::ChooseCards { options, .. }
                        | DecisionKind::ChooseMaterials { options, .. } => {
                            let materials: Vec<_> = options
                                .iter()
                                .enumerate()
                                .filter_map(|(i, c)| {
                                    material_ids.contains(&c.as_str()).then_some(i)
                                })
                                .collect();
                            Answer::Indices(if materials.is_empty() {
                                vec![0]
                            } else {
                                materials
                            })
                        }
                        DecisionKind::ChooseDigimon { options, .. } => {
                            Answer::Iids(vec![options[0]])
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            Answer::Number(options.len() as i32)
                        }
                        kind => panic!("unexpected decision: {kind:?}"),
                    };
                    answers.push(answer.clone());
                    result = engine.answer_choice(answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert!(saw_receipt);
                let played = engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 100)
                    .unwrap();
                assert_eq!(played.entered_by_effect, by_effect);
                assert_eq!(
                    played.stack(),
                    &[material_ids[1], material_ids[0], "BT10-066"]
                );
                assert_eq!(
                    crate::has_keyword(engine.committed(), &registry, 100, Property::Rush),
                    by_effect
                );
                assert_eq!(engine.committed().memory, if by_effect { 7 } else { 6 });
                assert_eq!(
                    engine.committed().players[1].battle.len(),
                    if by_effect { 1 } else { 2 }
                );
                assert_eq!(engine.events().iter().filter(|e| matches!(e, crate::ClientEvent::Played { card, .. } if card.iid == Some(100))).count(), 1);
                // The same complete answer tape, replayed without any intermediate restore.
                let replay = Engine::restore(crate::Continuation { answers, ..initial }, &registry);
                assert!(replay.decision().is_none());
                assert_eq!(
                    serde_json::to_value(engine.committed()).unwrap(),
                    serde_json::to_value(replay.committed()).unwrap()
                );
                assert_eq!(
                    serde_json::to_value(engine.events()).unwrap(),
                    serde_json::to_value(replay.events()).unwrap()
                );
            }
        }
    }
}
