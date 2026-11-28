//! EX4-032 Terriermon（テリアモン） — Digimon / Green / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine / [Beast].
//! Digivolve: Green Lv.2: Cost 0.
//! Effect:
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 2-color green card and 1 Tamer card with
//!     [Henry Wong] in its name among them to your hand. Place the rest at the bottom of your deck
//!     in any order.
//! Inherited: [Your Turn] When ＜Alliance＞ suspends one of your Digimon, this Digimon may digivolve
//!     into a 2-color green Digimon card in your hand for the cost. When this Digimon would
//!     digivolve by this effect, reduce the cost by 2.
//! Security: (none)
//! Q&A:
//!   Q3476/Q3477 — the reveal-add adds AS MANY as possible: both groups if both are revealed, or
//!     either alone otherwise (never a free skip when a target is present).
//!
//! - digivolve: printed "Green Lv.2 cost 0".
//!
//! References: Q1798, §16-24.

use crate::card_query::catalog::ex4_032 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_032::GROUP_TWO_COLOR_GREEN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_032::GROUP_HENRY_WONG_TAMER;

use crate::decision::prompt::catalog::ex4_032::M1_GATE;
use crate::decision::prompt::catalog::ex4_032::M1_TARGET;
use crate::decision::prompt::catalog::ex4_032::REVEAL_PROMPT;

/// Group A candidate: "2-color green card" = ANY card type whose colours contain Green AND has
/// exactly two colours — Henry-Wong Tamers included (the validator's assignment handles overlap).
fn two_color_green_card(d: &impl CardFacts) -> bool {
    d.printed_colors().contains(&Color::Green) && d.printed_colors().len() == 2
}

/// Group B candidate: a Tamer with [Henry Wong] in its name (alias-aware §A7 substring).
fn henry_wong_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.matches_name(&query::NAME_CONTAINS_1)
}

/// The hand digivolve target for the M1 inherited box: a 2-color green Digimon card.
fn two_color_green_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && two_color_green_card(d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group_a: Vec<DeckOffset> = revealed_offsets_where(&reveal, two_color_green_card);
            let group_b: Vec<DeckOffset> = revealed_offsets_where(&reveal, henry_wong_tamer);
            let mut groups: Vec<RevealGroup> = Vec::new();
            if !group_a.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_TWO_COLOR_GREEN.clone()),
                    eligible: group_a,
                    min: 1,
                    max: 1,
                });
            }
            if !group_b.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_HENRY_WONG_TAMER.clone()),
                    eligible: group_b,
                    min: 1,
                    max: 1,
                });
            }
            let to_hand_offsets = if groups.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited M1 `[Your Turn]` (`When::WhenAllianceSuspends`): when ＜Alliance＞ suspends one of YOUR
