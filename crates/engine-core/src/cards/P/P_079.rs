//! P-079 Agumon（アグモン） — red Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Vaccine / 爬虫類型.
//! Digivolve: red Lv.2, cost 0.
//! Effect: [On Play] If you have a red Tamer, delete 1 of your opponent's Digimon with 3000 DP or less.
//! 【登場時】赤の自分のテイマーがいるとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_079::*;

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
    })
}
fn on_play(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-079",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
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
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] If you have a red Tamer, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【登場時】赤の自分のテイマーがいるとき、DP3000以下の相手のデジモン1体を消滅させる。",
            "【登場時】場上存在我方紅色馴獸師時，則消滅對方1隻DP值3000以下的數碼寶貝。",
            "【登场时】当我方的场上存在红色驯兽师时，消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(has_tamer)),
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
pub(crate) use tests::{
    act, answer, board, finish, idle_restore, inst, recolor_own_tamer, registry,
};

#[cfg(test)]
mod tests {
    use super::*;
    pub(crate) fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    pub(crate) fn board() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.ensure_next_iid(100);
        for p in &mut g.players {
            p.deck = vec!["ST1-03".into(); 16];
            p.security = vec!["ST1-03".into(); 5];
        }
        g
    }
    pub(crate) fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| (*c).into()).collect())
    }
    fn restored<'a>(e: &Engine<'a>, r: &'a Registry) -> Engine<'a> {
        Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap(),
            r,
        )
    }
    fn compare(l: &Engine<'_>, r: &Engine<'_>, registry: &Registry) {
        assert_eq!(
            serde_json::to_value(l.snapshot()).unwrap(),
            serde_json::to_value(r.snapshot()).unwrap()
        );
        assert_eq!(l.decision(), r.decision());
        assert_eq!(l.events(), r.events());
        assert_eq!(l.refusals(), r.refusals());
        assert_eq!(l.notes(), r.notes());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(l.game(), seat, registry).unwrap())
                    .unwrap(),
                serde_json::to_value(crate::player_view(r.game(), seat, registry).unwrap())
                    .unwrap()
            );
            assert_eq!(
                l.event_log().project(crate::EventViewer::Seat(seat)),
                r.event_log().project(crate::EventViewer::Seat(seat))
            );
            let left: Vec<_> = l
                .completed_steps()
                .iter()
                .map(|s| {
                    (
                        s.action.clone(),
                        s.actor,
                        s.turn_count,
                        s.events.project(crate::EventViewer::Seat(seat)),
                    )
                })
                .collect();
            let right: Vec<_> = r
                .completed_steps()
                .iter()
                .map(|s| {
                    (
                        s.action.clone(),
                        s.actor,
                        s.turn_count,
                        s.events.project(crate::EventViewer::Seat(seat)),
                    )
                })
                .collect();
            assert_eq!(left, right);
        }
    }
    pub(crate) fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) -> StepResult {
        assert!(
            crate::legal_actions(e.committed(), r).unwrap().contains(&a),
            "action must be legal: {a:?}"
        );
        let mut twin = restored(e, r);
        let result = e.act(a.clone());
        assert_eq!(twin.act(a), result);
        compare(e, &twin, r);
        result
    }
    pub(crate) fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        let mut twin = restored(e, r);
        compare(e, &twin, r);
        let selected = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let prefix = e.events().to_vec();
        let completed_before = e.completed_steps().len();
        let result = e.resume(selected.clone());
        assert_eq!(twin.resume(selected), result);
        compare(e, &twin, r);
        if result == StepResult::AwaitDecision && e.completed_steps().len() == completed_before {
            assert!(e.events().starts_with(&prefix));
        }
        result
    }
    pub(crate) fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut result: StepResult) {
        for _ in 0..96 {
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return;
            }
            let raw = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => Answer::Iids(
                    options
                        .iter()
                        .take(usize::from((*min).max(1).min(*max)))
                        .copied()
                        .collect(),
                ),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => Answer::Indices(
                    (0..options.len().min(usize::from((*min).max(1).min(*max)))).collect(),
                ),
                DecisionKind::ChooseGrouped { combos, .. } => {
                    Answer::Indices(combos.first().cloned().unwrap_or_default())
                }
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                DecisionKind::ChooseMode { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::Confirm | DecisionKind::YesNo => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            result = answer(e, r, raw);
        }
        panic!("decision sequence did not finish");
    }
    pub(crate) fn idle_restore(e: &Engine<'_>, r: &Registry) {
        assert!(e.decision().is_none());
        let completed: Vec<_> = e
            .completed_steps()
            .iter()
            .map(|s| s.events.clone())
            .collect();
        assert!(!completed.is_empty());
        let saved = restored(e, r);
        assert!(saved.events().is_empty());
        assert!(saved.completed_steps().is_empty());
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(saved.snapshot()).unwrap()
        );
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.committed(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(saved.committed(), seat, r).unwrap())
                    .unwrap()
            );
        }
        assert_eq!(
            completed,
            e.completed_steps()
                .iter()
                .map(|s| s.events.clone())
                .collect::<Vec<_>>()
        );
    }

    pub(crate) fn recolor_own_tamer<'a>(
        engine: &mut Engine<'a>,
        registry: &'a Registry,
        color: Color,
    ) {
        let mode = match color {
            Color::Red => 0,
            Color::Blue => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Black => 4,
            Color::Purple => 5,
            Color::White => panic!("Duskmon cannot choose white"),
        };
        let mut result = act(engine, registry, Action::PlayFromHand { player: 1, idx: 0 });
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let choice = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&2));
                    Answer::Iids(vec![2])
                }
                DecisionKind::ChooseMode { .. } => Answer::Number(mode),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                other => panic!("unexpected Duskmon question: {other:?}"),
            };
            result = answer(engine, registry, choice);
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            crate::effective_colors(engine.committed(), registry, 2),
            vec![color]
        );
        assert!(engine.events().iter().any(|event|matches!(event,ClientEvent::CardInfoChanged{card,colors,..} if card.iid==Some(2) && colors==&vec![color])));
        assert!(engine.events().iter().any(|event|matches!(event,ClientEvent::EffectActivated{source,owner:1,..} if source.card.as_deref()==Some("BT18-078"))));
        idle_restore(engine, registry);
        let result = act(engine, registry, Action::Pass);
        finish(engine, registry, result);
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(
            crate::effective_colors(engine.committed(), registry, 2),
            vec![color]
        );
        idle_restore(engine, registry);
    }
    #[test]
    fn red_tamer_gate_and_dp_threshold() {
        let r = registry();
        for (tamer, owner, deleted) in [
            ("ST1-12", 0, true),
            ("ST2-12", 0, false),
            ("ST1-12", 1, false),
        ] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[owner].battle.push(inst(2, &[tamer]));
            g.players[1]
                .battle
                .extend([inst(10, &["ST1-03"]), inst(11, &["ST1-05"])]);
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                !deleted
            );
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
            assert_eq!(e.committed().memory, 7);
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn no_tamer_or_no_valid_target_does_not_delete() {
        let r = registry();
        for tamer in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            if tamer {
                g.players[0].battle.push(inst(2, &["ST1-12"]));
            }
            g.players[1].battle.push(inst(10, &["ST1-05"]));
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            assert_eq!(e.committed().players[1].battle.len(), 1);
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn duskmon_current_tamer_color_controls_the_real_on_play_effect() {
        let r = registry();
        for (tamer, color, qualified) in [
            ("P-062", Color::Purple, false),
            ("BT2-090", Color::Red, true),
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(2, &[tamer]));

            let enemy = inst(20, &["ST1-03"]);
            g.players[1].battle.push(enemy);
            g.players[1].hand = vec!["BT18-078".into()];
            let mut e = Engine::new(g, &r);
            recolor_own_tamer(&mut e, &r, color);

            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });

            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[1]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 20),
                !qualified
            );
            idle_restore(&e, &r);
        }
    }
}
