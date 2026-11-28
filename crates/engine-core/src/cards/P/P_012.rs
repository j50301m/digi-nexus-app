//! P-012 Tai Kamiya (V-Tamer)（八神太一（デジモンアドベンチャー Vテイマー01）） — tamer, blue, play 2.
//! Effect: 【メイン】名称に「ブイドラモン」を含む自分のデジモンがいるとき、このテイマーをレストさせることで、以下の効果から1つを発揮する。 ・≪1ドロー≫（自分のデッキからカードを1枚引く） ・このターンの間、自分のデジモン1体のDPを+1000する。
//! Inherited: none
//! Security: 【セキュリティ】このカードをコストを支払わずに登場させる。

use crate::card_query::catalog::p_012 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_012::*;
fn supports(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .iter()
        .any(|i| ctx.matches_name(i, &query::VEEDRAMON))
}
static MAIN: EffectStage = EffectStage::If {
    condition: |ctx, _| supports(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Choose {
            choose: |ctx, _| ctx.pick_mode_prompt(&[&MODE_DRAW, &MODE_DP], &MODE),
            branches: &[
                &EffectStage::Process(|ctx, _| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                }),
                &EffectStage::Process(|ctx, _| {
                    Ok(
                        match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? {
                            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                                iid,
                                delta: 1000,
                                duration: Duration::ThisTurn,
                            }]),
                            None => Outcome::Nothing,
                        },
                    )
                }),
            ],
        },
    }),
};
pub static CARD: CardDef = CardDef {
    number: "P-012",
    name: "八神太一（デジモンアドベンチャー Vテイマー01）",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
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
                "[Main] If you have a Digimon with [Veedramon] in its name, you may suspend this Tamer to activate one of the following effects: ・Trigger ＜Draw 1＞. (Draw 1 card from your deck.) ・1 of your Digimon gets +1000 DP for the turn.",
                "【メイン】名称に「ブイドラモン」を含む自分のデジモンがいるとき、このテイマーをレストさせることで、以下の効果から1つを発揮する。・≪1ドロー≫（自分のデッキからカードを1枚引く）・このターンの間、自分のデジモン1体のDPを+1000する。",
                "【主要】若場上存在我方名稱包含「V龍獸」的數碼寶貝，使此馴獸師休息，並發揮以下其中１種効果。・《1抽》（從我方的卡組中抽取1張卡片）・此回合內，我方1隻數碼寶貝的DP值+1000。",
                "【主要】当我方场上存在名称中包含“V龙兽”的数码宝贝时，可将此驯兽师转换为休息状态，并发动以下的1个效果。\n·《抽1张卡》（从我方的卡组上方抽取1张卡牌）\n·本回合中，我方的1只数码宝贝DP+1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用，登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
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
    fn paid_main_can_draw_or_give_dp_to_a_different_digimon() {
        let r = registry();
        for mode in [0, 1] {
            let mut g = game();
            g.players[0].battle = vec![
                inst(1, &[CARD.number]),
                inst(2, &["ST8-05"]),
                inst(3, &[FILL.number]),
            ];
            let mut e = Engine::new(g, &r);
            let a = Action::ActivateMain { iid: 1 };
            assert!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&a)
            );
            let mut s = e.act(a);
            while s == StepResult::AwaitDecision {
                let raw = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::YesNo => Answer::Bool(true),
                    DecisionKind::ChooseMode { .. } => Answer::Number(mode),
                    DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![3]),
                    other => panic!("unexpected {other:?}"),
                };
                s = answer(&mut e, &r, raw);
            }
            assert_eq!(s, StepResult::Idle);
            assert!(e.committed().players[0].battle[0].suspended);
            assert_eq!(e.committed().players[0].hand.len(), usize::from(mode == 0));
            assert_eq!(
                crate::effective_dp(e.committed(), &r, 3),
                if mode == 1 { 2000 } else { 1000 }
            );
        }
    }
    #[test]
    fn no_support_breeding_or_declined_payment_does_not_suspend_or_draw() {
        let r = registry();
        for (breeding, accept) in [(true, true), (false, false)] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            if breeding {
                g.players[0].breeding = vec![inst(2, &["ST8-05"])];
            } else {
                g.players[0].battle.push(inst(2, &["ST8-05"]));
            }
            let mut e = Engine::new(g, &r);
            let a = Action::ActivateMain { iid: 1 };
            if crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
            {
                execute(&mut e, &r, a, accept);
            }
            assert!(!e.committed().players[0].battle[0].suspended);
            assert!(e.committed().players[0].hand.is_empty());
        }
    }
    #[test]
    fn two_copies_each_pay_once_and_already_suspended_copy_cannot_pay_again() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(2, &[CARD.number]),
            inst(3, &["ST8-05"]),
        ];
        let mut e = Engine::new(g, &r);
        execute(&mut e, &r, Action::ActivateMain { iid: 1 }, true);
        execute(&mut e, &r, Action::ActivateMain { iid: 2 }, true);
        assert_eq!(e.committed().players[0].hand.len(), 2);
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&Action::ActivateMain { iid: 1 })
        );
    }
    #[test]
    fn real_security_check_plays_the_same_tamer_without_payment() {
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
            after["players"][0]["battle"][0]["stack"][0]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID"),
            before["players"][0]["security"][0]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID")
        );
        assert_eq!(e.committed().memory, -5);
        assert!(e.events().iter().any(|event|matches!(event,ClientEvent::Played{card,..} if card.card.as_deref()==Some(CARD.number))));
    }
    #[test]
    fn suspension_prohibition_cannot_be_paid_for_a_main_benefit() {
        static LOCK: CardDef = CardDef {
            number: "T-P12-SUSPEND-LOCK",
            name: "Synthetic suspension prohibition",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourInstanceMatching(|d, _| d.is_tamer()),
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Restrict(Restriction::Suspend)],
                },
            }],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &BASE, &LOCK]);
        let r = Registry::new(cards);
        let mut g = game();
        g.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(2, &["ST8-05"]),
            inst(3, &[LOCK.number]),
        ];
        let mut e = Engine::new(g, &r);
        let a = Action::ActivateMain { iid: 1 };
        if crate::legal_actions(e.committed(), &r)
            .unwrap()
            .contains(&a)
        {
            execute(&mut e, &r, a, true);
        }
        assert!(!e.committed().players[0].battle[0].suspended);
        assert!(e.committed().players[0].hand.is_empty());
    }
    #[test]
    fn formal_veedramon_text_search_freely_plays_this_physical_tamer() {
        let registry = crate::card_registry();
        let mut state = Game::new();
        state.phase = Phase::Main;
        state.turn_count = 2;
        state.memory = 6;
        state.ensure_next_iid(100);
        state.players[0].battle = vec![Instance::new(1, vec!["ST2-02".into()])];
        state.players[0].hand = vec!["BT22-022".into(), CARD.number.into()];
        for player in &mut state.players {
            player.deck = vec!["ST1-03".into(); 10];
            player.security = vec!["ST1-03".into(); 5];
        }
        let mut engine = Engine::new(state, &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        let selected_cid = before["players"][0]["hand"][1]["identity"]["cid"]
            .as_u64()
            .expect("physical hand Tamer");
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&action)
        );
        let mut step = engine.act(action);
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, &[CARD.number]);
                    Answer::Indices(vec![0])
                }
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::Confirm | DecisionKind::YesNo => Answer::Bool(true),
                other => panic!("unexpected formal text search: {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(engine.committed().memory, 4);
        let after = serde_json::to_value(engine.committed()).unwrap();
        let played = engine.committed().players[0]
            .battle
            .iter()
            .position(|instance| instance.stack_top().is_some_and(|card| card == CARD.number))
            .expect("the formally referenced Tamer must be played");
        assert_eq!(
            after["players"][0]["battle"][played]["stack"][0]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical played Tamer"),
            selected_cid
        );
        assert!(engine.events().iter().any(|event| matches!(event,
            ClientEvent::Played { card, .. } if card.card.as_deref() == Some(CARD.number))));
    }
}
