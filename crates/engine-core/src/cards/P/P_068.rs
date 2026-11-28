//! P-068 Herissmon（エリスモン） — Digimon, yellow, play 3.
//! Lv.3, DP 2000, Rookie / Data / 哺乳類型.
//! Digivolve: yellow Lv.2: Cost 0.
//! Effect: 【セキュリティ】バトル終了時、このターンの間、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。その後、このカードを手札に加える。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-068",
    name: "エリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MAMMAL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-1",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, 1 of your opponent's Digimon gains ＜Security Attack -1＞ for the turn. (This Digimon checks 1 fewer security cards.) Then, add this card to its owner’s hand.",
            "【セキュリティ】バトル終了時、このターンの間、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。その後、このカードを手札に加える。",
            "【安全區】對戰結束時，在這個回合，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認安全區的張數-1）。之後，將這張卡片加入手牌。",
            "【安防】当战斗结束时，本回合中，给予对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。此后，此卡牌加入手牌",
        ),
    }],
    effects: &[Effect::new(
        When::SecurityEndOfBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon(),
                    false,
                    &crate::decision::prompt::catalog::p_068::PICK,
                )?;
                let mut ops = Vec::new();
                if let Some(iid) = target {
                    ops.push(Op::GrantKeyword {
                        targets: vec![iid],
                        keyword: Kw::SecurityAttack(-1),
                        duration: Duration::ThisTurn,
                    });
                }
                ops.push(Op::ReturnThisSecurityCard);
                Ok(Outcome::Sequence(ops))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-GHOST-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-GHOST-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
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
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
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
        assert!(e.decision().unwrap().is_explained());
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let mut twin = Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap(),
            r,
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                serde_json::to_value(e.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap(),
                serde_json::to_value(twin.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap()
            );
        }
        let s = e.resume(a.clone());
        assert_eq!(twin.resume(a), s);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(twin.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(twin.events()).unwrap()
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
        }
        s
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut s: StepResult, accept: bool) {
        for _ in 0..80 {
            if s != StepResult::AwaitDecision {
                assert_eq!(s, StepResult::Idle);
                return;
            }
            let d = e.decision().unwrap();
            let raw = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::ChooseCards { min, .. } => Answer::Indices(
                        (0..usize::from(if accept && *min == 0 { 1 } else { *min })).collect(),
                    ),
                    DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                        options
                            .iter()
                            .take(usize::from(if accept && *min == 0 { 1 } else { *min }))
                            .copied()
                            .collect(),
                    ),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(accept),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected decision {other:?}"),
                }
            };
            s = answer(e, r, raw);
        }
        panic!("resolution did not finish");
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action, accept: bool) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s, accept);
    }
    fn attack<'a>(e: &mut Engine<'a>, r: &'a Registry, attacker: crate::Iid, accept: bool) {
        act(
            e,
            r,
            Action::Attack {
                attacker,
                target: crate::AttackTargetData::Player,
            },
            accept,
        );
    }

    #[test]
    fn post_battle_effect_targets_opponent_and_returns_security_card() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[HOST.number]), inst(9, &[FILL.number])];
        g.players[1].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let action = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&action)
        );
        let mut s = e.act(action);
        while s == StepResult::AwaitDecision {
            let d = e.decision().unwrap();
            if matches!(d.kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options.contains(&9))
            {
                s = answer(&mut e, &r, Answer::Iids(vec![9]));
            } else {
                finish(&mut e, &r, s, false);
                break;
            }
        }
        assert!(crate::has_keyword(
            e.committed(),
            &r,
            9,
            Property::SecurityAttack(-1)
        ));
        assert_eq!(e.committed().players[1].hand, [CARD.number]);
    }
    #[test]
    fn no_surviving_opponent_still_returns_security_card() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[FILL.number])];
        g.players[1].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, false);
        assert!(e.committed().players[0].battle.is_empty());
        assert_eq!(e.committed().players[1].hand, [CARD.number]);
    }
}
