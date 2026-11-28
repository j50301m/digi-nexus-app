//! P-049 Phoenixmon（ホウオウモン） — Digimon, red, Lv.6, DP 11000, play 11.
//! Mega / Vaccine / 聖獣型.
//! Digivolve: red Lv.5: Cost 3.
//! Effect: 【進化時】自分のテイマーがいるとき、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。 【自分のターン】[ターンに1回]このデジモンがブロックされたとき、相手のセキュリティを上から1枚破棄する。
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
fn boost(ctx: &Ctx) -> RunResult {
    Ok(match ctx.self_iid.clone() {
        Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        }]),
        None => Outcome::Nothing,
    })
}
pub static CARD: CardDef = CardDef {
    number: "P-049",
    name: "ホウオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[TypeTrait::HOLY_BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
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
                "[When Digivolving] If you have a Tamer in play, this Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【進化時】自分のテイマーがいるとき、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【進化時】場上存在我方馴獸師時，在這個回合，此數碼寶貝可獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【进化时】当我方的场上存在驯兽师时，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon is blocked, trash the top card of your opponent's security stack.",
                "【自分のターン】[ターンに1回]このデジモンがブロックされたとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］此數碼寶貝遭到格擋時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当此数码宝贝被阻挡时，丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| boost(ctx),
            },
        ),
        Effect::new(
            When::WhenBlocked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: 1 - ctx.controller,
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
                crate::has_keyword(e.committed(), &r, 1, Property::SecurityAttack(1)),
                tamer
            );
        }
    }

    #[test]
    fn actual_block_trashes_one_security_and_declining_block_does_not() {
        let r = registry();
        for blocked in [true, false] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            g.players[1].battle = vec![inst(10, &["ST5-08"])];
            let mut e = Engine::new(g, &r);
            let a = Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            };
            assert!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&a)
            );
            let mut s = e.act(a);
            while s == StepResult::AwaitDecision {
                let a = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChooseDigimon { min: 0, .. } => {
                        Answer::Iids(if blocked { vec![10] } else { vec![] })
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    other => panic!("unexpected {other:?}"),
                };
                s = answer(&mut e, &r, a);
            }
            assert_eq!(s, StepResult::Idle);
            assert_eq!(e.committed().players[1].security.len(), 4);
            assert_eq!(e.events().iter().filter(|v|matches!(v,ClientEvent::EffectActivated{source,..} if source.card.as_deref()==Some(CARD.number))).count(),usize::from(blocked));
        }
    }

    #[test]
    fn real_rosemon_target_redirection_does_not_count_as_blocking() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(10, &["BT23-046"]).with_suspended(true)];
        let mut e = Engine::new(g, &r);
        let a = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        let mut s = e.act(a);
        while s == StepResult::AwaitDecision {
            let a = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![10]),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected {other:?}"),
            };
            s = answer(&mut e, &r, a);
        }
        assert_eq!(s, StepResult::Idle);
        assert_eq!(e.committed().players[1].security.len(), 5);
        assert!(!e.events().iter().any(|v|matches!(v,ClientEvent::EffectActivated{source,..} if source.card.as_deref()==Some(CARD.number))));
    }
}
