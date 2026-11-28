//! BT8-096 Top Gun（トップガン） — option / red / Lv.— / DP — / play 3 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP4000以下の相手のデジモン1体を消滅させる。2色以上の自分のデジモンか、進化元に2色以上のカードを持つ自分のデジモンがいるとき、 代わりにDP7000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_096::DELETE_PICK;

/// "you have a Digimon in play with 2 or more colors, or with 2 or more colors in one of its
/// digivolution cards" — the cap-raising board condition. Scans the controller's battle area.
fn has_two_color_digimon_or_under_card(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        // Only a field Digimon counts ("a Digimon in play").
        let is_digimon =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !is_digimon {
            return false;
        }
        // (a) the Digimon itself has ≥2 effective colours.
        if ctx.game.effective_colors(ctx.registry, &inst.iid()).len() >= 2 {
            return true;
        }
        // (b) one of its DIGIVOLUTION cards (under the active top) has ≥2 PRINTED colours (Q1771).
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_colors().len() >= 2)
    })
}

fn main_top_gun(ctx: &Ctx) -> RunResult {
    // "delete 1 … with 4000 DP or less", raised to 7000 when the board condition holds ("instead").
    let cap: i32 = if has_two_color_digimon_or_under_card(ctx) {
        7000
    } else {
        4000
    };
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(CardNumber::new(cap).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-096",
    name: "トップガン",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
                "[Main] Delete 1 of your opponent's Digimon with 4000 DP or less. If you have a Digimon in play with 2 or more colors, or with 2 or more colors in one of its digivolution cards, delete 1 of your opponent's Digimon with 7000 DP or less instead.",
                "【メイン】DP4000以下の相手のデジモン1体を消滅させる。2色以上の自分のデジモンか、進化元に2色以上のカードを持つ自分のデジモンがいるとき、 代わりにDP7000以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值4000以下的數碼寶貝。場上存在我方2色以上的數碼寶貝，或進化元中持有2色以上卡片的數碼寶貝時，則消滅對方1隻DP值7000以下的數碼寶貝。",
                "【主要】消灭对方1只DP不高于4000的数码宝贝。当我方场上存在颜色为2种或更多的数码宝贝，或进化源中持有颜色为2种或更多的卡牌的数码宝贝时，则效果改为消灭对方1只DP不高于7000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_top_gun(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_top_gun(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-colour Digimon (red/blue) — the cap-raising condition (a).
    static RB: CardDef = CardDef {
        number: "T-RB",
        name: "RedBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 2-colour digivolution card (under a mono top) — the cap-raising condition (b), Q1771.
    static RB_UNDER: CardDef = CardDef {
        number: "T-RBU",
        name: "RedBlueEgg",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon at various effective DP.
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP7: CardDef = CardDef {
        number: "T-O7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // No 2-colour Digimon → cap is 4000: the 7000-DP opponent is NOT a target, the 4000-DP one is.
    #[test]
    fn main_caps_at_4000_without_two_color_board() {
        let reg = Registry::new(vec![&CARD, &RED, &OPP4, &OPP7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-RED"])); // mono red — does NOT raise the cap
        g.players[0].hand = vec!["BT8-096".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        g.players[1].battle.push(inst(11, &["T-O7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "cap 4000 → only the 4000-DP opponent is a target"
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000-DP opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 7000-DP opponent survives"
        );
    }

    // A 2-colour Digimon raises the cap to 7000 → the 7000-DP opponent becomes a target.
    #[test]
    fn main_caps_at_7000_with_two_color_digimon() {
        let reg = Registry::new(vec![&CARD, &RB, &OPP7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-RB"])); // red/blue — raises the cap
        g.players[0].hand = vec!["BT8-096".into()];
        g.players[1].battle.push(inst(10, &["T-O7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "cap 7000 → the 7000-DP opponent is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[1].battle.is_empty(),
            "the 7000-DP opponent deleted"
        );
    }

    // Q1771: a SINGLE 2-colour digivolution card (under a mono top) raises the cap.
    #[test]
    fn main_two_color_under_card_raises_cap() {
        let reg = Registry::new(vec![&CARD, &RED, &RB_UNDER, &OPP7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        // mono-red top with a red/blue under-card → condition (b).
        g.players[0].battle.push(inst(1, &["T-RBU", "T-RED"]));
        g.players[0].hand = vec!["BT8-096".into()];
        g.players[1].battle.push(inst(10, &["T-O7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[1].battle.is_empty(),
            "2-colour under-card raised the cap to 7000"
        );
    }

    // Q1771 negative: TWO mono under-cards (red + blue) do NOT count — needs ONE ≥2-colour card.
    #[test]
    fn main_two_mono_under_cards_do_not_raise_cap() {
        static BLUE: CardDef = CardDef {
            number: "T-BLU",
            name: "Bluemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED, &BLUE, &OPP7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        // top red, under = blue (mono) + red (mono) — NO single card has ≥2 colours.
        g.players[0]
            .battle
            .push(inst(1, &["T-BLU", "T-RED", "T-RED"]));
        g.players[0].hand = vec!["BT8-096".into()];
        g.players[1].battle.push(inst(10, &["T-O7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&10),
                        "cap stays 4000 → 7000-DP opponent not a target"
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "7000-DP opponent survives"
        );
    }

    // [Security] activates the [Main] (here: cap 4000, delete the 4000-DP opponent).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &RED, &OPP4]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, &["T-RED"])); // p1 attacker (mono red)
        g.players[0].security = vec!["BT8-096".into()];
        g.players[1].battle.push(inst(10, &["T-O4"])); // a 4000-DP target on p1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] deleted the 4000-DP opponent"
        );
    }
}
