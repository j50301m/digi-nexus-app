//! BT17-023 KendoGarurumon（ガルムモン） — Blue/Yellow Digimon / Lv.4 / DP 6000 / play cost 6 / Hybrid / Variable /
//!   [Cyborg].
//! Digivolve: Blue/Yellow Lv.3: Cost 3.
//! Special Digivolution Condition: [Digivolve] [Koji Minamoto]: Cost 2 / [Lobomon]: Cost 1
//! Effect: This card may digivolve from the hand onto one of your yellow Tamers as if that card is a
//!           level 3 yellow Digimon.
//!         [When Attacking] ＜Draw 1＞
//!         [When Attacking] This Digimon may digivolve into a Digimon card with the [Hybrid] trait in
//!           the hand with the digivolution cost reduced by 1.
//! Inherited: [When Attacking] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//!
//! References: Q2763-Q2767, Q2768, Q2769, Q4660, Q6566-Q6567.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_023::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt17_023::DIGIVOLVE_PICK;

fn when_attacking_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn when_attacking_jump(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The hand slots this Digimon may digivolve into — the engine's own enumeration, restricted to
    // "a Digimon card with the [Hybrid] trait in the hand" (Q2768: requirements are not ignored).
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_023::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && crate::card_query::catalog::bt17_023::TRAIT_EXACT_1.matches(&d),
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
            requirements: crate::effect_evolution::catalog::bt17_023::RESPECT.mode(), // Q2768
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    // "If you have 7 or fewer cards in your hand, ＜Draw 1＞." Mandatory.
    let p = ctx.controller;
    let hand_len = ctx.game.hand_len(ctx.controller);
    if hand_len > 7 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-023",
    name: "ガルムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    // Printed attribute "Variable" (Frontier Hybrid) has no engine enum → `Unknown` (spirit-card convention).
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // "Blue/Yellow Lv.3: Cost 3" = TWO single-colour OR lines (the engine reads a multi-colour
        // `req.colors` as AND per BT4-090/091 Chaosmon; a normal "X/Y" requirement is OR — see
        // BT10-009). Authoring them apart also lets the Spirit-Evolution line (yellow Tamer treated
        // as a Lv.3 YELLOW Digimon) match the Yellow line.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Koji Minamoto]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("源輝二"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Lobomon]: Cost 1.
        DigivolveReq {
            cost: 1,
            name_exact: Some("ヴォルフモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Yellow),

        cost: SpiritCost::PrintedLine,

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【アタック時】自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
        EffectText {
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
                "[When Attacking] ＜Draw 1＞",
                "【アタック時】≪1ドロー≫",
                "【攻擊時】《1抽》",
                "【攻击时】《抽1张卡》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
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
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_draw(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_jump(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Reader;

    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BY3: CardDef = CardDef {
        number: "T-BY3",
        name: "BlueYellow3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Hybrid] Lv.5 whose printed Blue/Yellow Lv.4 line (cost 4) accepts KendoGarurumon (Lv.4) →
    // with the -1 discount the digivolve costs 3.
    static HYBRID5: CardDef = CardDef {
        number: "T-HY5",
        name: "ベオウルフモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[],
        form: Form::Hybrid,
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue, Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [Hybrid] Lv.5 whose printed line requires a RED Lv.4 (does NOT accept KendoGarurumon) →
    // Q2768 excludes it (reqs not ignored).
    static HYBRID_RED: CardDef = CardDef {
        number: "T-HYR",
        name: "Redhybrid",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[],
        form: Form::Hybrid,
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Spirit-Evolution onto a YELLOW Tamer is legal; onto a RED Tamer is not.
    #[test]
    fn spirit_evolves_onto_yellow_tamer_only() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-YTMR"]));
        g.players[0].battle.push(inst(2, &["T-RTMR"]));
        g.players[0].hand = vec!["BT17-023".into()];
        let reader = Reader::new(&g, &reg);
        assert!(reader.can_digivolve(0, 0, 1), "onto a yellow Tamer = legal");
        assert!(!reader.can_digivolve(0, 0, 2), "onto a red Tamer = illegal");
    }

    // [When Attacking]: ＜Draw 1＞ fires, then digivolve into the accepting [Hybrid] hand card with the
    // cost reduced by 1 (4 − 1 = 3); the red-line [Hybrid] is NOT a candidate (Q2768).
    #[test]
    fn when_attacking_draws_and_digivolves_into_hybrid() {
        let reg = Registry::new(vec![&CARD, &HYBRID5, &HYBRID_RED, &BY3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-023"])); // the attacker (Lv.4)
        // hand after the ＜Draw 1＞ contains the two [Hybrid]; only HY5's line accepts.
        g.players[0].hand = vec!["T-HYR".into(), "T-HY5".into()];
        g.players[0].deck = vec!["T-BY3".into(); 2]; // ＜Draw 1＞ + §8-1-3 digivolve draw
        g.players[1].security = vec![SecCard::down("T-BY3".into())];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_hybrid_options = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the digivolve
                DecisionKind::ChooseCards { options, .. } => {
                    // The digivolve pick: only the accepting-line [Hybrid] is offered (Q2768).
                    if options.len() == 1 {
                        saw_hybrid_options = true;
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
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
            "digivolved into the accepting [Hybrid]"
        );
        assert!(
            saw_hybrid_options,
            "only the accepting-line [Hybrid] was offered (Q2768)"
        );
        // ＜Draw 1＞ added a card and the digivolve consumed one hand card, but the digivolve also
        // performs the §8-1-3 digivolution bonus draw → net hand change is +1 (Draw 1) − 1 (consume)
        // + 1 (bonus draw).
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 2 - 1,
            "Draw 1 + §8-1-3 bonus draw, minus the consumed hand [Hybrid]"
        );
    }

    // [When Attacking]: no accepting [Hybrid] in hand → only the ＜Draw 1＞ resolves, no digivolve gate.
    #[test]
    fn no_accepting_hybrid_only_draws() {
        let reg = Registry::new(vec![&CARD, &HYBRID_RED, &BY3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-023"]));
        g.players[0].hand = vec!["T-HYR".into()]; // red-line [Hybrid] only (doesn't accept)
        g.players[0].deck = vec!["T-BY3".into(); 2];
        g.players[1].security = vec![SecCard::down("T-BY3".into())];
        let hand_before = g.players[0].hand.len();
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
                Some("BT17-023".into()),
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
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                yesno += 1;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            yesno, 0,
            "no accepting-line [Hybrid] → no digivolve gate (Q2768)"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(me.stack(), ["BT17-023"]);
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "only the ＜Draw 1＞ moved the hand"
        );
        assert_eq!(c.memory, 8);
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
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
        g.players[0].hand = vec!["BT17-023".into()];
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
            Some("BT17-023"),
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
            colors: &[Color::Blue],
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
        g.players[0].hand = vec!["BT17-023".into()];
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
            c.players[0].hand.iter().any(|x| x == "BT17-023"),
            "the hand card stayed put"
        );
    }

    // box2 inherited [When Attacking]: buried under a top card, with ≤7 cards in hand → ＜Draw 1＞.
    #[test]
    fn inherited_when_attacking_draws_at_le_7_hand() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-023", "T-TOP"]));
        g.players[0].hand = Vec::new(); // 0 ≤ 7
        g.players[0].deck = vec!["T-TOP".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[], // buried: only box2 (inherited) is live — a mandatory draw, no pauses
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "inherited [When Attacking] drew 1 (≤7 in hand)"
        );
    }
}
