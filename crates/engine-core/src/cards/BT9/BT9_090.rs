//! BT9-090 Maki Himekawa（姫川マキ） — Black Tamer, play cost 3.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 [Tapirmon] and 1 2-color black card
//!           among them to your hand. Place the rest at the bottom of your deck in any order.
//!         [Your Turn] When one of your Digimon would digivolve into a 2-color black Digimon card, you
//!           may suspend this Tamer to reduce the digivolution cost by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! - effect[0] `[On Play]` (BT9-008 two-distinct reveal idiom): reveal top 3, add up to TWO DISTINCT
//!   cards — group A = a card with [Tapirmon] in its name (CONTAINS, alias-aware), group B = a 2-color
//!   card that includes black. Q1892: add whichever group has a candidate (if only one, add that one).
//!   The B pick EXCLUDES the offset taken as the A pick (a card both [Tapirmon]-named AND 2-color-black
//!   taken as A can't also be B). Q1893: revealed cards' effects don't activate, so the colour read is
//!   the PRINTED `def.colors`, not effective. The rest go to the deck bottom (one owned reveal batch).
//!
//! References: §15-7.

use crate::card_query::catalog::bt9_090 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_090::GROUP_TAPIRMON_NAME;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_090::GROUP_TWO_COLOR_BLACK;

use crate::decision::prompt::catalog::bt9_090::NAME_PICK;
use crate::decision::prompt::catalog::bt9_090::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt9_090::TWOCOLOR_PICK;

/// A 2-color card that includes black (PRINTED colours — revealed cards' effects don't activate,
/// Q1893). The `[On Play]` "2-color black card" is ANY card type; the WouldDigivolve gate adds the
/// Digimon-card constraint at its call site.
fn two_color_black(d: &impl CardFacts) -> bool {
    d.printed_colors().len() == 2 && d.printed_colors().contains(&Color::Black)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [Tapirmon]-name add (the card NAMED [Tapirmon], §2-3-1-2) and the 2-color-black add are
            // roles over the same reveal — "two distinct cards" is the window's unconditional cross-role
            // exclusion.
            let name_offsets = offsets_where(&|d| d.matches_name(&query::NAME_EXACT_1));
            let tc_offsets = offsets_where(&two_color_black);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: NAME_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TAPIRMON_NAME.clone()),
                            eligible: name_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: TWOCOLOR_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TWO_COLOR_BLACK.clone()),
                            eligible: tc_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

static WOULD_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller || !your_digimon_is_digivolving(ctx) {
            return false; // [Your Turn], one of your Digimon
        }
        let Event::WouldDigivolve { into, .. } = &ctx.event else {
            return false;
        };
        // "into a 2-color black Digimon card": the digivolving-INTO card is a Digimon with 2 printed
        // colours including black.
        if !ctx
            .registry
            .get(into)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && two_color_black(&d))
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-090",
    name: "姫川マキ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Tapirmon] and 1 2-color black card among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「バクモン」と黒を含む2色のカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中的「夢貘獸」和含有黑色的2色卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“梦貘兽”和1张包含黑色的2色卡牌加入手牌。剩余的卡牌可自选顺序放回卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon would digivolve into a 2-color black Digimon card, you may suspend this Tamer to reduce the digivolution cost by 1.",
                "【自分のターン】自分のデジモンが黒を含む2色のデジモンカードに進化するとき、このテイマーをレストさせることで、支払う進化コスト-1。",
                "【我方回合】我方數碼寶貝進化成含有黑色的2色數碼寶貝卡時，使此馴獸師休息，耗費進化消耗值-1。",
                "【我方的回合】当我方数码宝贝将要进化成包含黑色的2色数码宝贝卡牌时，可将此驯兽师转换为休息状态，并使需支付的进化费用-1。",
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
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAPIRMON: CardDef = CardDef {
        number: "T-TAP",
        name: "バクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TWO_COLOR_BLACK: CardDef = CardDef {
        number: "T-TCB",
        name: "Twocolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A black Lv.4 base that digivolves into the 2-color-black Lv.5.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 2-color (black/purple) Lv.5 with a digivolve line from a black Lv.4 (cost 3).
    static TCB5: CardDef = CardDef {
        number: "T-TCB5",
        name: "Tcb5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [On Play]: reveal 3 = Tapirmon, 2-color-black, filler → add BOTH (Q1892), filler to deck bottom.
    #[test]
    fn on_play_adds_both_distinct() {
        let reg = Registry::new(vec![&CARD, &TAPIRMON, &TWO_COLOR_BLACK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT9-090".into()];
        // tail = top: revealed top 3 = TAPIRMON(o0), TCB(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-TCB".into(), "T-TAP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TAP".to_string()),
            "Tapirmon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TCB".to_string()),
            "2-color black added"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler not added"
        );
    }

    // [Your Turn]: would digivolve into a 2-color-black Digimon → suspend the Tamer, dv cost −1.
    #[test]
    fn would_digivolve_into_two_color_black_discounts() {
        let reg = Registry::new(vec![&CARD, &BASE, &TCB5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-090")); // Tamer (unsuspended)
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-TCB5".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Bool(true)); // suspend to discount
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        // base cost 3, discounted to 2 → memory drops by 2 (not 3).
        assert_eq!(
            crate::memory_from(c, 0),
            before - 2,
            "digivolve cost reduced by 1"
        );
    }

    // [Your Turn]: would digivolve into a MONO-black Digimon does NOT open the window.
    #[test]
    fn would_digivolve_into_mono_black_does_not_offer() {
        // A mono-black Lv.5 with a digivolve line from a black Lv.4.
        static MONO5: CardDef = CardDef {
            number: "T-M5",
            name: "Mono5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(4),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &MONO5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-090"));
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-M5".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "a mono-black digivolve target does not open the window"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT9-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-090")),
            "Maki was played from security for free"
        );
    }
}
