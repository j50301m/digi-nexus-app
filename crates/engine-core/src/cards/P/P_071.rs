//! P-071 Impmon（インプモン） — Digimon, purple, play 3.
//! Lv.3, DP 2000, Rookie / Virus / 小悪魔型.
//! Digivolve: purple Lv.2: Cost 0.
//! Effect: 【セキュリティ】バトル終了時、自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-071",
    name: "インプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    form: Form::Rookie,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::EVIL],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
            "[Security] At the end of the battle, you may play 1 purple level 3 Digimon card from your trash without paying its memory cost. Then, add this card to its owner’s hand.",
            "【セキュリティ】バトル終了時、自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
            "【安全區】對戰結束時，從我方廢卡區中，1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
            "【安防】当战斗结束时，可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。此后，此卡牌加入手牌。",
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
                let picked = ctx.for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_zone_cards_prompt(
                        ctx.controller,
                        CardZone::Trash,
                        CardFilter::any()
                            .card_type(CardType::Digimon)
                            .color(Color::Purple)
                            .min_level(3)
                            .max_level(3),
                        0,
                        1,
                        &crate::decision::prompt::catalog::p_071::PLAY_PICK,
                    ),
                )?;
                let mut ops = Vec::new();
                if let Some(index) = picked.first().copied() {
                    ops.push(Op::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Trash,
                        index,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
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
    fn purple_rookie_trash_play_is_optional_and_security_card_returns() {
        let r = registry();
        for (target, accept, played) in [
            (FILL.number, true, true),
            (FILL.number, false, false),
            (HOST.number, true, false),
        ] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            g.players[1].security = vec![CARD.number.into()];
            g.players[1].trash = vec![target.into()];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, accept);
            assert_eq!(e.committed().players[1].battle.len(), usize::from(played));
            assert_eq!(e.committed().players[1].trash.len(), usize::from(!played));
            assert_eq!(e.committed().players[1].hand, [CARD.number]);
            assert_eq!(e.committed().memory, 10);
        }
    }
    #[test]
    fn checked_impmon_is_not_yet_in_trash_during_its_play_process() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        g.players[1].security = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1, true);
        assert!(e.committed().players[1].battle.is_empty());
        assert!(e.committed().players[1].trash.is_empty());
        assert_eq!(e.committed().players[1].hand, [CARD.number]);
    }
    #[test]
    fn free_trash_play_keeps_on_play_and_play_lock_still_allows_self_return() {
        let r = registry();
        for blocked in [false, true] {
            let mut g = game();
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            if blocked {
                g.players[0].battle.push(inst(9, &["BT9-047"]));
            }
            g.players[1].security = vec![CARD.number.into()];
            g.players[1].trash = vec!["ST6-04".into(), "ST6-15".into()];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, true);
            assert_eq!(e.committed().players[1].battle.len(), usize::from(!blocked));
            assert!(
                e.committed().players[1]
                    .hand
                    .iter()
                    .any(|c| c == CARD.number)
            );
            assert_eq!(
                e.committed().players[1].hand.len(),
                if blocked { 1 } else { 2 }
            );
            assert_eq!(
                e.committed().players[1].hand.iter().any(|c| c == "ST6-15"),
                !blocked
            );
            assert_eq!(
                e.committed().players[1].trash.len(),
                if blocked { 2 } else { 0 }
            );
        }
    }
}
