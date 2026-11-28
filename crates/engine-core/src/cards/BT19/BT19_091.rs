//! BT19-091 Trinity Burst!（トリニティバースト！！）: create the differently named Tokens, then grant Alliance twice and attack.
//! Q3161: an ACE alias also blocks its namesake Token. Q3162: Tokens have no level.
//! Q3163: the chosen Lv.5 must attack if possible. Security may play a matching Lv.5 from hand.

use crate::card_query::catalog::bt19_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_091::ALLIANCE_PICK;
use crate::decision::prompt::catalog::bt19_091::SEC_GATE;

/// A Lv.5 [WarGrowlmon]/[Taomon]/[Rapidmon] — the colour-waiver predicate (applied by
/// `controls_field_digimon`, which has already gated `is_field_digimon`).
fn lv5_trinity_field(d: &impl CardFacts) -> bool {
    d.is_level(5)
        && (d.matches_name(&query::PRINTED_1)
            || d.matches_name(&query::PRINTED_2)
            || d.matches_name(&query::PRINTED_3))
}

/// A Lv.5 [WarGrowlmon]/[Taomon]/[Rapidmon] Digimon CARD — the [Security] play-from-hand predicate.
fn lv5_trinity_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(5)
        && lv5_trinity_field(&d)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        lv5_trinity_field(d)
    })
}

// [Main]: play the three Tokens (each skipped if you already control a same-named Digimon), then 1 of
// your Lv.5 Digimon gains ＜Alliance＞ twice and attacks.
fn main_effect(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "can't play Tokens with the same names as your Digimon" (Q3161) — per Token name,
    // asked of each Digimon's CURRENT name (a rename folds in).
    for (token, name) in [
        (
            "BT19-WarGrowlmonToken",
            &crate::card_query::catalog::bt19_091::PRINTED_1,
        ),
        (
            "BT19-TaomonToken",
            &crate::card_query::catalog::bt19_091::PRINTED_2,
        ),
        (
            "BT19-RapidmonToken",
            &crate::card_query::catalog::bt19_091::PRINTED_3,
        ),
    ] {
        if !controls_field_digimon(ctx.game, ctx.registry, me, |d| d.matches_name(name)) {
            ops.push(Op::CreateToken {
                player: me,
                token: token.to_string(),
                count: 1,
            });
        }
    }
    if ops.is_empty() {
        return grant_alliance_and_attack(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        grant_alliance_and_attack(ctx)
    }))
}

fn grant_alliance_and_attack(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::your_digimon().min_level(5).max_level(5),
        false,
        &ALLIANCE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Alliance,
            duration: Duration::ThisTurn,
        },
        Op::GrantAllianceExtra {
            targets: vec![target.clone()],
            count: 1,
            duration: Duration::ThisTurn,
        },
        Op::ForceAttack {
            attacker: target,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        },
    ]))
}

