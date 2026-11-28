//! P-066 Huckmon（ハックモン） — Digimon, red, play 3.
//! Lv.3, DP 2000, Rookie / Data / 小竜型.
//! Digivolve: red Lv.2: Cost 0.
//! Effect: 【セキュリティ】バトル終了時、DP4000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったなら、≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、このカードを手札に加える。
//! Inherited: none
//! Security: none
//! Q4170/Q4845: Add this card to the hand even when no opponent Digimon is deleted.

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-066",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MINI_DRAGON],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
            "[Security] At the end of the battle, delete 1 of your opponent's Digimon with 4000 DP or less. If no Digimon was deleted by this effect, ＜Draw 1＞. (Draw 1 card from your deck.) Then, add this card to its owner’s hand.",
            "【セキュリティ】バトル終了時、DP4000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったなら、≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、このカードを手札に加える。",
            "【安全區】對戰結束時，消滅對方1隻DP值4000以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，《1抽》（從我方的卡組中抽取1張卡片）。之後，將這張卡片加入手牌。",
            "【安防】当战斗结束时，消灭对方1只DP不高于4000的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，此卡牌加入手牌。",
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
                    Filter::opponent_digimon()
                        .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
                    false,
                    &crate::decision::prompt::catalog::p_066::DELETE_PICK,
                )?;
                let Some(iid) = target else {
                    return Ok(Outcome::Sequence(vec![
                        Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                        Op::ReturnThisSecurityCard,
                    ]));
                };
                Ok(Outcome::then_sequence(
                    vec![Op::Delete { iid: iid.clone() }],
                    move |ctx, applied| {
                        let mut ops = Vec::new();
                        if !applied.deleted(iid) {
                            ops.push(Op::Draw {
                                player: ctx.controller,
                                n: 1,
                            });
                        }
                        ops.push(Op::ReturnThisSecurityCard);
                        Ok(Outcome::Sequence(ops))
                    },
                ))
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

    static PROTECTED: CardDef = CardDef {
        number: "T-GHOST-PROTECTED",
        name: "Protected",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::DeletionByEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn post_battle_actual_deletion_controls_draw_and_self_always_returns() {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &PROTECTED]);
        let r = Registry::new(cards);
        for (target, deleted, draw) in [
            (FILL.number, true, 0),
            (HOST.number, false, 1),
            (PROTECTED.number, false, 1),
        ] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[HOST.number]), inst(9, &[target])];
            g.players[1].security = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, false);
            assert_eq!(
                e.committed().players[0].battle.iter().any(|i| i.iid == 9),
                !deleted
            );
            assert_eq!(e.committed().players[1].hand.len(), draw + 1);
            assert!(
                e.committed().players[1]
                    .hand
                    .iter()
                    .any(|c| c == CARD.number)
            );
            assert_eq!(e.committed().players[1].deck.len(), 20 - draw);
        }
    }
    #[test]
    fn security_battle_can_delete_attacker_before_unconditional_return() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[FILL.number])];
        g.players[1].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, false);
        assert!(e.committed().players[0].battle.is_empty());
        assert!(
            e.committed().players[1]
                .hand
                .iter()
                .any(|c| c == CARD.number)
        );
        assert_eq!(e.committed().players[1].hand.len(), 2);
    }
}
