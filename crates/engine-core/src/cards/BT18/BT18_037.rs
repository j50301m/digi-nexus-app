//! BT18-037 Lobomon（ヴォルフモン） — Digimon / Yellow·Blue / Lv.4 / DP 5000 / play 5 / Hybrid / Variable / [Warrior].
//! Digivolve: Yellow·Blue Lv.3: Cost 3.
//! [Special Digivolution Condition] [Digivolve] [Koji Minamoto]: Cost 2/[KendoGarurumon]: Cost 0
//! [Effect] [When Digivolving] Search your security stack. You may add 1 card with the [Hybrid] or [Ten
//!   Warriors] trait among it to the hand. If this added, ＜Recovery +1 ≪Deck≫＞. Then, shuffle your
//!   security stack.
//! [Inherited] [When Attacking] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//! [Security] (none)
//! Q&A:
//!   Q2957-Q2959/Q6605-Q6607 — the [Koji Minamoto] spirit line digivolves FROM the Tamer as-is: it is
//!     NOT "a Digimon digivolving" (no [When Digivolving] re-trigger for OTHER cards), the §8-1-3 bonus
//!     draw STILL happens, and a Tamer played this turn can't attack the turn it spirit-evolves.
//!   Q2960 — the [When Digivolving] add is OPTIONAL: you may decline, in which case you shuffle without
//!     gaining ＜Recovery＞.
//!
//! - Printed Tamer requirements: any yellow or blue Tamer costs 3; [Koji Minamoto] costs 2.
//!   Each route keeps the source a Tamer (Q2913) and has its own memory cost.
//! - inherited `[When Attacking]` (`When::WhenAttacking`): if the controller has ≤7 hand cards, ＜Draw 1＞.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_037::SEARCH_PROMPT;

