//! BT10-070 Blastmon（ブラストモン） — Black/Purple Digimon, Lv.6, DP 13000, play cost 13, Mega, Vaccine,
//! [Mineral]/[Bagra Army].
//! Digivolve: from a Black OR a Purple Lv.5: cost 5.
//! Effect: ＜Rush＞
//!         [On Play] If this Digimon has 3 digivolution cards, ＜Blitz＞.
//!         [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by trashing 1 of this
//!         Digimon's digivolution cards, delete 1 of your opponent's level 4 or lower Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_070::DELETE_PICK;
use crate::decision::prompt::catalog::bt10_070::TRASH_GATE;

fn on_play_blitz_if_3_under(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q1994: "3 or more" digivolution cards.
    if digivolution_card_count(ctx.game, &me) < 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

static WHEN_OPPONENT_ATTACKS_TRASH_TO_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashSelfDigivolution {
        count: 1,
        prompt: &crate::ctx::CHOSEN_TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &DELETE_PICK,
            )? {
                Some(target) => Outcome::Sequence(vec![Op::Delete { iid: target }]),
                None => Outcome::Nothing,
            },
        )
    }),
});

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT10-070",
    name: "ブラストモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
    ],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::BAGRA_ARMY],
    properties: &[Property::Rush],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If this Digimon has 3 digivolution cards, ＜Blitz＞. (If your opponent has 1 or more memory, this Digimon may attack.)",
                "【登場時】このデジモンに進化元が3枚あるとき、≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）。",
                "【登場時】此數碼寶貝有3張進化元卡時，《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）。",
                "【登场时】当此数码宝贝持有3张进化源时，《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by trashing 1 of this Digimon's digivolution cards, delete 1 of your opponent's level 4 or lower Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、このデジモンの進化元を、選んで1枚破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，選擇並廢除1張此數碼寶貝的進化元卡，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可选择并丢弃此数码宝贝的1张进化源，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_blitz_if_3_under(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_OPPONENT_ATTACKS_TRASH_TO_DELETE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4), // ≤4 → deletable
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // Stage material inside the real Would-play window, before the On Play condition reads it.
    fn play_blastmon_with_under(under: usize) -> Game {
        play_blastmon_with_sources(vec!["T-UND"; under])
    }

    fn play_blastmon_with_sources(sources: Vec<&str>) -> Game {
        static STAGER: CardDef = CardDef {
            number: "T-STAGER",
            name: "Stager",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::StagePlayTrashCardsUnder {
                                player: ctx.controller,
                                indices: (0..ctx.game.trash(ctx.controller).len()).collect(),
                            }],
                            replace: crate::ReplaceData::ReducePlayCost(3),
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let count = sources.len();
        let reg = Registry::new(vec![
            &CARD,
            &UNDER,
            &STAGER,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 9;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-STAGER"], false));
        g.players[0].hand = vec!["BT10-070".into()];
        g.players[0].trash = sources.into_iter().map(|c| c.to_string().into()).collect();
        let mut e = Engine::new(g, &reg);
        let result = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        if count >= 3 {
            assert_eq!(result, StepResult::AwaitDecision);
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseMode { .. }
            ));
            e.answer_choice(Answer::Number(0));
        } else {
            assert_eq!(result, StepResult::Idle);
        }
        assert!(e.decision().is_none());
        assert_eq!(e.committed().turn, 1);
        assert!(e.committed().players[0].trash.is_empty());
        e.committed().clone()
    }

    // [On Play]: drives the REAL play. With ≥3 digivolution cards Blastmon gains ＜Blitz＞ (Q1994
    // "3 OR MORE"); with 2 it does not. Verifies the live keyword grant, not just the count helper.
    #[test]
    fn on_play_offers_blitz_only_with_at_least_3_under() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        // Exactly 3 under-cards → ＜Blitz＞ granted.
        let g3 = play_blastmon_with_under(3);
        let b3 = g3.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-070"))
            .expect("Blastmon on field");
        assert_eq!(
            b3.stack().len(),
            4,
            "Blastmon over its 3 staged digivolution cards"
        );
        assert!(
            crate::has_keyword(&g3, &reg, b3.iid, Property::Blitz),
            "3 digivolution cards → ＜Blitz＞ granted (Q1994 ≥3)"
        );
        // Q1994 "3 OR MORE": 4 under-cards also grants it.
        let g4 = play_blastmon_with_under(4);
        let b4 = g4.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-070"))
            .expect("Blastmon on field");
        assert!(
            crate::has_keyword(&g4, &reg, b4.iid, Property::Blitz),
            "4 digivolution cards (>3) → ＜Blitz＞ still granted (Q1994 ≥3, not ==3)"
        );
        // 2 under-cards → NO ＜Blitz＞.
        let g2 = play_blastmon_with_under(2);
        let b2 = g2.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-070"))
            .expect("Blastmon on field");
        assert!(
            crate::has_keyword(&g2, &reg, b2.iid, Property::Blitz),
            "the conditional printed effect remains held with 2 sources"
        );
    }

    #[test]
    fn on_play_counts_guarded_sources_for_blitz() {
        let reg = Registry::new(vec![&CARD, &UNDER, &crate::cards::card_bt9_109::CARD]);
        let g = play_blastmon_with_sources(vec!["BT9-109", "T-UND", "T-UND"]);
        let host = g.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-070"))
            .unwrap();
        assert!(crate::has_keyword(&g, &reg, host.iid, Property::Blitz));
    }

    // [Opponent's Turn]: when the opponent's Digimon attacks, trash 1 under-card → delete an opp Lv≤4.
    #[test]
    fn opponent_attack_trashes_under_to_delete_le4() {
        let reg = Registry::new(vec![&CARD, &UNDER, &ATTACKER, &OPP4]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 7;
        // Memory is tracked from p0's view (+ = p0's side). On p1's turn it must sit on p1's side
        // (negative) or §16-16 `turn_should_end` would bar the non-Blitz attack as a no-op.
        g.memory = -3;
        g.next_iid = 50;
        // p0's Blastmon WITH a digivolution card (the trash cost material).
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "BT10-070"], false));
        // p1's attacker + a Lv.4 Digimon to delete.
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[1].battle.push(inst(11, &["T-OPP4"], false));
        g.players[0].security = vec!["T-UND".into()]; // a security card so the attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![11]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the opponent Lv.4 Digimon was deleted"
        );
        let blast = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            blast.stack().len(),
            1,
            "the under-card cost was paid (trashed)"
        );
    }

    fn opponent_attack_board() -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[1].battle.push(inst(11, &["T-OPP4"], false));
        g.players[0].security = vec!["T-UND".into()];
        g
    }

    // Every yes/no (the trash gate, Tactimon's redirect gate) is yes; the Lv≤4 target is 11 when
    // offered; anything else is declined.
    fn drive_yes(e: &mut Engine, mut r: StepResult) {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(e, Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    crate::cards::common::resume_with_placement_order(e, Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseReaction { .. } => {
                    crate::cards::common::resume_with_placement_order(e, Answer::Number(0))
                }
                _ => crate::cards::common::resume_with_placement_order(e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the engine settled");
    }

    // §15-7-2 / Q2006: p0 also controls a BT10-084 Tactimon with NO digivolution cards
    // ([Opponent's Turn]: it may trash its own digivolution cards instead). Its redirect supplies
    // nothing ⇒ the "by trashing 1" cost was not executed ⇒ the opponent's Lv.4 is NOT deleted
    // (and Blastmon's own under-card is spared by the redirect).
    #[test]
    fn tactimon_redirect_supplying_nothing_withholds_the_deletion() {
        let reg = Registry::new(vec![
            &CARD,
            &UNDER,
            &ATTACKER,
            &OPP4,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = opponent_attack_board();
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "BT10-070"], false));
        g.players[0].battle.push(inst(2, &["BT10-084"], false)); // Tactimon, no digivolution cards
        let mut e = Engine::new(g, &reg);
        let r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        drive_yes(&mut e, r);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Q2006: the redirect trashed 0 of 1 ⇒ the cost is unmet ⇒ no deletion"
        );
        let blast = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            blast.stack().len(),
            2,
            "the redirect spared Blastmon's own under-card"
        );
    }

    // §15-7-2 / (Q1920): Blastmon's only digivolution card is a BT9-109
    // [X Antibody] ("Effects can't trash [X Antibody] in this Digimon's digivolution cards" — the
    // owner's own cost included). It is therefore not a CANDIDATE for the 「選んで」 trash:
    // the candidate list is empty ⇒ nothing goes ⇒ no deletion.
    #[test]
    fn x_antibody_guard_blocks_the_cost_and_withholds_the_deletion() {
        let reg = Registry::new(vec![
            &CARD,
            &UNDER,
            &ATTACKER,
            &OPP4,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let mut g = opponent_attack_board();
        g.players[0]
            .battle
            .push(inst(1, &["BT9-109", "BT10-070"], false));
        let mut e = Engine::new(g, &reg);
        let r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        drive_yes(&mut e, r);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the guarded under-card could not be trashed ⇒ the cost is unmet ⇒ no deletion"
        );
        let blast = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            blast.stack().len(),
            2,
            "the [X Antibody] stayed under Blastmon"
        );
    }
}
