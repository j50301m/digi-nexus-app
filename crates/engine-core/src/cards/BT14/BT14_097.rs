//! BT14-097 Suka's Curse（スカの呪い） — Option / Black,Yellow / play 3
//! [Effect]
//!   [Main] 1 of your non-white Digimon may digivolve into a Digimon card with [Sukamon] in its name
//!     in your hand without paying the cost, ignoring its digivolution requirements.
//!   (Rule) Name: Also treated as having [Sukamon].
//! [Inherited] (none)
//! [Security] Until the end of your turn, change 1 of your opponent's Digimon into being white and
//!     having 3000 DP and an original name of [Sukamon].
//!
//! References: Q2473, Q2474, Q2475, Q2478-82.

use crate::card_query::catalog::bt14_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_097::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt14_097::INTO_PICK;
use crate::decision::prompt::catalog::bt14_097::SEC_PICK;
use crate::decision::prompt::catalog::bt14_097::SOURCE_PICK;

/// The controller's NON-WHITE battle-area Digimon (effective colours — single source, so a
/// treated-as-colour Digimon is judged by its effective colours).
fn non_white_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            !ctx.game
                .effective_colors(ctx.registry, iid)
                .contains(&Color::White)
        })
        .collect()
}

fn main_digivolve_into_sukamon(ctx: &ActivationCtx) -> RunResult {
    let sources = non_white_sources(ctx);
    let pairs: Vec<_> = sources
        .iter()
        .flat_map(|source| {
            ctx.effect_digivolve_candidates(
                source,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt14_097::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d),
            )
            .into_iter()
            .map(move |index| (index, source.clone()))
        })
        .collect();
    if pairs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some((hand_index, src)) =
            ctx.pick_zone_card_host_pair_prompt(CardZone::Hand, &pairs, &INTO_PICK, &SOURCE_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: src,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt14_097::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn security_change_into_sukamon(ctx: &Ctx) -> RunResult {
    // "change 1 of your opponent's Digimon into … [Sukamon] …" (mandatory when a target exists).
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OverrideCardInfo {
        targets: vec![target],
        name: Some(crate::rename::BT14_097.name()),
        colors: vec![Color::White],
        base_dp: Some(3000),
        // The security resolves on the opponent's turn; "until the end of YOUR turn" = the defender's
        // next turn-end, resolved against the effect controller (the defender).
        duration: Duration::UntilEndOfYourNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-097",
    name: "スカの呪い",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Yellow],
    play_cost: CardNumber::new(3),
    // (Rule) Name: Also treated as having [Sukamon] (Q2475 — an alias active in any zone).
    also_having: &["スカモン"],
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
                "[Main] 1 of your non-white Digimon may digivolve into a Digimon card with [Sukamon] in its name in your hand without paying the cost, ignoring its digivolution requirements.",
                "【メイン】白以外の自分のデジモン1体を手札の名称に「スカモン」を含むデジモンカードに進化条件を無視してコストを支払わずに進化できる。＜ルール＞名称：「スカモン」を含むものとしても扱う。",
                "【主要】我方1隻白色以外的數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中名稱包含「大便獸」的數碼寶貝卡。",
                "【主要】可以将我方1只白色以外的数码宝贝无视进化条件且不支付费用进化成手牌中的名称中包含“大便兽”的数码宝贝卡牌。",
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
                "[Security] Until the end of your turn, change 1 of your opponent's Digimon into being white and having 3000 DP and an original name of [Sukamon].",
                "【セキュリティ】自分のターン終了まで、相手のデジモン1体を元々の名称「スカモン」・白・DP3000に変更する。",
                "【安全區】在我方回合結束前，將對方1隻數碼寶貝變成原始名稱「大便獸」・白・DP3000。",
                "【安防】直到我方的回合结束为止，将对方1只数码宝贝变更为原本的名称为“大便兽”·白色·DP3000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_digivolve_into_sukamon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_change_into_sukamon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A non-white black+yellow Lv.3 field source — covers Suka's Curse's §4-22 black+yellow
    // requirement on its own, and is a legal (non-white) digivolve source.
    static BLKYEL: CardDef = CardDef {
        number: "T-BY",
        name: "BlackYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A white field source (NOT a legal digivolve source).
    static WHITEMON: CardDef = CardDef {
        number: "T-WHT",
        name: "Whitemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Sukamon] Lv.4 in hand (the ignore-reqs digivolve target — its printed line does NOT accept
    // a Lv.3 red, proving "ignoring requirements").
    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // (Rule): Suka's Curse is "also treated as [Sukamon]".
    #[test]
    fn rule_also_sukamon() {
        assert!(
            crate::test_name_contains(&CARD, "スカモン"),
            "the (Rule) alias makes it [Sukamon]-named"
        );
    }

    // [Main]: a non-white Digimon digivolves into a [Sukamon] in hand, ignoring reqs; a white source
    // is NOT offered (Q2473 — any non-white level).
    #[test]
    fn main_digivolves_non_white_into_sukamon() {
        let reg = Registry::new(vec![&CARD, &BLKYEL, &WHITEMON, &SUKAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // iid 1: a non-white black+yellow source (covers Suka's Curse's §4-22 black+yellow).
        g.players[0].battle.push(inst(1, "T-BY"));
        g.players[0].battle.push(inst(2, "T-WHT")); // white source — NOT eligible (Q2473 non-white only)
        g.players[0].hand = vec!["BT14-097".into(), "T-SUKA".into()];
        g.players[0].deck = vec!["T-BY".into(); 5]; // §8-1-3 draw fuel
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let sources: Vec<_> = locations
                        .iter()
                        .flatten()
                        .map(|location| location.iid)
                        .collect();
                    assert!(
                        sources.contains(&1) && !sources.contains(&2),
                        "white source not eligible"
                    );
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .unwrap();
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Sukamon]
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-SUKA"),
            "digivolved into [Sukamon] (ignore reqs)"
        );
    }

    // [Security]: change 1 opponent Digimon into a white 3000-DP [Sukamon] (M1 OverrideCardInfo, read
    // via effective_*).
    #[test]
    fn security_changes_opp_into_sukamon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE")); // p1 attacker (an opponent Digimon, 8000 DP red)
        g.players[0].security = vec!["BT14-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Read via the instance-aware single sources: effective name [Sukamon], white, 3000 DP.
        assert!(
            crate::name_matches_contains(c, &reg, 1, "スカモン"),
            "effective name is now [Sukamon]"
        );
        assert!(
            crate::effective_colors(c, &reg, 1).contains(&Color::White),
            "effective colour is now white"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            3000,
            "effective DP is now 3000"
        );
    }

    // (Q2082/Q3030): the [Security] override target is a REAL BT6-077 Rebellimon
    // (`[All Turns]` self-grants `Modifier::AddColor(Black)` on top of its printed purple) — an
    // EFFECT-granted colour layer, not a (Rule), so it must survive Suka's Curse changing the
    // attacker's ORIGINAL colour to white.
    //
    #[test]
    fn security_keeps_targets_gained_colour() {
        let rebellimon = crate::cards::card("BT6-077").expect("BT6-077 is a registered card");
        let reg = Registry::new(vec![&CARD, rebellimon]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        // p1 attacker: printed purple, `[All Turns]` self-grants AddColor(Black), unconditionally.
        g.players[1].battle.push(inst(1, "BT6-077"));
        g.players[0].security = vec!["BT14-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let cols = crate::effective_colors(c, &reg, 1);
        assert!(
            cols.contains(&Color::White),
            "the original colour is now white"
        );
        assert!(
            !cols.contains(&Color::Purple),
            "the printed purple was REPLACED, not unioned"
        );
        assert!(
            cols.contains(&Color::Black),
            "Q3030: the [All Turns]-GAINED black colour survives the override"
        );
    }
}
