//! P-011 Veedramon Zero（ブイドラモン ゼロ） — digimon, blue, play 6.
//! Champion / Vaccine / Lv.4 / DP 5000 / 幻竜型.
//! Digivolve: blue Lv.3: Cost 2.
//! Effect: 【アタック時】青の自分のテイマーがいるなら、自分のデッキの上から3枚破棄することで、このターンの間、このデジモンをDP+2000。
//! Inherited: 【アタック時】自分のトラッシュからデジタマカード以外のカード3枚を好きな順番でデッキの下に戻すことで、≪1ドロー≫（自分のデッキからカードを1枚引く）。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_011::*;
static ATTACK: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.game.battle(ctx.controller).any(|i| {
            ctx.game
                .live_field_top(ctx.registry, &i.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Blue))
        })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashOwnDeckTop { count: 3 }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(match ctx.self_iid.clone() {
                Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                    iid,
                    delta: 2000,
                    duration: Duration::ThisTurn,
                }]),
                None => Outcome::Nothing,
            })
        }),
    }),
};
static INHERITED: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| d.printed_card_type() != CardType::DigiEgg,
        count: CostCardCount::Exact(3),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "P-011",
    name: "ブイドラモン ゼロ",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(6),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    traits: &[TypeTrait::MYTHICAL_DRAGON],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a blue Tamer, you may trash the top 3 cards of your deck to give this Digimon +2000 DP for the turn.",
                "【アタック時】青の自分のテイマーがいるなら、自分のデッキの上から3枚破棄することで、このターンの間、このデジモンをDP+2000。",
                "【攻擊時】若場上存在我方藍色馴獸師，從我方卡組最上面廢除3張卡片，在這個回合，此數碼寶貝的DP值+2000。",
                "【攻击时】当我方的场上存在蓝色驯兽师时，可丢弃我方卡组最上方的3张卡牌，本回合中，此数码宝贝的DP+2000。",
            ),
        },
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
                "[When Attacking] You may place 3 non-Digi-Egg cards from your trash at the bottom of your deck in any order to activate ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】自分のトラッシュからデジタマカード以外のカード3枚を好きな順番でデッキの下に戻すことで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】從我方廢卡區中將3張數碼蛋卡以外的卡片，依任意順序放回卡組下面，並《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】可从我方废弃区中取出3张数码蛋以外的卡牌，自选顺序放回到卡组最下方后《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ATTACK,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED,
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
    fn top_three_cost_is_complete_optional_and_requires_own_blue_battle_tamer() {
        let r = registry();
        for (count, accept, owner, tamer, expected) in [
            (3, true, 0, "BT1-086", 7000),
            (3, false, 0, "BT1-086", 5000),
            (2, true, 0, "BT1-086", 5000),
            (3, true, 0, "BT1-085", 5000),
            (3, true, 1, "BT1-086", 5000),
        ] {
            let mut g = game();
            g.players[0].deck = vec![FILL.number.into(); count];
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            g.players[owner].battle.push(inst(2, &[tamer]));
            let mut e = Engine::new(g, &r);
            execute(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                accept,
            );
            assert_eq!(crate::effective_dp(e.committed(), &r, 1), expected);
            assert_eq!(
                e.committed().players[0].trash.len(),
                if expected == 7000 { 3 } else { 0 }
            );
        }
    }
    #[test]
    fn inherited_full_non_egg_return_is_public_and_rejects_partial_payment() {
        let r = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].deck = vec![FILL.number.into()];
        g.players[0].battle = vec![inst(1, &[CARD.number, HOST.number]), inst(2, &["P-048"])];
        g.players[0].trash = vec![
            FILL.number.into(),
            "ST2-13".into(),
            "BT1-085".into(),
            "ST1-01".into(),
        ];
        let mut e = Engine::new(g, &r);
        let before = serde_json::to_value(e.committed()).unwrap();
        let a = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        assert_eq!(e.act(a), StepResult::AwaitDecision);
        assert_eq!(
            answer(&mut e, &r, Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        let s = answer(&mut e, &r, Answer::Indices(vec![2, 0, 1]));
        drive(&mut e, &r, s, true);
        assert_eq!(e.committed().players[0].hand.len(), 1);
        assert_eq!(e.committed().players[0].deck.len(), 3);
        assert_eq!(e.committed().players[0].trash.len(), 1);
        assert_eq!(e.committed().players[0].trash[0].as_str(), "ST1-01");
        assert_eq!(e.committed().memory, 6);
        let after = serde_json::to_value(e.committed()).unwrap();
        let mut returned: Vec<_> = after["players"][0]["deck"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["identity"]["cid"].as_u64().unwrap())
            .collect();
        let mut expected: Vec<_> = before["players"][0]["trash"]
            .as_array()
            .unwrap()
            .iter()
            .take(3)
            .map(|c| c["identity"]["cid"].as_u64().unwrap())
            .collect();
        returned.sort_unstable();
        expected.sort_unstable();
        assert_eq!(returned, expected);
        assert!(e.events().iter().any(|event|matches!(event,ClientEvent::Moved{player:0,from:Zone::Trash,to:Zone::DeckBottom,cards,..} if cards.len()==3 && cards.iter().all(Option::is_none))));
        assert!(e.events().iter().any(|event|matches!(event,ClientEvent::Revealed{player:0,cards} if cards==&vec!["BT1-085".to_string(),FILL.number.to_string(),"ST2-13".to_string()])));
    }
    #[test]
    fn inherited_short_or_declined_cost_draws_nothing() {
        let r = registry();
        for (count, accept) in [(2, true), (3, false)] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[CARD.number, HOST.number])];
            g.players[0].trash = vec![FILL.number.into(); count];
            let mut e = Engine::new(g, &r);
            execute(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                accept,
            );
            assert!(e.committed().players[0].hand.is_empty());
            assert_eq!(e.committed().players[0].trash.len(), count);
        }
    }
    #[test]
    fn redirected_deck_card_does_not_fake_full_three_card_payment() {
        static REDIRECT: CardDef = CardDef {
            number: "T-P11-REDIRECT",
            name: "Synthetic deck redirect",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldTrashDeck,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Event::WouldTrashDeck { batch, .. } = &ctx.event else {
                            return Ok(Outcome::Nothing);
                        };
                        Ok(Outcome::replace(Replace::DeckTrash {
                            cards: batch.cards().first().cloned().into_iter().collect(),
                            destination: DeckTrashDestination::Hand,
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &BASE, &REDIRECT]);
        let r = Registry::new(cards);
        let mut g = game();
        g.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(2, &["BT1-086"]),
            inst(3, &[REDIRECT.number]),
        ];
        let mut e = Engine::new(g, &r);
        execute(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            true,
        );
        assert_eq!(crate::effective_dp(e.committed(), &r, 1), 5000);
        assert_eq!(e.committed().players[0].trash.len(), 2);
        assert_eq!(e.committed().players[0].hand.len(), 1);
    }
}
