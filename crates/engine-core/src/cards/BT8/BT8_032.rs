//! BT8-032 Imperialdramon Fighter Mode（インペリアルドラモン：ファイターモード） — Blue/Green Digimon, Lv.6, DP 13000, play cost 12, Mega,
//! [Ancient Dragonkin], Free.
//! Digivolve: Blue/Green Lv.5: Cost 5 / [Special Digivolution Condition] [Digivolve] 2 if name
//!            contains [Dragon Mode].
//! Effect: [When Digivolving] Return 1 of your opponent's Digimon with 10000 DP or less to its
//!         owner's hand.
//!         [When Attacking][Once Per Turn] If a blue card is in this Digimon's digivolution cards,
//!         unsuspend 1 of your Digimon. If a green card is in this Digimon's digivolution cards,
//!         suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed cost-area line "Blue/Green Lv.5: Cost 5" PLUS the special line
//!   "[Digivolve] 2 if name contains [Dragon Mode]" — a §2-3-1-3 name-CONTAINS condition
//!   (`name: Some("ドラゴンモード")`, NOT bare-bracket exact), level/colour-agnostic, cost 2.
//!
//! References: Q1721, Q1722.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_032::BOUNCE_PROMPT;
use crate::decision::prompt::catalog::bt8_032::SUSPEND_PROMPT;
use crate::decision::prompt::catalog::bt8_032::UNSUSPEND_PROMPT;

/// Whether instance `me` has a digivolution card (under the active top) whose PRINTED colours
/// contain `color` — "if a [color] card is in this Digimon's digivolution cards" (BT8-070 reader).
fn has_under_card_color(ctx: &Ctx, me: Iid, color: Color) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_colors().contains(&color))
    })
}

fn when_digivolving_bounce(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(10000),
        false,
        &BOUNCE_PROMPT,
    )?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ReturnToHand { iid })
            .collect(),
    ))
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    // Clause 1: a BLUE under-card ⇒ unsuspend 1 of your Digimon.
    if has_under_card_color(ctx, me.clone(), Color::Blue)
        && let Some(t) =
            ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PROMPT)?
    {
        ops.push(Op::Unsuspend { iid: t });
    }
    if ops.is_empty() {
        suspend_with_green_under(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            suspend_with_green_under(ctx, me)
        }))
    }
}

