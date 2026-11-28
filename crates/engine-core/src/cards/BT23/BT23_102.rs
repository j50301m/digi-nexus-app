//! BT23-102 Mastemon（マスティモン） — Digimon / Yellow·Purple / Lv.6 / DP 13000 / play 13 / Mega / Vaccine /
//!   [Angel]/[CS].
//! Digivolve: Yellow·Purple Lv.5: Cost 5. [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS]
//!   trait: Cost 5. [DNA Digivolve] Yellow Lv.5 + purple Lv.5: Cost 0.
//! [Effect]
//!   ＜Barrier＞ ＜Partition ([Angewomon] & [LadyDevimon])＞
//!   [When Digivolving] You may play 1 level 5 or lower yellow or purple card from your hand or
//!     trash without paying the cost. Then, if this Digimon's stack has 2 or more same-level cards,
//!     trash the top cards of both players' security stacks so that they have 3 cards left.
//!   [All Turns] [Once Per Turn] When security stacks are removed from, you may place 1 Digimon as
//!     the bottom security card.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4977, Q5390, Q5391, Q5392, §15-16, §2-9, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_102::PLACE_GATE;
use crate::decision::prompt::catalog::bt23_102::PLACE_PICK;

/// "1 level 5 or lower yellow or purple card" — the free-play candidate (a level-less card never
/// qualifies, §2-9).
fn yellow_or_purple_le5(d: LiveCard<'_>) -> bool {
    (d.printed_colors().contains(&Color::Yellow) || d.printed_colors().contains(&Color::Purple))
        && d.printed_level().matches(|l| l <= 5)
}

/// Q4977 read (BT22-102 idiom): whether `iid`'s stack holds 2+ cards sharing the SAME level (among
/// ALL stacked cards).
fn has_two_same_level(ctx: &Ctx, iid: Iid) -> bool {
    stack_has_same_level_pair(ctx.game, ctx.registry, iid)
}

/// `[When Digivolving]`: optionally play 1 Lv.≤5 yellow/purple card free, then (with 2+ same-level
/// stacked cards) trash both players' security stacks down to 3.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(play) =
        pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], yellow_or_purple_le5)?
    {
        Ok(Outcome::then_sequence(vec![play], |ctx, _| {
            trim_security(ctx)
        }))
    } else {
        trim_security(ctx)
    }
}

fn trim_security(ctx: &Ctx) -> RunResult {
    if ctx
        .self_iid
        .clone()
        .clone()
        .is_none_or(|me| !has_two_same_level(ctx, me))
    {
        return Ok(Outcome::Nothing);
    }
    let targets = [ctx.controller, 1 - ctx.controller]
        .into_iter()
        .filter_map(|player| {
            let n = ctx
                .game
                .security_len(player)
                .saturating_sub(3)
                .min(u8::MAX as usize) as u8;
            (n > 0).then_some((player, n))
        })
        .collect();
    Ok(Outcome::Sequence(
        Simultaneous::TrashSecurity { targets }.into_ops(),
    ))
}

