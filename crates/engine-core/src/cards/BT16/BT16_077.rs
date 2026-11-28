//! BT16-077 Dinobeemon（ディノビーモン） — Digimon / Purple,Red / Lv.5 / DP 8000 / play 8 / Ultimate / Free
//! Traits: Mutant
//! Digivolve: Purple,Red Lv.4: Cost 4.
//! [Special Digivolution Condition] [DNA Digivolution] Purple Lv.4 + red Lv.4: Cost 0 — digivolve
//!   unsuspended with the 2 specified Digimon stacked on top of each other.
//! [Effect]
//!   ＜Raid＞ ＜Partition (purple Lv.4 & red Lv.4)＞
//!   [When Digivolving] If DNA digivolving, you may play 1 level 5 or lower Digimon card with the
//!     [Free] trait from your trash without paying the cost. Then, 1 of your Digimon may gain
//!     ＜Rush＞ for the turn and attack a player.
//! [Inherited] ＜Partition (purple Lv.4 & red Lv.4)＞ (…replay both specified cards on a non-effect /
//!   non-battle leave.)
//! [Security] (none)
//! Q&A:
//!   Q2663: the "Then" part applies even without DNA digivolution.
//!   Q4288: a Digimon given ＜Rush＞ by this effect must attack if possible.
//!   Q4710: the "Then" part resolves before the played card's [On Play] effect.
//!
//! References: §15-8-3.

use crate::cards::prelude::*;

/// The ＜Partition＞ spec-set — shared by the printed top icon and the inherited
/// keyword grant (one source of truth for both boxes).
static SPECS: [PartitionSpec; 2] = [
    PartitionSpec {
        colors: &[Color::Purple],
        level: Some(4),
        name: None,
    },
    PartitionSpec {
        colors: &[Color::Red],
        level: Some(4),
        name: None,
    },
];

use crate::decision::prompt::catalog::bt16_077::PLAY_PICK;

use crate::decision::prompt::catalog::bt16_077::RUSH_PICK;

/// A trash Digimon with level ≤ 5 and the [Free] attribute OR trait (§4 gotcha: [Free] is canonically
/// an ATTRIBUTE; some text says "[Free] trait" — match either, so real [Free]-attribute cards count).
fn free_le5_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|lv| lv <= 5)
        && crate::card_query::catalog::bt16_077::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "If DNA digivolving, you may play 1 ≤Lv.5 [Free] Digimon from your trash for free."
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        let cands: Vec<usize> = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(free_le5_digimon))
            .map(|(i, _)| i)
            .collect();
        if !cands.is_empty() {
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect();
            if let Some(&pos) = ctx
                .for_play(
                    p,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                && let Some(&index) = cands.get(pos)
            {
                ops.push(Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Trash,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
        }
    }
    if ops.is_empty() {
        return rush_and_attack(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        rush_and_attack(ctx)
    }))
}

