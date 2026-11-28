//! BT18-011 Agunimon（アグニモン） — Digimon / Red·Purple / Lv.4 / DP 5000 / play 5 / Hybrid / Variable / [Wizard].
//! Digivolve: Red/Purple Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] [Takuya Kanbara]: Cost 2/[BurningGreymon]: Cost 0
//!         [When Digivolving] You may return 1 card with the [Hybrid] or [Ten Warriors] trait or 1
//!         Tamer card with inherited effects from your trash to the hand.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q2913/Q2914/Q2915/Q6574-Q6576 — the spirit "digivolve from a [Takuya Kanbara]" digivolves from
//!      the Tamer AS-IS (the Tamer is not treated as a Digimon; "when a Digimon would/does digivolve"
//!      don't trigger, and a "Digimon can't digivolve" lock doesn't block it). A digivolution bonus
//!      draw still happens. It can't attack the turn it's played onto. The Tamer placed underneath IS
//!      a digivolution card (trashed when the Digimon leaves; the Digimon gains the Tamer's INHERITED
//!      effects but NOT its [Security] effects).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_011::RETURN_GATE;
use crate::decision::prompt::catalog::bt18_011::RETURN_PICK;

/// "1 card with the [Hybrid] or [Ten Warriors] trait OR 1 Tamer card with inherited effects".
fn return_candidate(d: LiveCard<'_>) -> bool {
    (crate::card_query::catalog::bt18_011::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_011::TRAIT_EXACT_2.matches(&d))
        || tamer_with_inherited(d)
}

/// "a Tamer card with inherited effects" (Q2717 idiom): a Tamer carrying ≥1 INHERITED-scoped box; a
/// `[Security]`-only Tamer is excluded.
fn tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(return_candidate))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // OPTIONAL "you may" → labeled yes/no gate, skipped on empty candidates.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(trash_idx, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-011",
    name: "アグニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // "Red/Purple Lv.3: Cost 3" = TWO single-colour OR lines (§4-24).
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
        // [Special Digivolution Condition] [Digivolve] [BurningGreymon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ヴリトラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[
        SpiritEvolution {
            names: &["神原拓也"],
            cost: SpiritCost::Memory(2),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Red),
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Purple),
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
    ],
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
            "[When Digivolving] You may return 1 card with the [Hybrid] or [Ten Warriors] trait or 1 Tamer card with inherited effects from your trash to the hand.",
            "【進化時】自分のトラッシュから、特徴に「ハイブリッド体」/「十闘士」を持つカードか進化元効果を持つテイマーカード1枚を手札に戻せる。",
            "【進化時】從我方廢卡區中，可將1張擁有「混合體」/「十鬥士」特徵的卡片或持有進化元效果的馴獸師卡放回手牌。",
            "【进化时】可以从我方的废弃区中，将1张拥有“混合体”/“十斗士”特征的卡牌或1张拥有进化源效果的驯兽师卡牌放回到手牌中。",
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

    static TAKUYA: CardDef = CardDef {
        number: "T-TK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID_TRASH: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // E2 name-keyed spirit: Agunimon digivolves from hand onto a [Takuya Kanbara] for a fixed cost 2.
    #[test]
    fn spirit_evolves_onto_takuya_cost_2() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"])); // a [Takuya Kanbara] Tamer
        g.players[0].hand = vec!["BT18-011".into()];
        g.players[0].deck = vec!["T-R3".into()]; // §8-1-3 draw
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("decision").kind.selection_kind() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(false)),
            }; // decline the optional trash-return
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stacked = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            stacked.and_then(|i| i.stack_top()).map(String::as_str),
            Some("BT18-011"),
            "Agunimon spirit-evolved onto the Takuya Tamer"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before - 2,
            "the spirit cost was 2"
        );
    }

    // [When Digivolving]: return a [Hybrid] card from the trash to the hand.
    #[test]
    fn when_digivolving_returns_hybrid_from_trash() {
        let reg = Registry::new(vec![&CARD, &HYBRID_TRASH, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R3"])); // a Red Lv.3 source
        g.players[0].hand = vec!["BT18-011".into()];
        g.players[0].deck = vec!["T-R3".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["T-HYB".into()];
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
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "[Hybrid] returned from trash to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-HYB"),
            "left the trash"
        );
    }

    // Inherited [Your Turn] +2000 DP on the carrier (on YOUR turn only). Agunimon is a digivolution
    // card under a top Digimon (stack [bottom … top]).
    #[test]
    fn inherited_plus_2000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-011", "T-CAR"]));
        // p0's turn → +2000.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000 + 2000,
            "[Your Turn] +2000 on your turn"
        );
        // p1's turn → no buff.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "no buff on the opponent's turn"
        );
    }

    #[test]
    fn printed_tamer_routes_accept_each_color_and_the_named_tamer() {
        let cases = [
            (&crate::cards::card_bt14_082::CARD, Some(3)),
            (&crate::cards::card_bt14_087::CARD, Some(3)),
            (&crate::cards::card_bt7_085::CARD, Some(2)),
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

    #[test]
    fn red_purple_tamer_has_one_ordinary_route_not_two_color_choices() {
        let hiro = &crate::cards::card_bt21_080::CARD;
        let reg = Registry::new(vec![&CARD, hiro]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[hiro.number]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![hiro.number.into(); 2];
        let mut engine = Engine::new(g, &reg);
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 7);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert_eq!(
            engine.committed().players[0].hand,
            vec![hiro.number.to_string()]
        );
    }

    #[test]
    fn takuya_can_choose_the_named_or_ordinary_tamer_cost() {
        let takuya = &crate::cards::card_bt7_085::CARD;
        let reg = Registry::new(vec![&CARD, takuya]);
        for (choice, cost) in [(0, 2), (1, 3)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[takuya.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![takuya.number.into(); 2];
            let mut engine = Engine::new(g, &reg);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
                StepResult::AwaitDecision,
            );
            let decision = engine.decision().expect("two printed Tamer routes");
            assert_eq!(decision.prompt.intent, crate::PickIntent::DigivolveCost);
            assert!(matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseMode { labels, .. } if labels.len() == 2
            ));
            let mut engine = Engine::restore(engine.snapshot(), &reg);
            assert_eq!(
                engine.answer_choice(Answer::Number(choice)),
                StepResult::Idle
            );
            let committed = engine.committed();
            assert_eq!(committed.memory, 10 - cost);
            assert_eq!(
                committed.players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number),
            );
            assert_eq!(committed.players[0].hand, vec![takuya.number.to_string()]);
        }
    }
}