/// `[All Turns][Once Per Turn]` `When::WhenSecurityRemoved` (either side): optionally place 1
/// battle-area Digimon (either player's, Q5391) as its owner's bottom security card, face down.
fn security_removed_place(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.all_digimons(Filter::any_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &PLACE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
            iid: target,
            top: false,
            face_up: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-102",
    name: "マスティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Printed "Yellow·Purple Lv.5 cost 5" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 5.
        DigivolveReq {
            level: Some(5),
            cost: 5,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Yellow Lv.5 + purple Lv.5: Cost 0.
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(5),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::ANGEL, crate::TypeTrait::CS],
    properties: &[
        Property::Barrier,
        // N4 ＜Partition ([Angewomon] & [LadyDevimon])＞ — name-only slots (any colour/level).
        Property::Partition {
            specs: &[
                PartitionSpec {
                    colors: &[],
                    level: None,
                    name: Some("エンジェウーモン"),
                },
                PartitionSpec {
                    colors: &[],
                    level: None,
                    name: Some("レディーデビモン"),
                },
            ],
        },
    ],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] You may play 1 level 5 or lower yellow or purple card from your hand or trash without paying the cost. Then, if this Digimon's stack has 2 or more same-level cards, trash the top cards of both players' security stacks so that they have 3 cards left.",
                "【進化時】自分の手札/トラッシュから、Lv.5以下の黄/紫のカード1枚をコストを支払わずに登場できる。その後、このデジモンにLv.の同じカードが2枚以上重ねられているなら、お互いはそれぞれセキュリティが3枚になるように上から破棄する。",
                "【進化時】從我方手牌/廢卡區中，1張Lv.5以下的黃色/紫色卡片不需耗費消耗值即可登場。之後，若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，雙方各自從安全區最上面廢除卡片至只有3張。",
                "【进化时】可以从我方的手牌/废弃区中，不支付费用登场1张等级不高于Lv.5的黄色/紫色卡牌。此后，若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则双方丢弃各自安防区最上方的卡牌直到其变成3张。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When security stacks are removed from, you may place 1 Digimon as the bottom security card.",
                "【お互いのターン】[ターンに1回]セキュリティが減ったとき、デジモン1体をセキュリティの下に置ける。",
                "【雙方回合】［每回合1次］安全區卡片減少時，可將1隻數碼寶貝放置在安全區下面。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，可以将1只数码宝贝置于安防区的最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| security_removed_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGE: CardDef = CardDef {
        number: "T-ANG",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LADY: CardDef = CardDef {
        number: "T-LDY",
        name: "レディーデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Main-phase helper that trashes the top of p1's security (fires SecurityRemoved).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-ST",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 1, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // DNA digivolve (yellow Lv.5 + purple Lv.5, c0) → [When Digivolving] plays a trash Lv.4 yellow
    // free; the DNA stack holds two Lv.5s → both security stacks trashed down to 3.
    #[test]
    fn dna_digivolve_plays_and_trims_both_securities_to_three() {
        for accept_play in [true, false] {
            let reg = Registry::new(vec![&CARD, &ANGE, &LADY, &Y4, &FOE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 5;
            g.next_iid = 100;
            g.players[0].battle.push(inst(1, &["T-ANG"]));
            g.players[0].battle.push(inst(2, &["T-LDY"]));
            g.players[0].hand = vec!["BT23-102".into()];
            g.players[0].trash = vec!["T-Y4".into()];
            g.players[0].deck = vec!["T-Y4".into(); 3]; // §8-2-3 draw
            g.players[0].security = (0..5).map(|_| SecCard::down("T-FOE".into())).collect();
            g.players[1].security = (0..4).map(|_| SecCard::down("T-FOE".into())).collect();
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("d");
                r = match d.kind.selection_kind().clone() {
                    // The [All Turns] place gate raised by the security trim → decline.
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(false))
                    }
                    DecisionKind::ChooseCards { options, zones, .. } => {
                        let pos = options
                            .iter()
                            .zip(&zones)
                            .position(|(card, zone)| card == "T-Y4" && *zone == CardZone::Trash)
                            .expect("trash Y4 candidate");
                        e.answer_choice(Answer::Indices(if accept_play {
                            vec![pos]
                        } else {
                            vec![]
                        }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == "T-Y4")),
                accept_play
            );
            assert_eq!(c.players[0].trash.iter().any(|c| c == "T-Y4"), !accept_play);
            assert!(
                c.players[0].hand.iter().any(|c| c == "T-Y4"),
                "the digivolution draw stayed in hand"
            );
            assert_eq!(
                c.players[0].security.len(),
                3,
                "own security trashed down to 3"
            );
            assert_eq!(
                c.players[1].security.len(),
                3,
                "opponent security trashed down to 3"
            );
        }
    }

    // A single-source (CS-line) digivolve leaves NO same-level pair in the stack → no security trim.
    #[test]
    fn no_same_level_pair_means_no_security_trim() {
        static CS5: CardDef = CardDef {
            number: "T-CS5",
            name: "Cs5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            traits: &[crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CS5, &Y4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-CS5"]));
        g.players[0].hand = vec!["BT23-102".into()];
        g.players[0].deck = vec!["T-Y4".into(); 3];
        g.players[0].security = (0..5).map(|_| SecCard::down("T-FOE".into())).collect();
        g.players[1].security = (0..5).map(|_| SecCard::down("T-FOE".into())).collect();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the play gate
        }
        let c = e.committed();
        // Stack = [T-CS5(Lv.5), BT23-102(Lv.6)] — no same-level pair.
        assert_eq!(
            c.players[0].security.len(),
            5,
            "no trim without a same-level pair"
        );
        assert_eq!(c.players[1].security.len(), 5);
    }

    // [All Turns][OPT]: a security card is removed → place the OPPONENT's Digimon (Q5391) as the
    // bottom card of ITS owner's security stack, face down.
    #[test]
    fn security_removed_places_either_sides_digimon_bottom() {
        let reg = Registry::new(vec![&CARD, &FOE, &SEC_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT23-102"]));
        g.players[0].battle.push(inst(5, &["T-ST"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec![SecCard::down("T-FOE".into()), SecCard::down("T-FOE".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 5 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "the opponent's Digimon is a candidate (Q5391)"
                    );
                    assert!(options.contains(&1), "your own Digimon is a candidate too");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Digimon left the field"
        );
        // p1 security: 2 - 1 (trashed) + 1 (placed at the bottom) = 2.
        assert_eq!(c.players[1].security.len(), 2);
        let bottom = c.players[1].security.first().expect("bottom card");
        assert_eq!(
            bottom.card, "T-FOE",
            "placed as ITS OWNER's bottom security card"
        );
        assert!(!bottom.faceup, "face down");
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT23102A1",
            name: "エンジェウーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT23102A2",
            name: "エンジェウーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT23102B",
            name: "レディーデビモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT23102F",
            name: "Partmon2F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT23102BNC",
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
                "PBT23102F",
                "PBT23102A1",
                "PBT23102A2",
                "PBT23102B",
                "BT23-102",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT23102BNC"]));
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
                } if options.contains(&"PBT23102A1".to_string())
                    && options.contains(&"PBT23102A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT23102A1" || card.as_str() == "PBT23102A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT23102A2")
                        .unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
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
            vec!["PBT23102A1".to_string(), "PBT23102A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT23102A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT23102A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT23102B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
