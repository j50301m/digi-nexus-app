//! P-045 Kurisarimon（クリサリモン） — Digimon, black, Lv.4, DP 5000, play 4.
//! Champion / Unknown / 種族不明.
//! Digivolve: black Lv.3: Cost 2.
//! Effect: none
//! Inherited: 【お互いのターン】このデジモンと同じ名称の他の自分のデジモン全ては≪デコイ《黒》《白》≫（他の黒か白の自分のデジモンが相手の効果で消滅するとき、このデジモンを消滅させることで、その中の黒か白のデジモン1体は消滅しない）を得る。
//! Security: none

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-045",
    name: "クリサリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Champion,
    attribute: Attribute::Unknown,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::UNIDENTIFIED],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Persistent(0)],
        id: "inherited-1",
        registrations: &[],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] All of your other Digimon with the same name as this Digimon gain ＜Decoy (Black/White)＞. (When one of your other black or white Digimon would be deleted by an opponent's effect, you may delete this Digimon to prevent that deletion.)",
            "【お互いのターン】このデジモンと同じ名称の他の自分のデジモン全ては≪デコイ《黒》《白》≫（他の黒か白の自分のデジモンが相手の効果で消滅するとき、このデジモンを消滅させることで、その中の黒か白のデジモン1体は消滅しない）を得る。",
            "【雙方回合】與此數碼寶貝同名的我方其他數碼寶貝全體獲得《誘餌《黑》《白》》（我方其他黑色或白色數碼寶貝將因對方的效果而消滅時，消滅此數碼寶貝，使其中1隻黑色或白色數碼寶貝不會被消滅）。",
            "【双方的回合】我方所有与此数码宝贝名称相同的其他数码宝贝获得≪诱饵《黑》《白》≫（当我方其它黑色或白色数码宝贝因对方的效果将要被消灭时，可消灭此数码宝贝，并使其中的1只黑色或白色数码宝贝不会被消灭）效果。",
        ),
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourOtherSameName,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Decoy {
                colors: &[Color::Black, Color::White],
                traits: &[],
            })],
        },
    }],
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
    fn decoy_grant_excludes_carrier_and_opponent_and_updates_for_new_same_named_copy() {
        let r = registry();
        let kw = Property::Decoy {
            colors: &[Color::Black, Color::White],
            traits: &[],
        };
        let mut g = game();
        g.players[0].battle = vec![
            inst(1, &[CARD.number, "BT5-085"]),
            inst(2, &["BT5-085"]),
            inst(3, &["ST5-11"]),
        ];
        g.players[1].battle = vec![inst(10, &["BT5-085"])];
        g.players[0].hand = vec!["BT5-085".into()];
        let mut e = Engine::new(g, &r);
        assert!(!crate::has_keyword(e.committed(), &r, 1, kw));
        assert!(crate::has_keyword(e.committed(), &r, 2, kw));
        assert!(!crate::has_keyword(e.committed(), &r, 3, kw));
        assert!(!crate::has_keyword(e.committed(), &r, 10, kw));
        act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        let newest = e.committed().players[0].battle.last().unwrap().iid;
        assert!(crate::has_keyword(e.committed(), &r, newest, kw));
    }
    #[test]
    fn top_role_does_not_grant_decoy() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &[CARD.number])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1);
        assert!(!crate::has_keyword(
            e.committed(),
            &r,
            2,
            Property::Decoy {
                colors: &[Color::Black, Color::White],
                traits: &[]
            }
        ));
    }

    #[test]
    fn other_same_named_decoy_really_pays_to_save_black_or_white_from_opponent_effect() {
        let r = registry();
        for name in ["ST5-11", "BT5-085"] {
            let mut g = game();
            g.turn = 1;
            g.memory = -10;
            g.players[0].battle = vec![inst(1, &[CARD.number, name]), inst(2, &[name])];
            g.players[1].battle = vec![inst(10, &[FILL.number])];
            g.players[1].hand = vec!["ST1-16".into()];
            let mut e = Engine::new(g, &r);
            let a = Action::UseOption {
                player: 1,
                hand_idx: 0,
            };
            assert!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&a)
            );
            let mut s = e.act(a);
            while s == StepResult::AwaitDecision {
                let a = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::ChooseReaction { .. } => Answer::Number(0),
                    other => panic!("unexpected {other:?}"),
                };
                s = answer(&mut e, &r, a);
            }
            assert_eq!(s, StepResult::Idle);
            assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
            assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        }
    }
    #[test]
    fn battle_deletion_cannot_be_prevented_by_the_granted_decoy() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![
            inst(1, &[CARD.number, "ST5-11"]).with_suspended(true),
            inst(2, &["ST5-11"]),
        ];
        g.players[1].battle = vec![inst(10, &["BT5-085"])];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            },
        );
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 2));
    }
    #[test]
    fn granted_decoy_gate_identifies_its_real_payer_and_protected_target() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![
            inst(1, &[CARD.number, "BT5-084"]),
            inst(2, &["BT5-084"]),
            inst(3, &["BT5-084"]),
        ];
        g.players[1].battle = vec![inst(10, &[FILL.number])];
        g.players[1].hand = vec!["ST1-16".into()];
        let mut e = Engine::new(g, &r);
        let a = Action::UseOption {
            player: 1,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        assert_eq!(e.act(a), StepResult::AwaitDecision);
        assert_eq!(
            answer(&mut e, &r, Answer::Iids(vec![3])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind.selection_kind(),
            DecisionKind::YesNo | DecisionKind::Confirm
        ));
        let question = serde_json::to_value(e.decision().unwrap()).unwrap();
        assert_eq!(question["prompt"]["source"], serde_json::json!(CARD.number));
        assert_eq!(
            question["prompt"]["prevention"]["payer"]["iid"],
            serde_json::json!(2),
            "the P045 printed source is not the actual Decoy sacrifice"
        );
        assert_eq!(
            question["prompt"]["prevention"]["payer"]["card"],
            serde_json::json!("BT5-084")
        );
        assert_eq!(
            question["prompt"]["prevention"]["targets"],
            serde_json::json!([{"iid":3,"card":"BT5-084"}])
        );
        assert_eq!(
            question["prompt"]["prevention"]["choose_one"],
            serde_json::json!(true)
        );
        assert_eq!(question["prompt"]["source_iid"], serde_json::json!(2));
        assert_eq!(answer(&mut e, &r, Answer::Bool(false)), StepResult::Idle);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 3));
    }
    #[test]
    fn decoy_batch_gate_names_candidates_and_still_selects_one_after_payment() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![
            inst(1, &[CARD.number, "BT5-084"]),
            inst(2, &["BT5-084"]),
            inst(3, &["ST5-03"]),
            inst(4, &["ST5-02"]),
        ];
        g.players[1].hand = vec!["BT2-018".into()];
        let mut e = Engine::new(g, &r);
        let a = Action::PlayFromHand { player: 1, idx: 0 };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        assert_eq!(e.act(a), StepResult::AwaitDecision);
        let question = serde_json::to_value(e.decision().unwrap()).unwrap();
        assert_eq!(
            question["prompt"]["prevention"]["payer"]["iid"],
            serde_json::json!(2)
        );
        assert_eq!(
            question["prompt"]["prevention"]["choose_one"],
            serde_json::json!(true)
        );
        assert_eq!(
            question["prompt"]["prevention"]["targets"],
            serde_json::json!([{"iid":3,"card":"ST5-03"},{"iid":4,"card":"ST5-02"}])
        );
        assert_eq!(
            answer(&mut e, &r, Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind.selection_kind(),
            DecisionKind::ChooseDigimon { min: 1, max: 1, .. }
        ));
        let result = answer(&mut e, &r, Answer::Iids(vec![3]));
        finish(&mut e, &r, result);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 3));
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 || i.iid == 4)
        );
    }
    #[test]
    fn printed_guard_context_names_all_candidates_and_preserves_all_after_payment() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![
            inst(2, &["EX12-056"]),
            inst(3, &["ST5-03"]),
            inst(4, &["ST5-02"]),
        ];
        g.players[1].hand = vec!["BT2-018".into()];
        let mut e = Engine::new(g, &r);
        let a = Action::PlayFromHand { player: 1, idx: 0 };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        assert_eq!(e.act(a), StepResult::AwaitDecision);
        let question = serde_json::to_value(e.decision().unwrap()).unwrap();
        assert_eq!(question["prompt"]["source"], serde_json::json!("EX12-056"));
        assert_eq!(
            question["prompt"]["prevention"]["payer"]["iid"],
            serde_json::json!(2)
        );
        assert_eq!(
            question["prompt"]["prevention"]["choose_one"],
            serde_json::json!(false)
        );
        assert_eq!(
            question["prompt"]["prevention"]["targets"],
            serde_json::json!([{"iid":3,"card":"ST5-03"},{"iid":4,"card":"ST5-02"}])
        );
        let result = answer(&mut e, &r, Answer::Bool(true));
        finish(&mut e, &r, result);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 3));
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 4));
        let mut legacy = question["prompt"].clone();
        legacy.as_object_mut().unwrap().remove("prevention");
        assert!(
            serde_json::from_value::<DecisionPrompt>(legacy)
                .unwrap()
                .prevention
                .is_none()
        );
    }
}
