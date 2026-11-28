//! P-041 Guilmon（ギルモン） — Digimon, red, Lv.3, DP 2000, play 3.
//! Rookie / Virus / 爬虫類型.
//! Digivolve: red Lv.2: Cost 0.
//! Effect: 【アタック時】≪1ドロー≫（自分のデッキからカードを1枚引く）
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-041",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::REPTILE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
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
            "[When Attacking] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
            "【攻擊時】《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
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
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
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
    fn attack<'a>(e: &mut Engine<'a>, r: &'a Registry, attacker: u32) {
        act(
            e,
            r,
            Action::Attack {
                attacker,
                target: crate::AttackTargetData::Player,
            },
        );
    }

    #[test]
    fn attacking_draws_exactly_one_without_trashing_a_hand_card() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[0].hand = vec![FILL.number.into()];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1);
        assert_eq!(e.committed().players[0].hand.len(), 2);
        assert!(e.committed().players[0].trash.is_empty());
        assert!(
            e.events()
                .iter()
                .any(|v| matches!(v, ClientEvent::EffectActivated { .. }))
        );
    }
    #[test]
    fn playing_and_inherited_attacks_do_not_draw() {
        let r = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert!(e.committed().players[0].hand.is_empty());
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[CARD.number, HOST.number])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1);
        assert!(e.committed().players[0].hand.is_empty());
    }
}
