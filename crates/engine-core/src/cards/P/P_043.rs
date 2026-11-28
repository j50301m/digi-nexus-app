//! P-043 Kudamon（クダモン） — digimon, yellow, play 3.
//! Rookie / Vaccine / Lv.3 / DP 1000 / 聖獣型.
//! Digivolve: yellow Lv.2: Cost 0.
//! Effect: 【登場時】自分のトラッシュから、「スレイプモン」1枚をデッキの下に戻すことで、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。
//! Inherited: 【消滅時】このターンの間、相手のデジモン1体をDP-1000。
//! Security: none

use crate::card_query::catalog::p_043 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_043::*;
static PLAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| query::KENTAUROSMON.matches(&d),
        count: CostCardCount::Exact(1),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "P-043",
    name: "クダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    traits: &[TypeTrait::HOLY_BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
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
                "[On Play] You may return 1 [Kentaurosmon] from your trash to the bottom of your deck to trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【登場時】自分のトラッシュから、「スレイプモン」1枚をデッキの下に戻すことで、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
                "【登場時】從我方廢卡區中，將1張「八腳馬獸」放回卡組下面，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【登场时】可从我方的废弃区中将1张“斯雷普兽”放回到卡组最下方，并《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] 1 of your opponent's Digimon gets -1000 DP for the turn.",
                "【消滅時】このターンの間、相手のデジモン1体をDP-1000。",
                "【消滅時】此回合內，對方1隻數碼寶貝的DP值-1000。",
                "【消灭时】本回合中，对方1只数码宝贝的DP-1000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon_prompt(
                            Filter::opponent_digimon(),
                            false,
                            &DP_PICK,
                        )? {
                            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                                iid,
                                delta: -1000,
                                duration: Duration::ThisTurn,
                            }]),
                            None => Outcome::Nothing,
                        },
                    )
                },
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
    fn returning_the_only_kentaurosmon_can_recover_that_exact_physical_card() {
        let r = registry();
        let mut g = game();
        g.players[0].deck = vec![];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec!["BT3-043".into()];
        let mut e = Engine::new(g, &r);
        let before = serde_json::to_value(e.committed()).unwrap();
        execute(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 }, true);
        let after = serde_json::to_value(e.committed()).unwrap();
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(e.committed().players[0].security.len(), 6);
        assert_eq!(
            after["players"][0]["security"][5]["card"]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID"),
            before["players"][0]["trash"][0]["identity"]["cid"]
                .as_u64()
                .expect("physical card CID")
        );
    }
    #[test]
    fn declined_or_wrong_name_cost_never_recovers() {
        let r = registry();
        for (name, accept) in [("BT3-043", false), (FILL.number, true)] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].trash = vec![name.into()];
            let mut e = Engine::new(g, &r);
            execute(
                &mut e,
                &r,
                Action::PlayFromHand { player: 0, idx: 0 },
                accept,
            );
            assert_eq!(e.committed().players[0].security.len(), 5);
            assert_eq!(e.committed().players[0].trash.len(), 1);
        }
    }
    #[test]
    fn inherited_battle_deletion_reduces_an_opponent_but_top_deletion_does_not() {
        let r = registry();
        for inherited in [true, false] {
            let mut g = game();
            g.players[0].battle = vec![if inherited {
                inst(1, &[CARD.number, HOST.number])
            } else {
                inst(1, &[CARD.number])
            }];
            g.players[1].battle = vec![
                inst(10, &[FILL.number]),
                inst(11, &["BT5-085"]).with_suspended(true),
            ];
            let mut e = Engine::new(g, &r);
            execute(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(11),
                },
                true,
            );
            assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
            assert_eq!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                !inherited
            );
        }
    }
}
