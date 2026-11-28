//! BT16-009 Lynxmon（ランクスモン） — Digimon / Red,Yellow / Lv.4 / DP 5000 / play 5 /
//!   digivolve Red,Yellow 3 from Lv.3 (cost 3) / Armor Form / Free / [Beast].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Gatomon]: Cost 0
//!   ＜Raid＞＜Armor Purge＞
//!   [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve: the printed Red,Yellow cost-3 line is a 2-COLOUR requirement = TWO single-colour OR
//!   lines (§4-22 "from a Lv.3 [Red] OR [Yellow]"). PLUS the [Special Digivolution Condition]
//!   [Gatomon] name line, cost 0 (exact-name §2-3-1-2, colour-agnostic).
//! - properties: ＜Raid＞ (§16-23 attack-target switch) + ＜Armor Purge＞ (§16-19 would-be-deleted →
//!   trash the top card to prevent) — both printed icons.
//! - effect[0] `[When Digivolving]`: 1 opponent Digimon gets -3000 DP for the turn (`Op::ModifyDp`,
//!   `Duration::ThisTurn`). No "may" in the printed text: §15-1-5 mandatory, so the pick is forced
//!   (auto-resolves to none when the opponent has no Digimon, §1-3-2).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_009::DEBUFF_PICK;

fn when_digivolving_debuff(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -3000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT16-009",
    name: "ランクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gatomon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("テイルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    properties: &[Property::Raid, Property::ArmorPurge],
    effect_texts: &[EffectText {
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
            "[When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【進化時】ターン終了まで、相手のデジモン1体をDP-3000。",
            "【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
            "【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_debuff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: 1 opponent Digimon gets -3000 DP for the turn.
    #[test]
    fn when_digivolving_gives_minus_3000() {
        let reg = Registry::new(vec![&CARD, &OPP, &SOURCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // Lv.3 red source
        g.players[0].hand = vec!["BT16-009".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            5000 - 3000,
            "the opponent's Digimon has -3000 DP for the turn"
        );
    }

    // "1 of your opponent's Digimon gets -3000 DP" carries no "may" (§15-1-5): the window is
    // forced, so answering with nothing must re-ask instead of resolving.
    #[test]
    fn the_debuff_window_is_forced_not_optional() {
        let reg = Registry::new(vec![&CARD, &OPP, &SOURCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT16-009".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].battle.push(inst(21, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut window = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    window = Some((min, max));
                    assert_eq!(
                        e.answer_choice(Answer::Iids(vec![])),
                        StepResult::AwaitDecision,
                        "refusing a mandatory -3000 DP must re-ask, not resolve"
                    );
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            window,
            Some((1, 1)),
            "min 1: the -3000 DP can't be declined"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("テイルモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 0);
    }

    #[test]
    fn gatomon_level_four_evolves_but_gatomon_x_does_not() {
        let named = &crate::cards::card_bt16_031::CARD;
        let other = &crate::cards::card_bt9_036::CARD;
        let reg = Registry::new(vec![&CARD, named, other]);
        for (source, eligible) in [(named, true), (other, false)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[source.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![source.number.into(); 2];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                eligible,
                "{} must follow the printed exact-name requirement",
                source.number,
            );
            if eligible {
                let mut engine = Engine::new(g, &reg);
                act_scripted(&mut engine, action, &[]);
                let committed = engine.committed();
                assert_eq!(
                    committed.players[0].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(CARD.number),
                );
                assert_eq!(committed.memory, 10);
                assert_eq!(committed.players[0].hand, vec![source.number.to_string()]);
            }
        }
    }
}
