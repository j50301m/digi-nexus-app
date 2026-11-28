//! BT12-104 Shining Blast（シャイニングブラスト） — Yellow/Red Option, play cost 5.
//! Effect: [Main] You may play 1 [Marcus Damon] from your hand without paying the cost. Then, for each
//!         yellow and/or red Tamer you have in play, 3 of your opponent's Digimon get -2000 DP for the
//!         turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//! Q&A: Q2239 — a single 2-colour yellow/red Tamer counts as ONE (not two). Q2240 — with 2 such
//!      Tamers the effect targets only 3 opponent Digimon, each at -4000 (count × -2000), NOT 6 at
//!      -2000: the target count stays 3, the per-Digimon amount scales.
//!
//! Whole-card ownership. Boxes:
//! - `[Main]` / `[Security]` share ONE run:
//!   1. "You MAY play 1 [Marcus Damon] from your hand without paying the cost" — a single optional
//!      "you may play 1" gated free play (`pick_free_play_from_zones_step`, name == "大門大").
//!   2. "Then, for each yellow and/or red Tamer you have in play, 3 of your opponent's Digimon get
//!      -2000 DP for the turn." `n` = the number of your field Tamers whose colours include yellow OR
//!      red (each Tamer counted once, Q2239). Choose 3 opponent Digimon (mandatory as-possible —
//!      Q2240: 3 targets, NOT 3×n), each `Op::ModifyDp{ -2000 * n, ThisTurn }`.

use crate::card_query::catalog::bt12_104 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_104::DP_PICK;

/// "1 [Marcus Damon]" — name-exact (alias-aware) Digimon... actually Marcus Damon is a TAMER, but the
/// card just plays the named card (its own type). Match by name.
fn marcus_damon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// The number of the controller's field Tamers whose colours include yellow OR red (each Tamer
/// counted once — a 2-colour yellow/red Tamer is ONE, Q2239).
fn yellow_or_red_tamer_count(ctx: &Ctx) -> i32 {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer() && (d.has_color(Color::Yellow) || d.has_color(Color::Red))
            })
        })
        .count() as i32
}

fn main_shining_blast(ctx: &Ctx) -> RunResult {
    let first = common::pick_free_play_from_zones_step(ctx, &[Zone::Hand], marcus_damon)?;
    match first {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            then_tamer_scaled_dp(ctx)
        })),
        None => then_tamer_scaled_dp(ctx),
    }
}

fn then_tamer_scaled_dp(ctx: &Ctx) -> RunResult {
    let n = yellow_or_red_tamer_count(ctx);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let cap = ctx.all_digimons(Filter::opponent_digimon()).len().min(3) as u8;
    if cap == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(
        Simultaneous::ModifyDp {
            targets: ctx.pick_digimons_prompt(Filter::opponent_digimon(), cap, cap, &DP_PICK)?,
            delta: -2000 * n,
            duration: Duration::ThisTurn,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-104",
    name: "シャイニングブラスト",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Red],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] You may play 1 [Marcus Damon] from your hand without paying the cost. Then, for each yellow and/or red Tamer you have in play, 3 of your opponent's Digimon get -2000 DP for the turn.",
                "【メイン】自分の手札から、「大門大」1枚をコストを支払わずに登場できる。その後、黄か赤の自分のテイマー1体ごとに、このターンの間、相手のデジモン3体をDP-2000。",
                "【主要】從我方手牌中，1張「大門大」不需耗費消耗值即可登場。之後，我方每有1隻黃色或紅色馴獸師，在這個回合，對方3隻數碼寶貝的DP值-2000。",
                "【主要】可以从我方的手牌中，不支付费用登场1张“大门大”。此后，我方的场上每存在1张黄色或红色驯兽师，本回合中，对方3只数码宝贝的DP-2000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_shining_blast(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_shining_blast(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // §4-22 colour fodder carrying both yellow + red.
    static YR: CardDef = CardDef {
        number: "T-YR",
        name: "YellowRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MARCUS: CardDef = CardDef {
        number: "T-MARCUS",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YEL_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "YellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [Main]: 1 existing yellow Tamer + decline [Marcus] play → n=1 → 1 chosen opp gets -2000.
    #[test]
    fn main_one_tamer_minus_2000() {
        let reg = Registry::new(vec![&CARD, &YR, &YEL_TAMER, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-104".into()];
        g.players[0].battle.push(inst(1, &["T-YR"])); // §4-22
        g.players[0].battle.push(inst(2, &["T-YT"])); // 1 yellow Tamer
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // no [Marcus] in hand anyway
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000,
            "9000 - 2000 (1 Tamer)"
        );
    }

    // Regression: "each yellow and/or red Tamer you have in play" counts CURRENT colour —
    // a printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) counts, so the foe gets
    // -2000. (The printed read counted 0 and debuffed nothing.)
    #[test]
    fn main_counts_a_tamer_that_is_red_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YR, &BLUE_TAMER, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-104".into()];
        g.players[0].battle.push(inst(1, &["T-YR"]));
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            7000,
            "the Tamer is red NOW ⇒ 9000 − 2000"
        );
    }

    // [Main] Q2240: 2 yellow/red Tamers → 3 targets each at -4000 (NOT 6 at -2000). Here 1 opp Digimon
    // available → it alone is targeted, at -4000.
    #[test]
    fn main_two_tamers_scale_per_target_q2240() {
        let reg = Registry::new(vec![&CARD, &YR, &YEL_TAMER, &MARCUS, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-104".into()];
        g.players[0].battle.push(inst(1, &["T-YR"])); // §4-22
        g.players[0].battle.push(inst(2, &["T-YT"])); // yellow Tamer
        g.players[0].battle.push(inst(3, &["T-MARCUS"])); // yellow/red Tamer (counts ONCE, Q2239)
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // n = 2 (the YT + the MARCUS; the 2-colour MARCUS is ONE) → -2000×2 = -4000.
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "9000 - 4000 (2 Tamers, scaled)"
        );
    }

    // [Main]: playing [Marcus] from hand counts it toward n (so n becomes ≥1 even with no prior Tamer).
    #[test]
    fn main_plays_marcus_and_counts_it() {
        let reg = Registry::new(vec![&CARD, &YR, &MARCUS, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-104".into(), "T-MARCUS".into()];
        g.players[0].battle.push(inst(1, &["T-YR"])); // §4-22, no Tamer yet
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play [Marcus]
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-MARCUS"))
                    );
                    assert!(
                        !e.game().players[0]
                            .hand
                            .iter()
                            .any(|card| card.number() == "T-MARCUS")
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MARCUS")),
            "[Marcus] played"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000,
            "the just-played [Marcus] counts → -2000"
        );
    }

    // effect[1] [Security]: activates the same [Main] body.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &YR, &YEL_TAMER, &FOE]);
        let mut g = game();
        g.turn = 1; // p1 attacks; p0's security is BT12-104
        // §16-16: memory must NOT already be on p0's side, or the attack becomes illegal.
        g.memory = 0;
        g.players[1].battle.push(inst(1, &["T-FOE"])); // p1 attacker
        g.players[0].battle.push(inst(2, &["T-YT"])); // 1 yellow Tamer on the security owner's side
        g.players[0].security = vec!["BT12-104".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "[Security] applied -2000 (1 Tamer) to the attacker"
        );
    }
}
