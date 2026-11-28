//! EX3-035 Goldramon（ゴッドドラモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega,
//!   [Holy Dragon]/[Four Great Dragons], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect:
//!   [When Digivolving] You may return 1 card with [Four Great Dragons] in its traits from your trash
//!     to your hand.
//!   [When Attacking] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, by returning 1
//!     [Magnadramon], 1 [Azulongmon], and 1 [Megidramon] from your trash to the bottom of your deck in
//!     any order, trash the top 2 cards of your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//! (no official Q&A)

use crate::card_query::catalog::ex3_035 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_035::COST_GATE;
use crate::decision::prompt::catalog::ex3_035::DP_PICK;
use crate::decision::prompt::catalog::ex3_035::RETURN_GATE;
use crate::decision::prompt::catalog::ex3_035::RETURN_PICK;

fn four_great_dragons(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex3_035::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(four_great_dragons))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // "You may" — skip the whole segment with no candidate; else gate, then pick.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((idx, _)) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
            .and_then(|&j| cands.get(j))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![*idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

use crate::decision::prompt::catalog::ex3_035::COST_CARD_PICK;
static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // "1 of your opponent's Digimon gets -6000 DP for the turn." (mandatory when a target exists)
        if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
            ops.push(Op::ModifyDp {
                iid,
                delta: -6000,
                duration: Duration::ThisTurn,
            });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::ReturnCardSetToDeck {
            sources: CostCardSources::Trash,
            cards: &[
                CostCardRole {
                    accept: |d| query::NAME_EXACT_MAGNADRAMON.matches(&d),
                    prompt: &COST_CARD_PICK,
                },
                CostCardRole {
                    accept: |d| query::NAME_EXACT_2.matches(&d),
                    prompt: &COST_CARD_PICK,
                },
                CostCardRole {
                    accept: |d| query::NAME_EXACT_3.matches(&d),
                    prompt: &COST_CARD_PICK,
                },
            ],
            bottom: true,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: 1 - ctx.controller,
                n: 2,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX3-035",
    name: "ゴッドドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may return 1 card with [Four Great Dragons] in its traits from your trash to your hand.",
                "【進化時】自分のトラッシュから、特徴に「四大竜」を持つカード1枚を手札に戻せる。",
                "【進化時】從我方廢卡區中，可將1張擁有「四大龍」特徵的卡片放回手牌。",
                "【进化时】可以从我方的废弃区中，将1张拥有“四大龙”特征的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, by returning 1 [Magnadramon], 1 [Azulongmon], and 1 [Megidramon] from your trash to the bottom of your deck in any order, trash the top 2 cards of your opponent's security stack.",
                "【アタック時】このターンの間、相手のデジモン1体をDP-6000。その後、自分のトラッシュから、「ホーリードラモン」と「チンロンモン」と「メギドラモン」1枚ずつを好きな順番でデッキの下に戻すことで、相手のセキュリティを上から2枚破棄する。",
                "【攻擊時】此回合內，對方1隻數碼寶貝的DP值-6000。之後，從我方廢卡區中，將「聖龍獸」和「青龍獸」和「滅世魔龍獸」各1張依任意順序放回卡組下面，並從對方安全區最上面廢除2張卡片。",
                "【攻击时】本回合中，对方1只数码宝贝的DP-6000。此后，可从我方的废弃区中，将1张“圣龙兽”和1张“青龙兽”和1张“灭世龙兽”自选顺序放回到卡组最下方，并丢弃对方安防区最上方的2张卡牌。",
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
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FGD_TRASH: CardDef = CardDef {
        number: "T-FGDT",
        name: "メギドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::EVIL_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static MAGNA: CardDef = CardDef {
        number: "T-MAGNA",
        name: "ホーリードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static AZUL: CardDef = CardDef {
        number: "T-AZUL",
        name: "チンロンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static MEGI: CardDef = CardDef {
        number: "T-MEGI",
        name: "メギドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::EVIL_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    // [When Digivolving]: return a [Four Great Dragons]-trait card from trash to hand.
    #[test]
    fn when_digivolving_returns_fgd_from_trash() {
        let reg = Registry::new(vec![&CARD, &SRC, &FGD_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].hand = vec!["EX3-035".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        g.players[0].trash = vec!["T-FGDT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FGDT".to_string()),
            "FGD card returned to hand"
        );
    }

    // [When Attacking]: -6000 to an opponent Digimon, then pay the cost (return the 3 named cards to
    // the deck bottom) to trash the top 2 of the opponent's security.
    #[test]
    fn when_attacking_dp_and_paid_security_trash() {
        let reg = Registry::new(vec![&CARD, &MAGNA, &AZUL, &MEGI, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        // Goldramon (iid 1) able to attack; a suspended opp Digimon (iid 10) to attack.
        g.players[0].battle.push(inst(1, &["EX3-035"], false));
        g.players[0].trash = vec!["T-MAGNA".into(), "T-AZUL".into(), "T-MEGI".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // 12000, suspended → legal target
        g.players[1].security = vec![sec("T-OPP"), sec("T-OPP"), sec("T-OPP")];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChooseGrouped { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        // Opponent security trashed by 2 (3 → 1).
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opponent security trashed by 2"
        );
        // The three named cards left the trash (returned to the deck bottom).
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MAGNA"),
            "Magnadramon left trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-AZUL"),
            "Azulongmon left trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MEGI"),
            "Megidramon left trash"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .filter(|x| *x == "T-MAGNA" || *x == "T-AZUL" || *x == "T-MEGI")
                .count()
                == 3,
            "the 3 named cards went to the deck bottom"
        );
    }

    // [When Attacking]: cost UNPAYABLE (a named card missing from trash) → -6000 still applies, but NO
    // security trash and NO deck return.
    #[test]
    fn when_attacking_cost_unpayable_no_security_trash() {
        let reg = Registry::new(vec![&CARD, &MAGNA, &AZUL, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-035"], false));
        g.players[0].trash = vec!["T-MAGNA".into(), "T-AZUL".into()]; // no Megidramon → unpayable
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].security = vec![sec("T-OPP"), sec("T-OPP"), sec("T-OPP")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_cost_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
            {
                saw_cost_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_cost_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!saw_cost_gate, "unpayable cost is not even offered");
        assert_eq!(
            c.players[1].security.len(),
            3,
            "no security trash when the cost is unpayable"
        );
    }

    #[test]
    fn the_three_named_returns_need_three_distinct_cards() {
        static BOTH: CardDef = CardDef {
            number: "T-BOTH",
            name: "ホーリードラモン",
            also_named: &["チンロンモン"],
            card_type: CardType::Digimon,
            level: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BOTH, &MAGNA, &MEGI, &OPP]);
        for spare in [false, true] {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 8;
            game.memory = 3;
            game.next_iid = 30;
            game.players[0].battle.push(inst(1, &["EX3-035"], false));
            game.players[0].trash = vec!["T-BOTH".into(), "T-MEGI".into()];
            if spare {
                game.players[0].trash.push("T-MAGNA".into());
            }
            game.players[1].battle.push(inst(10, &["T-OPP"], true));
            game.players[1].security = vec![sec("T-OPP"); 3];
            let mut engine = Engine::new(game, &reg);
            let mut answers = vec![Answer::Iids(vec![10])];
            if spare {
                answers.push(Answer::Indices(vec![0, 1, 2]));
            }
            common::act_scripted_with_placement_order(
                &mut engine,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                },
                &answers,
            );
            let game = engine.committed();
            assert_eq!(game.players[1].security.len(), if spare { 1 } else { 3 });
            assert_eq!(game.players[0].trash.len(), if spare { 0 } else { 2 });
            assert_eq!(game.players[0].deck.len(), if spare { 3 } else { 0 });
        }
    }
}
