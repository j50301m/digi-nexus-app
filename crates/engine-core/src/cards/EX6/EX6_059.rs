//! EX6-059 Barbamon（バルバモン） — Digimon / Purple / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Demon Lord] · [Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 4.
//! [Effect]
//!   ＜Scapegoat＞ (When this Digimon would be deleted other than by one of your effects, by deleting
//!     1 of your other Digimon, prevent that deletion.)
//!   [On Play] [When Digivolving] Trash 1 card in your opponent's hand without looking.
//!   [All Turns] [Once Per Turn] When your opponent's hand is trashed from, you may play 1 play cost
//!     10 or lower purple card from your trash without paying the cost. For each card in your
//!     opponent's hand, reduce this effect's play cost maximum by 1.
//! [Inherited] (none) / [Security] (none)
//!
//! Q&A:
//!   Q3799 — the played card MAY be a purple Tamer (any purple card, not just a Digimon).
//!   Q3800 — "for each card in your opponent's hand, reduce the play-cost maximum by 1": the cap is
//!     10 − (opponent's current hand count). If they hold 4, the cap is 6.
//!
//! - ＜Scapegoat＞ = `Property::Scapegoat` (§16-32, engine-fixed would-be-deleted-self prevention).
//! - box0 `[On Play] [When Digivolving]` (dual, ONE run): blind-trash 1 card from the opponent's
//!   hand — "without looking" ⇒ deterministic index 0 (the chooser can't tell positions apart; the
//!   trashed card becomes public), the BT14-075 idiom (`Op::TrashFromHand { player: opp, indices:
//!   [0] }`). No-op when the opponent's hand is empty. This SAME op routes through the §4-16-2 hand→
//!   trash choke, which fires the `Event::HandTrashedByEffect` that box1 reacts to (so Barbamon's own
//!   [On Play] chains into its own reactor once).
//! - box1 `[All Turns][Once Per Turn]` on `When::OpponentHandTrashedByEffect` (the opponent-side
//!   mirror — this side reacts when the OPPONENT's hand is trashed from): "you may play 1 purple card
//!   with play cost ≤ (10 − opp hand count) from your trash without paying the cost." A labeled yes/no
//!   gate, then a single mandatory labeled pick over the qualifying trash cards, free-played by its
//!   own card type (`Op::PlayCardFromZone { free }`). Inlined (NOT `play_one_card_from_zones_gated`,
//!   whose `accept` is a non-capturing `fn` that can't close over the runtime cap). Cap =
//!   `10.saturating_sub(opp_hand_len)` (Q3800); a cap < 0 is impossible after the saturating floor,
//!   and cap 0 still admits play-cost-0 purple cards. `[Once Per Turn]` = the effect's
//!   `once_per_turn` (burned only when the gate is offered & the play resolves — a no-candidate
//!   reaction returns `Outcome::Nothing` without consuming it, per the engine's OPT discipline).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_059::PLAY_GATE;
use crate::decision::prompt::catalog::ex6_059::PLAY_PICK;

/// `[On Play] [When Digivolving]`: blind-trash 1 card from the opponent's hand (index 0, "without
/// looking"). No-op when the opponent's hand is empty.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: opp,
        indices: vec![0],
    }]))
}