/// The §A7 trait predicate (owned `Vec<String>` so the op stays serde-safe).
fn hybrid_or_ten_warriors_traits() -> Vec<String> {
    vec!["ハイブリッド体".to_string(), "十闘士".to_string()]
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::SearchSecurityToHand {
            player: p,
            any_traits: hybrid_or_ten_warriors_traits(),
            card_type: None,
            prompt: SEARCH_PROMPT.clone(),
        }],
        |ctx, applied| {
            let mut ops = Vec::new();
            if applied.took_effect(0) {
                ops.push(Op::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 1,
                });
            }
            ops.push(Op::ShuffleSecurity {
                player: ctx.controller,
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let hand_len = ctx.game.hand_len(ctx.controller);
    if hand_len > 7 {
        return Ok(Outcome::Nothing); // "If you have 7 or fewer cards in your hand"
    }
    Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-037",
    name: "ヴォルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    // §2 "Variable" (Frontier Hybrid) has no engine Attribute enum → Unknown, like every spirit card.
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed Yellow·Blue Lv.3 cost-3 line = two single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve][KendoGarurumon]: Cost 0 (name-exact, alias-aware).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ガルムモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    // [Koji Minamoto]: Cost 2 — the SPIRIT line (digivolve from hand onto a [Koji Minamoto] Tamer).
    digivolve_onto_tamer: &[
        SpiritEvolution {
            names: &["源輝二"],
            cost: SpiritCost::Memory(2),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Yellow),
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Blue),
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Search your security stack. You may add 1 card with the [Hybrid] or [Ten Warriors] trait among it to the hand. If this added, ＜Recovery +1 ≪Deck≫＞. Then, shuffle your security stack.",
                "【進化時】自分のセキュリティを全て確認する。その中の特徴に「ハイブリッド体」/「十闘士」を持つカード1枚を手札に加えられる。加えたなら、≪リカバリー+1《デッキ》≫。その後、自分のセキュリティをシャッフルする。",
                "【進化時】確認我方安全區全數卡片。可將其中1張擁有「混合體」/「十鬥士」特徵的卡片加入手牌。若有加入手牌，《復活+1《卡組》》。之後，將我方安全區卡片洗牌。",
                "【进化时】确认我方安防区的所有卡牌。可以将其中1张拥有“混合体”/“十斗士”特征的卡牌加入手牌。若加入手牌，则《恢复+1〈卡组〉》。此后，将我方的安防卡牌进行洗牌。",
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

    static KOJI: CardDef = CardDef {
        number: "T-KJ",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID_SEC: CardDef = CardDef {
        number: "T-HS",
        name: "HybridSecmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard::down((card.to_string()).into())
    }

    // Spirit line: Lobomon digivolves from hand onto a [Koji Minamoto] Tamer for cost 2.
    #[test]
    fn spirit_evolves_onto_koji() {
        let reg = Registry::new(vec![&CARD, &KOJI, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KJ"])); // a [Koji Minamoto] Tamer
        g.players[0].hand = vec!["BT18-037".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        let before_mem = g.memory;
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the security search
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .cloned();
        assert_eq!(
            host.as_ref()
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-037"),
            "Lobomon spirit-evolved onto the Koji Tamer"
        );
        assert_eq!(
            e.committed().memory,
            before_mem - 2,
            "paid the spirit cost 2"
        );
    }

    // [When Digivolving]: a [Hybrid] card in security is added + ＜Recovery +1＞ fires; then security shuffles.
    #[test]
    fn digivolving_searches_and_recovers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &HYBRID_SEC, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"])); // a blue Lv.3 source (printed line)
        g.players[0].hand = vec!["BT18-037".into()];
        g.players[0].security = vec![sec("T-PLN"), sec("T-HS"), sec("T-PLN")];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()]; // §8-1-3 draw + Recovery
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().expect("mandatory private inspection");
        assert!(matches!(
            &decision.kind,
            DecisionKind::ChooseCards { min: 0, max: 1, .. }
        ));
        assert!(decision.prompt.inspection.is_some());
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HS"),
            "the [Hybrid] card was added to hand"
        );
        // Recovery +1 (+1) offsets the search remove (-1) → net unchanged.
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "Recovery +1 offset the search remove"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-HS"),
            "[Hybrid] left security"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_hybrid_search_gate_tracks_the_matching_security_cards() {
        let reg = Registry::new(vec![&CARD, &SRC3, &HYBRID_SEC, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"])); // a blue Lv.3 source (printed line)
        g.players[0].hand = vec!["BT18-037".into()];
        g.players[0].security = vec![sec("T-PLN"), sec("T-HS"), sec("T-PLN")];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()]; // §8-1-3 draw + Recovery
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["Cards[\"T-HS\"] 0..1"]);
    }

    // Q2960: inspect, decline taking a card, then shuffle without Recovery.
    #[test]
    fn digivolving_may_decline_search() {
        let reg = Registry::new(vec![&CARD, &SRC3, &HYBRID_SEC, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT18-037".into()];
        g.players[0].security = vec![sec("T-PLN"), sec("T-HS")];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().expect("mandatory private inspection");
        assert!(matches!(
            &decision.kind,
            DecisionKind::ChooseCards { min: 0, max: 1, .. }
        ));
        assert!(decision.prompt.inspection.is_some());
        assert_eq!(
            e.answer_choice(Answer::Indices(Vec::new())),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-HS"),
            "declined: [Hybrid] not added"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-HS"),
            "declined: [Hybrid] stays in security"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "declined: no Recovery — size unchanged"
        );
    }

    // Inherited [When Attacking]: with ≤7 hand cards, ＜Draw 1＞.
    #[test]
    fn inherited_draws_when_hand_small() {
        let reg = Registry::new(vec![&CARD, &HOST, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-037", "T-HOST"])); // Lobomon buried → inherited live
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into()];
        let hand_before = g.players[0].hand.len();
        let mut opp = inst(10, &["T-PLN"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].hand.len() > hand_before,
            "drew 1 (hand was ≤7)"
        );
    }

    #[test]
    fn printed_tamer_routes_accept_each_color_and_the_named_tamer() {
        let cases = [
            (&crate::cards::card_bt14_084::CARD, Some(3)),
            (&crate::cards::card_bt14_083::CARD, Some(3)),
            (&crate::cards::card_bt7_087::CARD, Some(2)),
            (&crate::cards::card_bt14_088::CARD, None),
        ];
        let mut defs = vec![&CARD];
        defs.extend(cases.iter().map(|(source, _)| *source));
        let reg = Registry::new(defs);
        for (source, cost) in cases {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[source.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![source.number.into(); 4];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                cost.is_some(),
                "printed Tamer eligibility for {}",
                source.number,
            );
            let Some(cost) = cost else { continue };
            let mut engine = Engine::new(g, &reg);
            let mut result = engine.act(action);
            for _ in 0..12 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let kind = &engine.decision().expect("decision").kind;
                let answer = match kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => crate::card_test_choices::first_complete_selection(kind),
                };
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            let committed = engine.committed();
            assert_eq!(
                committed.players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number),
            );
            assert_eq!(committed.memory, 10 - cost, "{}", source.number);
        }
    }
}
