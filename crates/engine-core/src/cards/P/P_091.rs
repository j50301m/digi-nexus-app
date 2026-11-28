//! P-091 Saberdramon（セーバードラモン） — Digimon, red/purple, play 5.
//! Lv.4, DP 5000, Champion / Vaccine / 巨鳥型.
//! Digivolve: red/purple Lv.3: Cost 3.
//! Effect: ≪突進≫（このデジモンがアタックしたとき、アタックの対象を最もDPの高いアクティブ状態の相手のデジモン1体に変更できる)≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）
//! Inherited: 【消滅時】自分のトラッシュから、赤か紫のデジモンカード1枚を手札に戻す。
//! Security: none

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-091",
    name: "セーバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    play_cost: CardNumber::new(5),
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::GIANT_BIRD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Raid, Property::Retaliation],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keyword-raid",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞",
                "≪突進≫（このデジモンがアタックしたとき、アタックの対象を最もDPの高いアクティブ状態の相手のデジモン1体に変更できる)",
                "《突進》（此數碼寶貝攻擊時，可將攻擊對象變為對手1隻DP值最高活動狀態的數碼寶貝）",
                "《突进》（当此数码宝贝进行攻击时，可以将攻击对象变更为对方1只DP最高且处于活跃状态的数码宝贝）\n",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(1)],
            id: "keyword-retaliation",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Retaliation＞",
                "≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）",
                "《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）",
                "《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的对方数码宝贝）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[0],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Return 1 red or purple Digimon card from your trash to the hand.",
                "【消滅時】自分のトラッシュから、赤か紫のデジモンカード1枚を手札に戻す。",
                "【消滅時】從我方廢卡區中，將1張紅色或紫色數碼寶貝卡放回手牌。",
                "【消灭时】从我方的废弃区中，将1张红色或紫色数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let candidates: Vec<_> = ctx
                    .game
                    .trash(ctx.controller)
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| {
                        ctx.registry.get(id).is_some_and(|c| {
                            c.is_digimon_card()
                                && (c.has_color(Color::Red) || c.has_color(Color::Purple))
                        })
                    })
                    .map(|(i, c)| (i, c.clone()))
                    .collect();
                let picked = ctx.pick_from_cards_prompt(
                    candidates.iter().map(|(_, c)| c.clone()).collect(),
                    1,
                    1,
                    &crate::decision::prompt::catalog::p_091::RETURN_PICK,
                )?;
                let indices = picked
                    .iter()
                    .filter_map(|&p| candidates.get(p).map(|(index, _)| *index))
                    .collect();
                Ok(Outcome::Sequence(vec![Op::MoveToHand {
                    player: ctx.controller,
                    zone: CardZone::Trash,
                    indices,
                }]))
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
    fn raid_redirects_to_strongest_ready_opponent_and_retaliation_deletes_it() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(8, &[FILL.number]), inst(9, &[HOST.number])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, true);
        assert!(e.committed().players[0].battle.is_empty());
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(e.committed().players[1].battle[0].iid, 8);
        assert!(e.committed().players[0].hand.is_empty());
    }
    #[test]
    fn inherited_deletion_can_return_the_just_deleted_source_card() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[CARD.number, HOST.number]).with_suspended(true)];
        g.players[1].battle = vec![inst(9, &["P-090"])];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(1),
            },
            false,
        );
        assert_eq!(e.committed().players[0].hand, [CARD.number]);
        assert_eq!(e.committed().players[1].battle.len(), 1);
    }
    #[test]
    fn printed_red_or_purple_rookie_lines_accept_each_single_color() {
        let r = registry();
        for (source, valid) in [("ST1-03", true), ("ST6-03", true), ("ST2-03", false)] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![inst(1, &[source])];
            let mut e = Engine::new(g, &r);
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&action),
                valid
            );
            if valid {
                act(&mut e, &r, action, false);
                assert_eq!(e.committed().memory, 7);
                assert_eq!(
                    e.committed().players[0].battle[0].stack(),
                    [source, CARD.number]
                );
                assert_eq!(e.committed().players[0].hand.len(), 1);
                assert_eq!(e.committed().players[0].deck.len(), 19);
            }
        }
    }
}
