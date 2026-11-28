//! BT14-040 Jijimon（ジジモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 11 / digivolve Yellow 3 from Lv.5
//!   / Mega / Vaccine
//! Traits: Ancient
//! [Effect]
//!   [On Play][When Digivolving] You may place 1 Tamer card from your hand on top of your security
//!     stack.
//!   [All Turns][Once Per Turn] When you play a Tamer, you may play 1 level 3 Digimon card from your
//!     hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - effect[0]/[1] the `[On Play][When Digivolving]` box (same run on both timings): a single optional
//!   "you may place 1 Tamer from your hand on top of your security stack" → labeled yes/no gate, then
//!   a labeled pick of a hand Tamer → `Op::PlaceHandCardOnSecurityTopFacedown` (top of own security,
//!   §3-1-3-5 face down). No hand Tamer ⇒ no offer.
//! - effect[2] `[All Turns][OPT]` `When::WhenTamerPlayed`: when YOU play a Tamer (`event.player ==
//!   controller`), you may play 1 Lv.3 Digimon from your hand free — `play_one_card_from_zones_gated`
//!   (a labeled yes/no gate then the pick). The shared helper's prompt fronts the gate.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_040::PLACE_GATE;
use crate::decision::prompt::catalog::bt14_040::PLACE_PICK;
use crate::decision::prompt::catalog::bt14_040::PLAY_GATE;

/// "a level 3 Digimon card".
fn level3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3)
}

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "you may place 1 Tamer card from your hand on top of your security stack" — optional.
    let tamers: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Tamer)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = tamers.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &PLACE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = tamers.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index,
                bottom: false,
                face_up: false,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "when YOU play a Tamer"
        }
        true
    })
}

fn on_tamer_played(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], level3_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT14-040",
    name: "ジジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANCIENT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may place 1 Tamer card from your hand on top of your security stack.",
                "【登場時】【進化時】自分の手札から、テイマーカード1枚を自分のセキュリティの上に置ける。",
                "【登場時】【進化時】從我方手牌中，可以將1張馴獸師卡放置在我方安全區上面。",
                "【登场时】【进化时】可以从我方的手牌中，将1张驯兽师卡牌置于我方的安防区最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When you play a Tamer, you may play 1 level 3 Digimon card from your hand without paying the cost.",
                "【お互いのターン】［ターンに1回］自分のテイマーが登場したとき、自分の手札から、Lv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］我方馴獸師登場時，從我方手牌中，1張Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方的驯兽师登场时，可以从我方的手牌中，不支付费用登场1张Lv.3的数码宝贝卡牌。",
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
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_tamer_played_trigger)),
                run: |ctx| on_tamer_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place a hand Tamer on top of your security stack.
    #[test]
    fn digivolve_places_tamer_on_security() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT14-040".into(), "T-TMR".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the Tamer went on top of security"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-TMR"),
            "the Tamer left the hand"
        );
    }

    // effects[0] [On Play] (a direct hand play, not a digivolution): places a hand Tamer on security.
    #[test]
    fn on_play_from_hand_places_tamer_on_security() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-040".into(), "T-TMR".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the Tamer went on top of security via the direct-play [On Play] box"
        );
    }

    // [All Turns]: when you play a Tamer, you may play a Lv.3 Digimon from hand for free.
    #[test]
    fn playing_a_tamer_lets_you_free_play_lv3() {
        let reg = Registry::new(vec![&CARD, &TAMER, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // deep so paying the Tamer cost doesn't flip the turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-040"]));
        g.players[0].hand = vec!["T-TMR".into(), "T-LV3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the Tamer
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV3")),
            "the Lv.3 Digimon was played from hand for free"
        );
    }
}