fn suspend_with_green_under(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    // Clause 2: a GREEN under-card ⇒ suspend 1 of your opponent's Digimon (Q1721/Q1722: independent
    // of clause 1; a single blue+green card satisfies both `has_under_card_color` checks).
    if has_under_card_color(ctx, me, Color::Green)
        && let Some(t) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)?
    {
        ops.push(Op::Suspend { iid: t });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT8-032",
    name: "インペリアルドラモン：ファイターモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    digivolve: &[
        // "Blue/Green Lv.5: Cost 5" — a 2-colour card's requirement satisfied by a Lv.5 source of
        // EITHER colour (§8-1-2-1 OR), so two single-colour lines (the ST10-04 convention).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: Some("ドラゴンモード"), // §2-3-1-3 name-CONTAINS
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Return 1 of your opponent's Digimon with 10000 DP or less to its owner's hand.",
                "【進化時】DP10000以下の相手のデジモン1体を手札に戻す。",
                "【進化時】將對方1隻DP值10000以下的數碼寶貝放回手牌。",
                "【进化时】将对方1只DP不高于10000的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If a blue card is in this Digimon's digivolution cards, unsuspend 1 of your Digimon. If a green card is in this Digimon's digivolution cards, suspend 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]このデジモンの進化元に、青のカードがあるとき、自分のデジモン1体をアクティブにする。緑のカードがあるとき、相手のデジモン1体をレストさせる。",
                "【攻擊時】［每回合1次］此數碼寶貝的進化元中，有藍色卡片時，將我方1隻數碼寶貝置為活動狀態。有綠色卡片時，使對方1隻數碼寶貝休息。",
                "【攻击时】[每回合1次]当此数码宝贝的进化源中存在蓝色卡牌时，将我方的1只数码宝贝转换为活跃状态。当存在绿色卡牌时，将对方的1只数码宝贝转换为休息状态。",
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
                condition: None,
                run: |ctx| when_digivolving_bounce(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Dragon Mode] source (name contains "Dragon Mode") for the special line.
    static DRAGON_MODE: CardDef = CardDef {
        number: "T-DM",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000), // > 10000 → NOT a bounce candidate
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000), // ≤ 10000 → a bounce candidate
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE_UNDER: CardDef = CardDef {
        number: "T-BU",
        name: "BlueUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_UNDER: CardDef = CardDef {
        number: "T-GU",
        name: "GreenUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FRIEND: CardDef = CardDef {
        number: "T-FR",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn when_digivolving_bounces_le_10000() {
        // Digivolve a [Dragon Mode] into Imperialdramon FM (special line, cost 2); the box returns a
        // ≤10000-DP opponent (the 9000 one), not the 13000 one.
        let reg = Registry::new(vec![&CARD, &DRAGON_MODE, &OPP_BIG, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-DM"], false)); // a [Dragon Mode] source
        g.players[0].hand = vec!["BT8-032".into()];
        g.players[0].deck = vec!["T-DM".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(2, &["T-BIG"], false)); // 13000 → not a candidate
        g.players[1].battle.push(stack_of(3, &["T-MID"], false)); // 9000 → candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![3]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "9000 opponent bounced"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "13000 opponent stays"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MID".to_string())
        );
    }

    #[test]
    fn when_attacking_blue_and_green_under_fire_both() {
        // Imperialdramon FM over a blue Lv.5 AND a green Lv.5 (both colours present). Attacking:
        // unsuspend 1 of yours (a suspended friend) + suspend 1 opponent (Q1721 both fire).
        let reg = Registry::new(vec![&CARD, &BLUE_UNDER, &GREEN_UNDER, &FRIEND, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        // Imperialdramon FM (top) over a green Lv.5 over a blue Lv.5 — 2 under-cards, both colours.
        let mut imp = stack_of(1, &["T-BU", "T-GU", "BT8-032"], false);
        imp.entered_turn = 0; // can attack
        g.players[0].battle.push(imp);
        g.players[0].battle.push(stack_of(2, &["T-FR"], true)); // your suspended Digimon to unsuspend
        g.players[1].battle.push(stack_of(3, &["T-MID"], false)); // opponent to suspend
        g.players[1].security = vec!["T-MID".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Two picks: the your-unsuspend clause offers your Digimon (1 = the just-suspended attacker,
        // 2 = the friend) — pick the FRIEND (iid 2) to prove the unsuspend; the opp-suspend clause
        // offers the opponent (iid 3). Pick the specific iid, not a blind `options[0]`.
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // unsuspend the friend
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    assert!(
                        !e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .unwrap()
                            .suspended,
                        "unsuspend before the next selection"
                    );
                    e.answer_choice(Answer::Iids(vec![3])) // suspend the opponent
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "friend unsuspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "opponent suspended"
        );
    }

    #[test]
    fn when_attacking_only_blue_under_fires_unsuspend_only() {
        // Only a BLUE under-card → only the unsuspend clause fires; no opponent is suspended.
        let reg = Registry::new(vec![&CARD, &BLUE_UNDER, &FRIEND, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        let mut imp = stack_of(1, &["T-BU", "BT8-032"], false); // 1 blue under-card only
        imp.entered_turn = 0;
        g.players[0].battle.push(imp);
        g.players[0].battle.push(stack_of(2, &["T-FR"], true)); // suspended friend
        g.players[1].battle.push(stack_of(3, &["T-MID"], false)); // opponent (must NOT be suspended)
        g.players[1].security = vec!["T-MID".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Only the blue clause fires (unsuspend your Digimon) — pick the FRIEND (iid 2), not the
        // just-suspended attacker (iid 1), so the unsuspend is observable on the friend.
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "friend unsuspended"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "no green under → opponent not suspended"
        );
    }
}
