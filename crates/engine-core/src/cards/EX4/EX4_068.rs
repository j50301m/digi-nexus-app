//! EX4-068 Heaven's Judgement（ヘブンズ・ジャッジメント） — Option / Yellow / play cost 7.
//! [Effect]
//!   While you have a green Digimon or Tamer in play, you may use this card without meeting its color
//!     requirements.
//!   [Main] Activate the effect below. For each color your Digimon have, activate it again.
//!   ・1 of your opponent's Digimon gets -6000 DP for the turn.
//! [Security] [Security] 1 of your opponent's Digimon gets -12000 DP for the turn.
//! Q&A: Q3507/Q3511 — each activation may target a DIFFERENT opponent Digimon. Q3508 — the
//!   activations are all at the SAME timing. Q3509 — 1 two-colour Digimon = 3 activations (1 base +
//!   2 colours). Q3510 — duplicate colours count once (red/blue + red/black = red+blue+black = 3
//!   distinct → 4 activations).
//!
//! - `[Security]`: a single `-12000 DP` on a chosen opponent Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_068::MINUS6_PICK;
use crate::decision::prompt::catalog::ex4_068::MINUS12_PICK;

/// "a green Digimon or Tamer" (battle-area top card).
fn green_digimon_or_tamer(d: &FieldCard<'_>) -> bool {
    (d.is_digimon() || d.is_tamer()) && d.has_color(Color::Green)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        green_digimon_or_tamer(d)
    })
}

fn main_effect(ctx: &Ctx) -> RunResult {
    // Distinct EFFECTIVE colours among your Digimon (Q3510: duplicates count once).
    let mut colors: Vec<Color> = Vec::new();
    for iid in ctx.all_digimons(Filter::your_digimon()) {
        for c in ctx.game.effective_colors(ctx.registry, &iid) {
            if !colors.contains(&c) {
                colors.push(c);
            }
        }
    }
    // "Activate ... For each color your Digimon have, activate it again" → 1 base + distinct colours.
    activate_minus(ctx, 1 + colors.len())
}

fn activate_minus(ctx: &Ctx, remaining: usize) -> RunResult {
    if remaining == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS6_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid,
            delta: -6000,
            duration: Duration::ThisTurn,
        }],
        move |ctx, _| activate_minus(ctx, remaining - 1),
    ))
}

fn security(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS12_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -12000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-068",
    name: "ヘブンズ・ジャッジメント",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(7),
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] 1 of your opponent's Digimon gets -12000 DP for the turn.",
                "【セキュリティ】このターンの間、相手のデジモン1体をDP-12000。",
                "【安全區】此回合內，對方1隻數碼寶貝的DP值-12000。",
                "【安防】本回合中，对方1只数码宝贝的DP-12000。",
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
                "[Main] Activate the effect below. For each color your Digimon have, activate it again. ・1 of your opponent's Digimon gets -6000 DP for the turn.",
                "【メイン】以下の効果を発揮する。自分のデジモンの色1色ごとに発揮する回数+1。・このターンの間、相手のデジモン1体をDP-6000。",
                "【主要】發揮以下的效果。我方數碼寶貝每有1種顏色，可發揮的次數+1。・此回合內，對方1隻數碼寶貝的DP值-6000。",
                "【主要】发动以下效果。我方的数码宝贝每有1种颜色发动次数+1。\n・本回合中，对方1只数码宝贝的DP-6000。",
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

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTAM",
        name: "GreenTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TWO_COLOR: CardDef = CardDef {
        number: "T-2C",
        name: "TwoColormon",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Q3509/Q3510: 1 two-colour (green/blue) Digimon → 3 activations of -6000; all onto the same
    // 11000-DP opponent stacks to -18000 → deleted. Waiver via a green Tamer (non-yellow board).
    // [Security] (effect index 1): the checked Option gives 1 opponent Digimon -12000 DP.
    #[test]
    fn security_debuffs_by_twelve_thousand() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &TWO_COLOR, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, "T-OPP")); // 11000 attacker — the only candidate
        g.players[1].deck = vec!["T-OPP".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-068".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![9])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "11000 − 12000 ≤ 0 → the §17 rule check deleted the attacker"
        );
    }

    #[test]
    fn two_color_digimon_triple_minus_6000() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &TWO_COLOR, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-068".into()];
        g.players[0].battle.push(inst(1, "T-GTAM")); // green Tamer → waiver
        g.players[0].battle.push(inst(2, "T-2C")); // green/blue → 2 distinct colours
        g.players[1].battle.push(inst(10, "T-OPP")); // 11000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut minus_picks = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                assert_eq!(
                    crate::effective_dp(e.game(), &reg, 10),
                    (11000_i32 - 6000 * minus_picks).max(0)
                );
                assert!(
                    e.game().players[1].battle.iter().any(|i| i.iid == 10),
                    "no rule deletion before all activations finish"
                );
                minus_picks += 1;
            }
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(minus_picks, 3, "1 base + 2 colours = 3 activations");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "11000 - 18000 ≤ 0 → deleted"
        );
    }

    // No Digimon: only the base activation fires (1 × -6000).
    #[test]
    fn no_digimon_single_activation() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-068".into()];
        g.players[0].battle.push(inst(1, "T-GTAM")); // Tamer (not a Digimon) → 0 Digimon colours
        g.players[1].battle.push(inst(10, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut minus_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                minus_picks += 1;
            }
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(
            minus_picks, 1,
            "only the base activation (no Digimon colours)"
        );
    }

    // Regression: the waiver's "a green Digimon or Tamer in play" is the card's CURRENT
    // colour. A printed-red Tamer an effect made green (§2-2 gained colour, Q1728) IS green — the
    // yellow Option is usable with no yellow source at all. (The printed read answered "red": no
    // waiver, unusable.)
    #[test]
    fn color_waived_by_a_tamer_that_is_green_only_by_effect() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RTAM",
            name: "RedTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-068".into()];
        let mut tamer = inst(1, "T-RTAM"); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(10, "T-OPP"));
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
            11000 - 6000,
            "the Tamer is green NOW ⇒ the waiver admits the use ⇒ -6000 landed"
        );
    }
}