/// Digimon, the HOST carrying this box may self-digivolve into a 2-color green Digimon in hand for
/// the digivolution cost reduced by 2.
fn m1_alliance_suspend_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::AllianceSuspended { owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if owner != ctx.controller {
        return Ok(Outcome::Nothing); // "one of YOUR Digimon"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 2 },
        |card| (two_color_green_digimon)(&card),
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&M1_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &M1_TARGET)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex4_032::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-032",
    name: "テリアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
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
                "[On Play] Reveal the top 4 cards of your deck. Add 1 2-color green card and 1 Tamer card with [Henry Wong] in its name among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の緑を含む2色のカードと名称に「李健良」を含むテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中含有綠色的2色卡片和名稱包含「李健良」的馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张包含绿色的2色卡牌和1张名称中包含“李健良”的驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When ＜Alliance＞ suspends one of your Digimon, this Digimon may digivolve into a 2-color green Digimon card in your hand for the cost. When this Digimon would digivolve by this effect, reduce the cost by 2.",
                "【自分のターン】自分のデジモンが≪連携≫の効果でレストしたとき、このデジモンを自分の手札の緑を含む2色のデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
                "【我方回合】我方數碼寶貝因《聯手》效果而休息時，此數碼寶貝可以耗費進化消耗值進化成我方手牌中含有綠色的2色數碼寶貝卡。以此效果進化時，耗費進化消耗值-2。",
                "【我方的回合】当我方数码宝贝因《联协》的效果转换为休息状态时，可以支付进化费用将此数码宝贝进化成手牌中包含绿色的2色数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-2。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAllianceSuspends,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| m1_alliance_suspend_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain 2-color green Digimon (group A) — green/black.
    static GREEN2: CardDef = CardDef {
        number: "T-G2",
        name: "ブラックガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Henry Wong] Tamer, green/yellow (2-color green) — matches BOTH slots, steered to group B.
    static HENRY: CardDef = CardDef {
        number: "T-HEN",
        name: "李健良＆李小春",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: top 4 = [green2(top), henry, fill, fill] → add the plain green card (group A) AND
    // the [Henry Wong] Tamer (group B) — two distinct cards.
    #[test]
    fn on_play_adds_both_groups() {
        let reg = Registry::new(vec![&CARD, &GREEN2, &HENRY, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX4-032".into()];
        // top = tail: revealed top 4 = green2(o0), henry(o1), fill(o2), fill(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-HEN".into(),
            "T-G2".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-G2".to_string()),
            "the 2-color green card added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HEN".to_string()),
            "the [Henry Wong] Tamer added"
        );
    }

    // [On Play] overlap: only the dual green/yellow [Henry Wong] Tamer is applicable → it is added
    // via group B (never a free skip). Q3476: even one applicable card must be added.
    #[test]
    fn on_play_dual_card_added_via_group_b() {
        let reg = Registry::new(vec![&CARD, &HENRY, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX4-032".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-HEN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HEN".to_string()),
            "the dual card is added"
        );
    }

    // A green Lv.4 host top for the M1 self-digivolve.
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The 2-color green Lv.5 hand digivolve target (green/black, line = Green Lv.4 cost 3).
    static GREEN2_LV5: CardDef = CardDef {
        number: "T-G2L5",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The ＜Alliance＞ attacker (printed keyword).
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Alliance],
        ..CardDef::EMPTY
    };
    // A plain ally (the ＜Alliance＞ suspend cost target).
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A vanilla opponent security Digimon.
    static OPP_SEC: CardDef = CardDef {
        number: "T-OSEC",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // M1 integration: ＜Alliance＞ suspends an ally → the buried EX4-032 lets its HOST self-digivolve
    // into the 2-color green Digimon in hand for the reduced cost.
    #[test]
    fn m1_alliance_suspend_lets_host_digivolve_into_two_color_green() {
        let reg = Registry::new(vec![&CARD, &HOST4, &GREEN2_LV5, &ATTACKER, &ALLY, &OPP_SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["T-ATK"]),              // Alliance attacker
            inst(2, &["T-ALLY"]),             // a plain unsuspended ally (suspend cost)
            inst(3, &["EX4-032", "T-HOST4"]), // HOST: Terriermon buried, Gargomon top → box live
        ];
        g.players[0].hand = vec!["T-G2L5".into()]; // 2-color green digivolve target
        g.players[0].deck = vec!["T-HOST4".into()]; // §8-1-3 digivolve draw
        // Enough security that the ＜Security A. +1＞ Alliance attack (2 checks) never runs the player
        // out of security (keeps the test focused on the M1 digivolve, not a game-end).
        g.players[1].security = vec!["T-OSEC".into(), "T-OSEC".into(), "T-OSEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ＜Alliance＞ optional ally pick: suspend the plain ally (iid 2).
                DecisionKind::ChooseDigimon { ref options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                // M1 self-digivolve gate: opt in.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // M1 target pick: the 2-color green hand Digimon.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("host on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-G2L5"),
            "the HOST self-digivolved into the 2-color green Digimon via M1"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the ＜Alliance＞ ally was suspended"
        );
    }

    // ---- Test 1 (pass-2 review): ＜Alliance＞-settle-timing regression ------------------
    // The fix drains the ＜Alliance＞ step's pending triggers (the M1 `When::WhenAllianceSuspends`
    // reactor + the ally's own `Event::Suspended`) with a `self.settle()?` RIGHT AFTER §16-24 and
    // BEFORE ＜Raid＞/Counter/block/battle — instead of letting them ride to the post-battle settle.
    // A synthetic inherited `When::WhenAllianceSuspends` reactor that BUFFS THE ATTACKER makes the
    // timing observable at the battle outcome: the buff only counts if it resolves before the battle.
    //
    // The battle is a DIRECT attack on a SUSPENDED opponent Digimon (a legal §11-2-7-1 target), so
    // NO ＜Raid＞/Counter/block settle intervenes between `alliance_step` and the §14 battle — this is
    // exactly the "rides to the post-battle settle" case the fix addresses (a block-based design is
    // NOT revert-sensitive: the §12 block path runs its own `settle()` before the battle, which would
    // drain the reactor regardless of the fix).

    /// Synthetic inherited reactor: when ＜Alliance＞ suspends one of the controller's Digimon, give
    /// the HOST (the attacker carrying this box) a large `ThisTurn` DP buff.
    fn synth_alliance_dp_reactor(ctx: &Ctx) -> RunResult {
        let crate::LiveEvent::AllianceSuspended { owner } = ctx.event.clone() else {
            return Ok(crate::OutcomeData::Nothing);
        };
        if owner != ctx.controller {
            return Ok(crate::OutcomeData::Nothing);
        }
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ModifyDp {
                iid: me,
                delta: 5000,
                duration: crate::DurationData::ThisTurn,
            },
        ]))
    }

    // The inherited box (sits UNDER the attacker's top card) carrying the reactor.
    static ALLIANCE_DP_UNDER: CardDef = CardDef {
        number: "T-ADPU",
        name: "AllianceReactor",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WhenAllianceSuspends,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| synth_alliance_dp_reactor(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    // The ＜Alliance＞ attacker TOP: base DP 3000 (below the target's 5000 until the reactor fires).
    static ALLIANCE_ATTACKER: CardDef = CardDef {
        number: "T-AATK",
        name: "AllianceAttacker",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Alliance],
        ..CardDef::EMPTY
    };
    // A plain ally: the §16-24 suspend cost; its 1000 DP is snapshot-added to the attacker.
    static ALLIANCE_ALLY_1000: CardDef = CardDef {
        number: "T-AALLY",
        name: "AllianceAlly",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The DECLARED battle target: a SUSPENDED opponent Digimon, DP 5000 — between the attacker's
    // post-Alliance-pump DP (3000 + 1000 = 4000) and its post-reactor DP (4000 + 5000 = 9000).
    static ALLIANCE_OPP_TARGET: CardDef = CardDef {
        number: "T-AOPPT",
        name: "AllianceOppTarget",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // Attacker (base 3000, ＜Alliance＞, carries the reactor) attacks a suspended opponent Digimon
    // (DP 5000). ＜Alliance＞ suspends the ally (+1000 → 4000), then the reactor buffs the attacker
    // (+5000 → 9000). WITH the fix the reactor resolves BEFORE the battle → attacker (9000) WINS,
    // the target is deleted and the attacker survives. WITHOUT the fix the reactor rides to the
    // post-battle settle → the battle is fought at 4000 < 5000 → the attacker LOSES (deleted).
    #[test]
    fn m1_alliance_reactor_buff_applies_before_battle() {
        let reg = Registry::new(vec![
            &ALLIANCE_DP_UNDER,
            &ALLIANCE_ATTACKER,
            &ALLIANCE_ALLY_1000,
            &ALLIANCE_OPP_TARGET,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["T-ADPU", "T-AATK"]), // attacker: reactor buried, Alliance top → box live
            inst(2, &["T-AALLY"]),          // the unsuspended ally (＜Alliance＞ suspend cost)
        ];
        let mut opp = inst(10, &["T-AOPPT"]);
        opp.suspended = true; // §11-2-7-1: a Digimon target must be SUSPENDED
        g.players[1].battle = vec![opp];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ＜Alliance＞ optional ally pick: suspend the ally (iid 2).
                DecisionKind::ChooseDigimon { ref options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker survived — the ＜Alliance＞ reactor buff applied BEFORE the battle (9000 > 5000)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the battle target was deleted by the buffed attacker"
        );
    }
    // "Add 1 2-color green and 1 [Henry Wong] Tamer" over one reveal where a card eligible for BOTH slots sits on
    // TOP of the deck — the position a greedy pick grabs first. With a 2-color green-only card right
    // behind it the reveal supports a max matching of 2 ("add as many as possible", the
    // Q1798-family read), so the one-card answer is an under-add the engine must re-ask,
    // and the two-card answer must land both cards in hand.
    #[test]
    fn overlap_reveal_forces_max_matching_adds() {
        static OV_DUAL: CardDef = CardDef {
            number: "T-OVDUAL",
            name: "李健良＆李小春",
            card_type: CardType::Tamer,
            colors: &[Color::Green, Color::Yellow],
            ..CardDef::EMPTY
        };
        static OV_SAFE: CardDef = CardDef {
            number: "T-OVSAFE",
            name: "Safemon",
            card_type: CardType::Digimon,
            colors: &[Color::Green, Color::Blue],
            ..CardDef::EMPTY
        };
        static OV_FILL: CardDef = CardDef {
            number: "T-OVFILL",
            name: "Fillermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OV_DUAL, &OV_SAFE, &OV_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX4-032".into()];
        // offset 0 = deck top = the LAST element: the dual first, the safe card second.
        g.players[0].deck = vec![
            "T-OVFILL".into(),
            "T-OVFILL".into(),
            "T-OVSAFE".into(),
            "T-OVDUAL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_asks += 1;
                    if grouped_asks == 1 {
                        // The dual alone: both groups "look" satisfied, but the reveal
                        // supports two adds — this must be rejected.
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            grouped_asks >= 2,
            "the one-card under-add must be rejected and re-asked"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVDUAL".to_string()),
            "the dual-eligible card was added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVSAFE".to_string()),
            "the second slot's card was added too"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVFILL".to_string()),
            "the filler went back to the deck"
        );
    }
    // TWO copies of the dual Tamer (Henry Wong & Shu-Chong Wong: 2-color green AND the named Tamer) revealed:
    // each copy can serve a different slot, so "add as many as possible" (the Q1798-family
    // read) is a max matching of 2 — one copy per slot. Hand-disjointing the groups (the old
    // static exclusion) empties the green slot here and under-adds to 1.
    #[test]
    fn overlap_two_shared_copies_force_both_adds() {
        static OV2_DUAL: CardDef = CardDef {
            number: "T-OV2DUAL",
            name: "李健良＆李小春",
            card_type: CardType::Tamer,
            colors: &[Color::Green, Color::Yellow],
            ..CardDef::EMPTY
        };
        static OV2_FILL: CardDef = CardDef {
            number: "T-OV2FILL",
            name: "Fillermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OV2_DUAL, &OV2_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX4-032".into()];
        // offset 0 = deck top = the LAST element: both dual copies on top.
        g.players[0].deck = vec![
            "T-OV2FILL".into(),
            "T-OV2FILL".into(),
            "T-OV2DUAL".into(),
            "T-OV2DUAL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_asks += 1;
                    if grouped_asks == 1 {
                        // One copy alone: both slots "look" served, but two adds are
                        // possible — this must be rejected.
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            grouped_asks >= 2,
            "the one-copy under-add must be rejected and re-asked"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .hand
                .iter()
                .filter(|x| *x == "T-OV2DUAL")
                .count(),
            2,
            "both dual copies were added (one per slot)"
        );
    }
}