/// `[All Turns][Once Per Turn]` reactor to the OPPONENT's hand being trashed from: you may play 1
/// purple card (play cost ≤ 10 − opp hand count, Q3800) from your trash without paying the cost.
/// Inlined because the cap is dynamic (a non-capturing `fn` accept can't carry it).
fn opp_hand_trashed_free_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    // Q3800: cap = 10 − (opponent's CURRENT hand count), floored at 0.
    let opp_hand_len = ctx.game.hand_len(opp);
    let cap = 10i32.saturating_sub(opp_hand_len as i32);
    // Candidate purple cards in the trash whose EFFECTIVE (here printed — a trash card has no buffs)
    // play cost is ≤ cap. Q3799: any purple card (Digimon OR Tamer OR Option). A card with NO play
    // cost does NOT qualify (ruling 56 / Q843: "Digi-Egg cards don't have play costs, so they can't
    // be played" by a play-cost-bounded effect) — the same rule `CardFilter::max_play_cost` applies.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_colors().contains(&Color::Purple) && d.is_play_cost_at_most(cap)
            })
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        // Mandatory once opted in (the gate named the clause; this names the choice).
        let Some(&sel) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(sel).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-059",
    name: "バルバモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    properties: &[Property::Scapegoat],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash 1 card in your opponent's hand without looking.",
                "【登場時】【進化時】相手の手札を1枚見ないで破棄する。",
                "【登場時】【進化時】不查看對方手牌並廢除1張。",
                "【登场时】【进化时】不确认手牌内容而丢弃对方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your opponent's hand is trashed from, you may play 1 play cost 10 or lower purple card from your trash without paying the cost. For each card in your opponent's hand, reduce this effect's play cost maximum by 1.",
                "【お互いのターン】[ターンに1回]相手の手札が破棄されたとき、自分のトラッシュから、紫の登場コスト10以下のカード1枚をコストを支払わずに登場できる。相手の手札1枚ごとに、この効果の登場コスト上限-1。",
                "【雙方回合】［每回合1次］對方手牌被廢除時，從我方廢卡區中，1張紫色登場消耗值10以下的卡片不需耗費消耗值即可登場。對方每有1張手牌，此效果的登場消耗值上限-1。",
                "【双方的回合】[每回合1次]当对方的手牌被丢弃时，可以从我方的废弃区中，不支付费用登场1张登场费用不高于10的紫色卡牌。对方每持有1张手牌，此效果的登场费用上限-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        // [All Turns][Once Per Turn]: react to the OPPONENT's hand being trashed from → free-play a
        // purple trash card whose cost is within the (10 − opp hand) cap.
        Effect::new(
            When::OpponentHandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opp_hand_trashed_free_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A purple play-cost-6 Digimon in the trash — playable only while cap ≥ 6 (opp hand ≤ 4).
    static PURPLE6: CardDef = CardDef {
        number: "T-P6",
        name: "Purple6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A purple Tamer in the trash (Q3799: a Tamer is a legal target). Play cost 3.
    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Purple Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HAND: CardDef = CardDef {
        number: "T-OH",
        name: "Opp Hand Card",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &SRC5, &PURPLE6, &PURPLE_TAMER, &OPP_HAND])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [On Play] (effect index 0) off a from-hand play: the opponent's hand is blind-trashed and the
    // reactor's free-play resolves.
    #[test]
    fn on_play_blind_trashes_and_fires_the_reactor() {
        let reg = reg();
        let mut g = base();
        g.memory = 14;
        g.players[0].hand = vec!["EX6-059".into()];
        g.players[0].trash = vec!["T-P6".into()]; // a purple cost-6 card to free-play
        g.players[1].hand = vec!["T-OH".into(), "T-OH".into(), "T-OH".into()]; // 3 → trashed to 2
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the purple cost-6 card in the trash
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            2,
            "the opponent's hand was blind-trashed by 1 (3 → 2)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P6")),
            "the reactor free-played the purple card from the trash"
        );
        assert_eq!(
            c.memory,
            14 - 12,
            "only Barbamon's printed play cost was paid"
        );
    }

    // Barbamon's own [On Play] blind-trashes the opponent's hand, which fires its OWN reactor:
    // with opp hand = 3 (→ trashed to 2) the cap is 10 − 2 = 8, so the cost-6 purple card qualifies.
    // The reactor's free-play is exercised end-to-end via a REAL digivolve into Barbamon.
    #[test]
    fn own_on_play_fires_reactor_and_free_plays() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-059".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        g.players[0].trash = vec!["T-P6".into()]; // a purple cost-6 card to free-play
        g.players[1].hand = vec!["T-OH".into(), "T-OH".into(), "T-OH".into()]; // 3 → trashed to 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_play_gate = false;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone());
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (label.as_ref() == Some(&PLAY_GATE))
            {
                saw_play_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                _ if label.as_ref() == Some(&PLAY_GATE) => {
                    saw_play_gate = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&PLAY_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_play_gate, "the reactor's play gate was offered");
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            2,
            "opponent's hand blind-trashed by 1 (3 → 2)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i
                .stack()
                .last()
                .map(|t| t == "T-P6")
                .unwrap_or(false)),
            "the cost-6 purple card was free-played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-P6"),
            "it left the trash"
        );
    }

    // Revert-proof the Q3800 cap: with a LARGE opponent hand the cap drops BELOW the cost-6 card, so
    // it is NOT offered as a candidate. Opp hand = 8 → trashed to 7 → cap = 10 − 7 = 3 < 6.
    #[test]
    fn cap_excludes_too_expensive_when_opponent_hand_large() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-059".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        g.players[0].trash = vec!["T-P6".into()]; // cost 6 — only qualifies at cap ≥ 6
        // 8 opp hand cards → after the blind trash, 7 remain → cap = 3.
        g.players[1].hand = (0..8).map(|_| "T-OH".to_string()).map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_play_gate = false;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&PLAY_GATE)
            {
                saw_play_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_play_gate,
            "the cost-6 card is above the cap (3) → NO play gate offered"
        );
        assert!(
            c_trash_has(&e, "T-P6"),
            "the cost-6 card stays in the trash"
        );
    }

    // Q3799: a purple TAMER in the trash is a valid free-play target (cap high enough).
    #[test]
    fn purple_tamer_is_a_candidate() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-059".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        g.players[0].trash = vec!["T-PT".into()]; // a purple cost-3 Tamer
        g.players[1].hand = vec!["T-OH".into(), "T-OH".into()]; // 2 → 1 → cap 9
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                _ if label.as_ref() == Some(&PLAY_GATE) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&PLAY_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i
                .stack()
                .last()
                .map(|t| t == "T-PT")
                .unwrap_or(false)),
            "the purple Tamer was played from the trash (Q3799)"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-PT"),
            "the Tamer left the trash"
        );
    }

    fn c_trash_has(e: &Engine, num: &str) -> bool {
        e.committed().players[0].trash.iter().any(|t| t == num)
    }

    #[test]
    fn has_scapegoat_and_reactor() {
        assert!(CARD.properties.contains(&Property::Scapegoat));
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::OpponentHandTrashedByEffect && (e.uses_per_turn == 1))
        );
    }
}
