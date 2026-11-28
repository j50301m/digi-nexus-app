//! P-054 Seraphimon（セラフィモン） — Digimon, yellow, Lv.6, DP 11000, play 12.
//! Mega / Vaccine / 熾天使型 / 三大天使.
//! Digivolve: yellow Lv.5: Cost 4.
//! Effect: 【進化時】自分のテイマーがいるとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。 【消滅時】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;

fn own_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer())
    })
}

pub static CARD: CardDef = CardDef {
    number: "P-054",
    name: "セラフィモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    traits: &[TypeTrait::SERAPH, TypeTrait::THREE_GREAT_ANGELS],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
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
                "[When Digivolving] If you have a Tamer in play, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【進化時】自分のテイマーがいるとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【進化時】場上存在我方馴獸師時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【进化时】当我方的场上存在驯兽师时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【消滅時】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）",
                "【消滅時】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）",
                "【消灭时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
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
                condition: Some(EffectCondition::AtActivation(own_tamer)),
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }]))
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
    fn registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST]);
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
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let a = if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    DecisionKind::ChooseCards { min, .. } => {
                        Answer::Indices((0..usize::from(*min)).collect())
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                    }
                    DecisionKind::ChooseGrouped { .. } => Answer::Indices(vec![0]),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(false),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected {other:?}"),
                }
            };
            step = answer(e, r, a);
        }
        panic!("did not finish: {:?}", e.decision());
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s);
    }

    #[test]
    fn digivolution_requires_own_live_tamer() {
        let r = registry();
        for tamer in [true, false] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            if tamer {
                g.players[0].battle.push(inst(2, &["BT1-085"]));
            }
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            assert_eq!(
                e.committed().players[0].security.len(),
                if tamer { 6 } else { 5 }
            );
        }
    }

    #[test]
    fn battle_deletion_recovers_without_any_tamer() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(10, &["BT1-083"]).with_suspended(true)];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        assert!(e.committed().players[0].battle.is_empty());
        assert_eq!(e.committed().players[0].security.len(), 6);
        assert_eq!(e.committed().players[0].deck.len(), 19);
    }
}
