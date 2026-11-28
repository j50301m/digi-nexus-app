//! P-059 Gammamon（ガンマモン） — Digimon, red, Lv.3, DP 3000, play 3.
//! Rookie / Virus / 角竜型.
//! Digivolve: red Lv.2: Cost 0.
//! Effect: none
//! Inherited: 【自分のターン】自分の「天ノ河宙」がいる間、このデジモンをDP+2000。
//! Security: none

use crate::card_query::catalog::p_059 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-059",
    name: "ガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::CERATOPSIAN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Persistent(0)],
        id: "inherited-1",
        registrations: &[],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] While you have a [Hiro Amanokawa] in play, this Digimon gets +2000 DP.",
            "【自分のターン】自分の「天ノ河宙」がいる間、このデジモンをDP+2000。",
            "【我方回合】場上存在我方的「天之河宙」時，此數碼寶貝的DP值+2000。",
            "【我方的回合】我方的场上存在“天河宙”期间，此数码宝贝的DP+2000。",
        ),
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                ctx.game.battle(ctx.controller).any(|i| {
                    ctx.game
                        .live_field_top(ctx.registry, &i.iid())
                        .is_some_and(|card| query::HIRO.matches(&card))
                })
            },
            grants: &[Modifier::Dp(2000)],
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
    fn only_inherited_own_exact_hiro_on_your_turn_grants_dp() {
        let r = registry();
        for (owner, tamer, turn, expected) in [
            (0, "BT8-086", 0, 8000),
            (1, "BT8-086", 0, 6000),
            (0, "BT1-085", 0, 6000),
            (0, "BT8-086", 1, 6000),
        ] {
            let mut g = game();
            g.turn = turn;
            g.players[0].battle = vec![inst(1, &[CARD.number, HOST.number])];
            g.players[owner].battle.push(inst(2, &[tamer]));
            let mut e = Engine::new(g, &r);
            assert_eq!(crate::effective_dp(e.committed(), &r, 1), expected);
            if turn == 0 {
                attack(&mut e, &r, 1);
            }
            assert_eq!(crate::effective_dp(e.committed(), &r, 1), expected);
        }
    }
    #[test]
    fn top_card_has_no_invented_main_effect() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &["BT8-086"])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1);
        assert_eq!(crate::effective_dp(e.committed(), &r, 1), 3000);
        assert_eq!(e.committed().players[0].deck.len(), 20);
    }
}
