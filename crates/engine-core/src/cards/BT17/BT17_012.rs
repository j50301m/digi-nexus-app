//! BT17-012 BurningGreymon（ヴリトラモン） — Red/Purple Digimon / Lv.4 / DP 6000 / play 6 / Hybrid / Variable /
//! [Dark Dragon].
//! Digivolve: Red/Purple Lv.3: Cost 3.
//! Special Digivolution Condition: [Digivolve] [Takuya Kanbara]: Cost 2 / [Agunimon]: Cost 1
//! Effect: This card may digivolve from the hand onto one of your red Tamers as if that card is a
//!         level 3 red Digimon.
//!         ＜Raid＞
//!         [When Attacking] This Digimon may digivolve into a Digimon card with the [Hybrid] trait in
//!         the hand with the digivolution cost reduced by 1.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//!
//! Q&A references: Q2737, Q2738, Q2723.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_012::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt17_012::DIGIVOLVE_PICK;

fn when_attacking_jump(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The hand slots this Digimon may digivolve into — the engine's own enumeration, restricted to
    // "a Digimon card with the [Hybrid] trait in the hand" (Q2737: requirements are not ignored).
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_012::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && crate::card_query::catalog::bt17_012::TRAIT_EXACT_1.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt17_012::RESPECT.mode(), // Q2737
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-012",
    name: "ヴリトラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    // Printed attribute "Variable" (Frontier Hybrid) has no engine enum → `Unknown` (spirit-card convention).
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed "Red/Purple Lv.3: Cost 3" — a multicolour digivolution requirement means the source
        // matches AT LEAST ONE listed colour (§8-1-2-1, BT8-009 idiom), so it is TWO single-colour
        // lines (NOT one `&[Red, Purple]` AND-line, which is the Chaosmon both-colour special case).
        // This is also what lets the spirit "treat-the-red-Tamer-as-a-Lv.3-red-Digimon" line match.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Takuya Kanbara]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("神原拓也"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Agunimon]: Cost 1.
        DigivolveReq {
            cost: 1,
            name_exact: Some("アグニモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    attribute: Attribute::Variable,
    properties: &[Property::Raid],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Red),

        cost: SpiritCost::PrintedLine,

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] This Digimon may digivolve into a Digimon card with the [Hybrid] trait in the hand with the digivolution cost reduced by 1.",
            "【アタック時】このデジモンを手札の特徴に「ハイブリッド体」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【攻擊時】此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「混合體」特徵的數碼寶貝卡。",
            "【攻击时】可以将此数码宝贝以需支付的进化费用-1进化成手牌中拥有“混合体”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_jump(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Reader;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 red·purple source so BurningGreymon's printed line digivolves normally.
    static RP3: CardDef = CardDef {
        number: "T-RP3",
        name: "RedPurple3",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Hybrid] Lv.5 whose printed Red/Purple Lv.4 line (cost 4) accepts BurningGreymon (Lv.4) →
    // with the -1 discount the digivolve costs 3.
    static HYBRID5: CardDef = CardDef {
        number: "T-HY5",
        name: "アルダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(11),
        traits: &[],
        form: Form::Hybrid,
        digivolve: &[DigivolveReq {
            colors: &[Color::Red, Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [Hybrid] Lv.5 whose printed line requires a GREEN Lv.4 (does NOT accept BurningGreymon) →
    // Q2737 excludes it (reqs not ignored).
    static HYBRID_GREEN: CardDef = CardDef {
        number: "T-HYG",
        name: "Greenhybrid",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(11),
        traits: &[],
        form: Form::Hybrid,
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Raid＞ printed icon is present.
    #[test]
    fn has_raid() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT17-012"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Raid),
            "＜Raid＞ printed"
        );
    }

    // Spirit-Evolution onto a RED Tamer is legal; onto a BLUE Tamer is not.
    #[test]
    fn spirit_evolves_onto_red_tamer_only() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-RTMR"]));
        g.players[0].battle.push(inst(2, &["T-BTMR"]));
        g.players[0].hand = vec!["BT17-012".into()];
        let reader = Reader::new(&g, &reg);
        assert!(reader.can_digivolve(0, 0, 1), "onto a red Tamer = legal");
        assert!(
            !reader.can_digivolve(0, 0, 2),
            "onto a blue Tamer = illegal"
        );
    }

    // [When Attacking]: digivolve into the accepting [Hybrid] hand card with the cost reduced by 1
    // (4 − 1 = 3); the green-line [Hybrid] is NOT a candidate (Q2737 reqs not ignored).
    #[test]
    fn when_attacking_digivolves_into_hybrid_discounted() {
        let reg = Registry::new(vec![&CARD, &HYBRID5, &HYBRID_GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-012"])); // the attacker (Lv.4)
        g.players[0].hand = vec!["T-HYG".into(), "T-HY5".into()]; // only HY5's line accepts
        g.players[0].deck = vec!["T-RP3".into()]; // §8-1-3 draw
        g.players[1].security = vec![SecCard::down("T-RP3".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.len(),
                        1,
                        "only the accepting-line [Hybrid] is offered (Q2737)"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-HY5"),
            "digivolved into the [Hybrid] (Aldamon)"
        );
        assert_eq!(c.memory, 8 - 3, "paid the discounted cost (4 − 1 = 3)");
    }

    // [When Attacking]: NO accepting [Hybrid] in hand → no digivolve gate.
    #[test]
    fn no_accepting_hybrid_no_gate() {
        let reg = Registry::new(vec![&CARD, &HYBRID_GREEN, &RP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-012"]));
        g.players[0].hand = vec!["T-HYG".into()]; // green-line [Hybrid] only (doesn't accept)
        // A weak Lv.3 (3000) security Digimon — the 6000 attacker survives the security battle (the
        // 9000 [Hybrid] would otherwise delete it and break the "stayed BurningGreymon" check).
        g.players[1].security = vec![SecCard::down("T-RP3".into())];
        let g_probe = g.clone();
        // The handler itself: with nothing to digivolve into it finishes without pausing, so the
        // gate is never reached. An engine-level "count the YesNo windows" check cannot see this —
        // the §15-4-3 pending-effect picker pre-answers an activation gate, so the window a player
        // would face never becomes a `Decision`.
        {
            let answers: [Answer; 0] = [];
            let ctx = (Ctx::test_new(
                &g_probe,
                &reg,
                Some(1),
                Some("BT17-012".into()),
                0,
                crate::LiveEvent::PhaseStarted(Phase::Main),
                When::WhenAttacking,
                None,
                None,
                None,
                &answers,
                0,
            ))
            .test_activation();
            assert!(
                matches!(when_attacking_jump(&ctx), Ok(crate::OutcomeData::Nothing)),
                "no accepting-line [Hybrid] → the effect asks nothing"
            );
        }
        let mut e = Engine::new(g, &reg);
        let mut yesno = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno += 1;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            yesno, 0,
            "no accepting-line [Hybrid] → no digivolve gate (Q2737)"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT17-012"),
            "stayed BurningGreymon"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT17-012".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT17-012"),
            "the Hybrid stacked onto the Tamer"
        );
    }

    // Negative: the spirit line names ONE Tamer colour. A Tamer of the OTHER colour this card's
    // printed lines mention must not host it — without this, deleting `SpiritEvolution::color`
    // leaves every test in this file green (the printed line's own colour check is not the same
    // gate, and on a dual-colour card it lets the wrong Tamer through).
    #[test]
    fn spirit_evolution_refuses_the_wrong_tamer_colour() {
        static WRONG_TAMER: CardDef = CardDef {
            number: "T-WTAM",
            name: "Wrong Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static WRONG_FILL: CardDef = CardDef {
            number: "T-WFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn wrong_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &WRONG_TAMER, &WRONG_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(wrong_inst(1, "T-WTAM"));
        g.players[0].hand = vec!["BT17-012".into()];
        g.players[0].deck = vec!["T-WFILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "the wrong-colour Tamer offers no line");
        let c = e.committed();
        assert_eq!(c.memory, 12, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT17-012"),
            "the hand card stayed put"
        );
    }
}