fn rush_and_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, 1 of your Digimon may gain ＜Rush＞ for the turn and attack a player." (Q2663: this part
    // runs even on a non-DNA digivolve. Q4288: once given, it must attack — the OptionalDigimonAttack
    // {Player} executor forces the chosen attacker's player attack.)
    let mine = ctx.all_digimons(Filter::your_digimon());
    if !mine.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(mine, 0, 1, &RUSH_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::GrantKeyword {
            targets: vec![attacker.clone()],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::OptionalDigimonAttack {
            attacker,
            scope: OptionalAttackScope::Player,
            end_of_turn: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT16-077",
    name: "ディノビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::Raid, Property::Partition { specs: &SPECS }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If DNA digivolving, you may play 1 level 5 or lower Digimon card with the [Free] trait from your trash without paying the cost. Then, 1 of your Digimon may gain ＜Rush＞ for the turn and attack a player.",
            "【進化時】ジョグレス進化していたなら、自分のトラッシュから、特徴に「フリー」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。その後、ターン終了まで、自分のデジモン1体は≪速攻≫を得て、そのデジモンでプレイヤーにアタックできる。",
            "【進化時】若進行合體進化，從我方廢卡區中，1張擁有「自由種」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。之後，在回合結束前，我方1隻數碼寶貝獲得《速攻》，並可使用該數碼寶貝攻擊玩家。",
            "【进化时】若进行了合步进化，则可以从我方的废弃区中，不支付费用登场1张拥有“自由”特征且等级不高于Lv.5的数码宝贝卡牌。此后，直到回合结束为止，我方的1只数码宝贝可以获得《速攻》效果，并用该数码宝贝攻击玩家。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    // [Inherited] ＜Partition＞ — the keyword grant onto the HOST (the same `SPECS` as the
    // printed icon), so the reaction still fires while this card is a digivolution card.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Partition { specs: &SPECS })],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A ≤Lv.5 [Free]-ATTRIBUTE Digimon in the trash (the §4 gotcha: matched by attribute, not trait).
    static TRASH_FREE: CardDef = CardDef {
        number: "T-TF",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_raid() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT16-077"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Raid),
            "printed ＜Raid＞"
        );
    }

    // DNA digivolve: play a ≤Lv.5 [Free]-attribute Digimon from trash, then give a Digimon ＜Rush＞ and
    // attack the player (the chosen Digimon must attack — Q4288).
    #[test]
    fn dna_digivolve_plays_free_from_trash_then_rush_attacks() {
        static SAFE: CardDef = CardDef {
            number: "T-SAFE",
            name: "SafeSecurity",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUR4, &RED4, &TRASH_FREE, &SAFE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P4"], false)); // purple Lv.4 source
        g.players[0].battle.push(inst(2, &["T-R4"], false)); // red Lv.4 source
        g.players[0].hand = vec!["BT16-077".into()];
        g.players[0].deck = vec!["T-P4".into(); 3];
        g.players[0].trash = vec!["T-TF".into()]; // a ≤Lv.5 [Free] Digimon to play
        g.players[1].security = vec![SAFE.number.into()]; // the newly played 4000-DP attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        let sec_before = 1usize;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play gate + rush gate
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Free] card
                DecisionKind::ChooseDigimon { options, .. } => {
                    let played = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.stack_top().map(String::as_str) == Some(TRASH_FREE.number))
                        .expect("the free play must finish before the Rush pick")
                        .iid;
                    assert!(options.contains(&played));
                    e.answer_choice(Answer::Iids(vec![played]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The [Free] Digimon entered the battle area from the trash.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TF")),
            "the ≤Lv.5 [Free] Digimon was played from the trash for free"
        );
        // The Rush attack on the player checked a security card (it succeeded).
        assert!(
            c.players[1].security.len() < sec_before,
            "the granted Rush attack hit the player"
        );
    }

    // ＜Partition＞ replay on a non-effect / non-battle leave.
    #[test]
    fn partition_replays_both_materials() {
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUR4, &RED4, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-P4", "T-R4", "BT16-077"], false));
        g.players[1].battle.push(inst(20, &["T-BNC"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().unwrap().kind.selection_kind() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(kind);
                    e.answer_choice(answer)
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Dinobeemon still left"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-P4".to_string()]),
            "purple material back"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-R4".to_string()]),
            "red material back"
        );
    }

    // box2 ＜Partition＞ (Inherited): fires the same way when Dinobeemon is buried under another card.
    #[test]
    fn partition_inherited_fires_when_buried() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static BOUNCER: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUR4, &RED4, &BOUNCER, &TOP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-P4", "T-R4", "BT16-077", "T-TOP"], false));
        g.players[1].battle.push(inst(20, &["T-BNC"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut partition_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseMaterials { optional: true, .. }
            ) {
                partition_gate_seen = true;
            }
            r = match e.decision().unwrap().kind.selection_kind() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(kind);
                    e.answer_choice(answer)
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            partition_gate_seen,
            "the ＜Partition＞ replay gate was offered while buried"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-P4".to_string()]),
            "purple material back"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-R4".to_string()]),
            "red material back"
        );
    }
    #[test]
    fn ordinary_digivolution_can_decline_or_attack_after_crossing_zero() {
        for attack in [false, true] {
            let reg = Registry::new(vec![&CARD, &PUR4]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 1;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &[PUR4.number], false));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![PUR4.number.into(); 2];
            g.players[1].security = vec![PUR4.number.into()];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut saw_rush = false;
            for _ in 0..12 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        if d.prompt.label.as_ref() == Some(&RUSH_PICK) =>
                    {
                        saw_rush = true;
                        assert_eq!(e.game().memory, -3);
                        e.answer_choice(Answer::Iids(if attack { vec![1] } else { vec![] }))
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert!(saw_rush);
            assert_eq!(
                e.committed().players[1].security.len(),
                usize::from(!attack)
            );
            assert_eq!(e.committed().players[0].battle[0].suspended, attack);
            assert_eq!(e.committed().memory, -3);
        }
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT16077A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT16077A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT16077B",
            name: "Partmon7B",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT16077F",
            name: "Partmon7F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT16077BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &[
                "PBT16077F",
                "PBT16077A1",
                "PBT16077A2",
                "PBT16077B",
                "BT16-077",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT16077BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PBT16077A1".to_string())
                    && options.contains(&"PBT16077A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT16077A1" || card.as_str() == "PBT16077A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT16077A2")
                        .unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PBT16077A1".to_string(), "PBT16077A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16077A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16077A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16077B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
