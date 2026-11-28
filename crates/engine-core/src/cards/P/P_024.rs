//! P-024 Tai's Growing Up!（太一、おっきくなったね） — option, red, play 0.
//! Effect: 【メイン】自分の「八神太一」がいるとき、自分の「アグモン」1体をデッキの下に戻すことで、≪3ドロー≫（自分のデッキからカードを3枚引く）。そのデジモンの進化元は破棄する。
//! Inherited: none
//! Security: 【セキュリティ】このカードを手札に加える。

use crate::card_query::catalog::p_024 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_024::*;
fn controls(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_field_top(ctx.registry, &i.iid())
            .is_some_and(|d| query::TAMER.matches(&d))
    })
}
fn targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| ctx.matches_name(i, &query::DIGIMON))
        .collect()
}
static MAIN: EffectStage = EffectStage::If {
    condition: |ctx, _| controls(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnFieldToDeckBottom {
            may_decline: false,
            candidates: targets,
            prompt: &RETURN_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 3,
            }]))
        }),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "P-024",
    name: "太一、おっきくなったね",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    effect_texts: &[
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
                "[Main] If you have [Tai Kamiya] in play, you may place 1 of your [Agumon] cards at the bottom of its owner's deck to trigger ＜Draw 3＞. (Draw 3 cards from your deck.) Trash that Digimon's digivolution cards.",
                "【メイン】自分の「八神太一」がいるとき、自分の「アグモン」1体をデッキの下に戻すことで、≪3ドロー≫（自分のデッキからカードを3枚引く）。そのデジモンの進化元は破棄する。",
                "【主要】場上存在我方的「八神太一」時，將我方1隻「亞古獸」放回卡組下面，並《3抽》（從我方的卡組中抽取3張卡片）。廢除該數碼寶貝的進化元。",
                "【主要】当我方场上存在\"八神太一时\"，可将我方的1只\"亚古兽\"放回到卡组最下方，并《抽3张卡》（从我方卡组上方抽取3张卡牌）。丢弃该数码宝贝的所有进化源。",
            ),
        },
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
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    // Artificial support cards isolate the authored effect while public actions execute normally.
    static FILL: CardDef = CardDef {
        number: "T-P-LATE-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-P-LATE-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-P-PAY-BASE",
        name: "Base",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &BASE]);
        Registry::new(cards)
    }
    fn inst(iid: u32, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.committed(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.committed(), seat, r).unwrap())
                    .unwrap()
            );
        }
        *e = restored;
        result
    }
    fn drive<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult, accept: bool) {
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let raw =
                if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) && !accept {
                    Answer::Optional(None)
                } else {
                    match e.decision().unwrap().kind.selection_kind() {
                        DecisionKind::Confirm => Answer::Bool(true),
                        DecisionKind::YesNo => Answer::Bool(accept),
                        DecisionKind::ChooseMode { .. } => Answer::Number(0),
                        DecisionKind::ChoosePendingEffect { options } => {
                            Answer::Number(options.len() as i32)
                        }
                        DecisionKind::ChooseCards { min, .. } => {
                            Answer::Indices((0..usize::from(*min)).collect())
                        }
                        DecisionKind::ChooseDigimon { options, min, .. } => {
                            Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                        }
                        DecisionKind::OrderCards {
                            selected,
                            constraints,
                            ..
                        } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                        other => panic!("unexpected {other:?}"),
                    }
                };
            step = answer(e, r, raw);
        }
        panic!("did not finish: {:?}", e.decision());
    }
    fn execute<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action, accept: bool) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        drive(e, r, s, accept);
    }

    #[test]
    fn real_exact_agumon_return_pays_draw_three_and_rule_trashes_every_source() {
        let r = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle = vec![
            inst(1, &["BT1-085"]),
            inst(2, &[FILL.number, BASE.number, "ST1-03"]),
        ];
        let mut e = Engine::new(g, &r);
        let before = serde_json::to_value(e.committed()).unwrap();
        execute(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            true,
        );
        let after = serde_json::to_value(e.committed()).unwrap();
        assert_eq!(
            after["players"][0]["deck"][0]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID"),
            before["players"][0]["battle"][1]["stack"][2]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID")
        );
        assert_eq!(e.committed().players[0].hand.len(), 3);
        assert_eq!(e.committed().players[0].deck.len(), 18);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        let trash = e.committed().players[0]
            .trash
            .iter()
            .map(|c| c.as_str())
            .collect::<Vec<_>>();
        assert!(trash.contains(&FILL.number));
        assert!(trash.contains(&BASE.number));
        assert!(trash.contains(&CARD.number));
        let trash_ids: Vec<_> = after["players"][0]["trash"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["identity"]["cid"].as_u64().unwrap())
            .collect();
        for position in 0..2 {
            assert!(trash_ids.contains(&before["players"][0]["battle"][1]["stack"][position]["card"]["identity"]["cid"].as_u64().unwrap()));
        }
        assert_eq!(e.committed().memory, 5);
    }
    #[test]
    fn wrong_exact_names_or_declined_cost_move_nothing_and_draw_nothing() {
        let r = registry();
        for (tamer, digimon, accept) in [
            ("BT1-085", "ST1-03", false),
            ("P-012", "ST1-03", true),
            ("BT1-085", "BT2-055", true),
            (FILL.number, "ST1-03", true),
        ] {
            let mut g = game();
            g.memory = 5;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![
                inst(1, &[FILL.number]),
                inst(2, &[tamer]),
                inst(3, &[digimon]),
            ];
            let mut e = Engine::new(g, &r);
            execute(
                &mut e,
                &r,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                accept,
            );
            assert!(e.committed().players[0].hand.is_empty());
            assert_eq!(e.committed().players[0].battle.len(), 3);
            assert_eq!(e.committed().players[0].deck.len(), 20);
        }
    }
    #[test]
    fn a_return_immune_exact_agumon_cannot_pay_the_by_cost() {
        static IMMUNE: CardDef = CardDef {
            number: "T-P24-IMMUNE",
            name: "アグモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Immune(Immunity::ReturnByEffects)],
                },
            }],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &BASE, &IMMUNE]);
        let r = Registry::new(cards);
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle = vec![inst(1, &["BT1-085"]), inst(2, &[IMMUNE.number])];
        let mut e = Engine::new(g, &r);
        execute(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            true,
        );
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert_eq!(e.committed().players[0].deck.len(), 20);
    }
    #[test]
    fn security_returns_the_same_physical_option_without_main_payment() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -5;
        g.players[1].battle = vec![inst(10, &[HOST.number])];
        g.players[0].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let before = serde_json::to_value(e.committed()).unwrap();
        execute(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            false,
        );
        let after = serde_json::to_value(e.committed()).unwrap();
        assert_eq!(
            after["players"][0]["hand"][0]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID"),
            before["players"][0]["security"][0]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID")
        );
        assert_eq!(e.committed().players[0].hand.len(), 1);
    }
}