// [Security]: optionally play 1 Lv.5 [WarGrowlmon]/[Taomon]/[Rapidmon] from your hand for free.
fn security(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], lv5_trinity_card, &SEC_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT19-091",
    name: "トリニティバースト！！",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Yellow, Color::Green],
    play_cost: CardNumber::new(8),
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Play 1 [WarGrowlmon] Token (Digimon/red/6000 DP), 1 [Taomon] Token (Digimon/yellow/6000 DP) and 1 [Rapidmon] Token (Digimon/green/6000 DP). This effect can't play Tokens with the same names as your Digimon. Then, 1 of your level 5 Digimon gains ＜Alliance＞ twice for the turn and attacks.",
                "【メイン】「メガログラウモン」（デジモン・赤・DP6000）と「タオモン」（デジモン・黄・DP6000）と「ラピッドモン」（デジモン・緑・DP6000）トークン1体ずつを登場させる。この効果では自分のデジモンと同じ名称のトークンは登場できない。その後、ターン終了まで、Lv.5の自分のデジモン1体は≪連携≫を2つ得て、そのデジモンでアタックする。",
                "【主要】使「大古拉獸」（數碼寶貝・紅・DP6000）和「祭師獸」（數碼寶貝・黃・DP6000）和「拉比獸」（數碼寶貝・綠・DP6000）的指示物各1隻登場。以此效果，和我方數碼寶貝相同名稱的指示物無法登場。之後，在回合結束前，我方1隻Lv.5的數碼寶貝獲得2個《聯手》，並使用該數碼寶貝進行攻擊。",
                "【主要】登场1只“大古拉兽”（数码宝贝·红色·DP6000）和1只“道士兽”（数码宝贝·黄色·DP6000）和1只“拉比兽”（数码宝贝·绿色·DP6000）的替代卡。通过此效果无法登场与我方数码宝贝相同名称的替代卡。此后，直到回合结束为止，我方1只Lv.5的数码宝贝获得2个《联协》效果，并用该数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 5 [WarGrowlmon], [Taomon] or [Rapidmon] from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、Lv.5の「メガログラウモン」/「タオモン」/「ラピッドモン」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張Lv.5的「大古拉獸」/「祭師獸」/「拉比獸」不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张Lv.5的“大古拉兽”/“道士兽”/“拉比兽”。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{
        card_bt19_rapidmontoken, card_bt19_taomontoken, card_bt19_wargrowlmontoken,
    };

    static WARGROWL_ACE: CardDef = CardDef {
        number: "T-WGA",
        name: "メガログラウモンACE",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        also_named: &["メガログラウモン"],
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &WARGROWL_ACE,
            &ALLY,
            &PLAIN,
            &card_bt19_wargrowlmontoken::CARD,
            &card_bt19_taomontoken::CARD,
            &card_bt19_rapidmontoken::CARD,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The colour waiver is on while a Lv.5 [WarGrowlmon] (here WarGrowlmon ACE, name "メガログラウモン") is
    // in play. The [Main] then makes only the Taomon + Rapidmon Tokens (the WarGrowlmon Token is blocked
    // by the same-name gate, Q3161), and grants the chosen Lv.5 ＜Alliance＞ + the N5 extra fire. The
    // chosen Lv.5 is suspended here, so the mandatory `Op::ForceAttack` is a clean no-op — the full
    // "twice" pump is proven by the engine's N5 `n5_alliance_extra_pumps_twice` test.
    #[test]
    fn main_tokens_skip_same_name_and_grant_alliance_extra() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        let mut wga = inst(1, &["T-WGA"]); // Lv.5 WarGrowlmon (waiver + alliance target)
        wga.suspended = true; // already suspended → ForceAttack no-ops (no attack flow to drive)
        g.players[0].battle.push(wga);
        g.players[0].hand = vec!["BT19-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_alliance_pick = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&ALLIANCE_PICK) =>
                {
                    saw_alliance_pick = true;
                    let tops: Vec<_> = e.game().players[0]
                        .battle
                        .iter()
                        .filter_map(|i| i.stack_top().map(String::as_str))
                        .collect();
                    assert!(tops.contains(&"BT19-TaomonToken"));
                    assert!(tops.contains(&"BT19-RapidmonToken"));
                    assert!(!tops.contains(&"BT19-WarGrowlmonToken"));
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])),
            };
        }
        assert!(
            saw_alliance_pick,
            "the ＜Alliance＞ target pick was labeled"
        );
        let c = e.committed();
        // Two tokens made; the WarGrowlmon Token was blocked by the same-name gate (Q3161).
        let token_names: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .filter(|n| {
                matches!(
                    *n,
                    "BT19-WarGrowlmonToken" | "BT19-TaomonToken" | "BT19-RapidmonToken"
                )
            })
            .collect();
        assert!(
            token_names.contains(&"BT19-TaomonToken"),
            "Taomon Token made"
        );
        assert!(
            token_names.contains(&"BT19-RapidmonToken"),
            "Rapidmon Token made"
        );
        assert!(
            !token_names.contains(&"BT19-WarGrowlmonToken"),
            "Q3161: the WarGrowlmon Token is blocked (you control a [WarGrowlmon])"
        );
        // The chosen Lv.5 gained ＜Alliance＞ + the N5 one-shot extra-fire grant.
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Alliance),
            "＜Alliance＞ granted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::AllianceExtra(_)))),
            "N5: the AllianceExtra (one extra fire = '＜Alliance＞ twice') grant was applied"
        );
    }

    #[test]
    fn created_tokens_precede_the_mandatory_attack() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-WGA"]));
        g.players[0].hand = vec!["BT19-091".into()];
        g.players[1].security = vec![SecCard::down("T-PLN".into()); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut picked = false;
        for _ in 0..15 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&ALLIANCE_PICK) =>
                {
                    assert_eq!(e.game().players[0].battle.len(), 3);
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { .. } => e.answer_choice(Answer::Number(0)),
                kind => panic!("unexpected question: {kind:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(picked);
        assert_eq!(e.game().memory, 2);
        assert_eq!(
            e.game().players[1].security.len(),
            3,
            "declining Alliance does not decline the attack"
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("attacker")
                .suspended
        );
    }

    // No waiver source and no matching colour → the multi-colour Option can't be used (no-op).
    #[test]
    fn no_waiver_cannot_use() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PLN"])); // blue, no trinity name
        g.players[0].hand = vec!["BT19-091".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the use was a no-op (colour req not met)"
        );
        assert_eq!(c.memory, 8, "nothing paid");
    }

    // [Security]: a Lv.5 [WarGrowlmon] in hand is playable for free; the gate-yes plays it.
    #[test]
    fn security_plays_lv5_from_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-ALLY"]));
        g.players[1].security = vec!["BT19-091".into()];
        g.players[1].hand = vec!["T-WGA".into()];
        g.players[1].deck = vec!["T-PLN".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if d.prompt.label.as_ref() == Some(&SEC_GATE) => {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WGA")),
            "the Lv.5 [WarGrowlmon] was played for free from the [Security] box"
        );
    }
}
