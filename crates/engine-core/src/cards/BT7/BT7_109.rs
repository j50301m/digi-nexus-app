//! BT7-109 Dead or Alive（デッド・オア・アライブ） — Purple Option, play cost 8.
//! Effect: [Main] Play 1 purple level 5 Digimon card from your trash without paying its memory cost.
//!         If there are 10 or more cards in your trash, you may play 1 Digimon card with [Lucemon] in
//!         its name without paying its memory cost instead.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` (`When::Main`/`When::Security`, one body): the base mode plays 1 PURPLE level-5 Digimon
//!   from the trash for free. IF the trash has ≥10 cards, the player MAY INSTEAD play 1 Digimon with
//!   [Lucemon] in its NAME (any level/colour) from the trash for free. Q1676: with ≥10 cards you may
//!   STILL choose the base purple-Lv5 mode — so when the trash gate holds, offer a labeled mode choice
//!   between the two; otherwise only the base. Each mode is a mandatory pick over its trash candidates
//!   (a play-from-trash is mandatory "Play 1 …" when able). No candidate for the chosen mode ⇒ no-op.
//! - `[Security]`: activates the same `[Main]`.

use crate::card_query::catalog::bt7_109 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_109::MODE_LUCEMON;
use crate::decision::prompt::catalog::bt7_109::MODE_PROMPT;
use crate::decision::prompt::catalog::bt7_109::MODE_PURPLE5;

use crate::decision::prompt::catalog::bt7_109::LUCEMON_PICK;
use crate::decision::prompt::catalog::bt7_109::PURPLE5_PICK;

fn purple_level5_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(5)
        && d.printed_colors().contains(&Color::Purple)
}

fn lucemon_named_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_LUCEMON.matches(&d)
}

/// Play one trash card matching `accept` for free (mandatory pick over the trash candidates).
fn play_one_from_trash(ctx: &Ctx, accept: fn(LiveCard<'_>) -> bool, pick: &PromptRef) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(accept))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx
        .for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 1, 1, pick),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((index, _)) = cands.get(j).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

fn dead_or_alive(ctx: &Ctx) -> RunResult {
    let ten_plus = ctx.game.trash_len(ctx.controller) >= 10;
    if ten_plus {
        // Q1676: with ≥10 cards either mode is available — let the player choose.
        match ctx.pick_mode_prompt(&[&MODE_PURPLE5, &MODE_LUCEMON], &MODE_PROMPT)? {
            1 => play_one_from_trash(ctx, lucemon_named_digimon, &LUCEMON_PICK),
            _ => play_one_from_trash(ctx, purple_level5_digimon, &PURPLE5_PICK),
        }
    } else {
        play_one_from_trash(ctx, purple_level5_digimon, &PURPLE5_PICK)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT7-109",
    name: "デッド・オア・アライブ",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(8),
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
                "[Main] Play 1 purple level 5 Digimon card from your trash without paying its memory cost. If there are 10 or more cards in your trash, you may play 1 Digimon card with [Lucemon] in its name without paying its memory cost instead.",
                "【メイン】自分のトラッシュから、紫のLv.5のデジモンカード1枚をコストを支払わずに登場させる。自分のトラッシュが10枚以上あるとき、代わりにカード名に「ルーチェモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】從我方廢卡區中，使1張紫色Lv.5的數碼寶貝卡不需耗費消耗值即可登場。我方廢卡區有10張卡片以上時，則1張卡片名稱包含「光明獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】从我方的废弃区中，不支付费用登场1张Lv.5的紫色数码宝贝卡牌。当我方的废弃区中有10张或更多卡牌时，则效果可以改为不支付费用登场1张名称中包含“光明兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dead_or_alive(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dead_or_alive(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.5 Digimon — the base-mode trash target (and a §4-22 purple source if on field).
    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lucemon-named Digimon (NOT purple, NOT Lv.5) — only the ≥10 mode can play it.
    static LUCEMON6: CardDef = CardDef {
        number: "T-LUC6",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // printed DP so a FILLER-topped field attacker isn't trashed by §17-1-3-2-1
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple source for §4-22 when using the Option from hand.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base(trash: Vec<CardId>) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-109".into()];
        g.players[0].battle.push(inst(1, &["T-SRC"])); // §4-22 purple source
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        g
    }

    // Base (< 10 trash): only the purple Lv.5 mode — no mode prompt; play the purple Lv.5 from trash.
    #[test]
    fn base_plays_purple_lv5_under_ten_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &LUCEMON6, &FILLER, &SRC]);
        let g = base(vec!["T-P5".into(), "T-LUC6".into(), "T-FILL".into()]); // 3 < 10
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // No mode prompt; a single card pick over the purple-Lv5 candidates (only T-P5).
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().any(|c| c == "T-P5")
                            && !options.iter().any(|c| c == "T-LUC6")
                    );
                    let idx = options.iter().position(|c| c == "T-P5").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P5")),
            "purple Lv.5 played from trash"
        );
    }

    // Q1676: with ≥10 trash, the player may choose the [Lucemon] mode and play a non-purple Lucemon.
    #[test]
    fn ten_plus_trash_enables_lucemon_mode() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &LUCEMON6, &FILLER, &SRC]);
        let mut trash = vec!["T-P5".to_string(), "T-LUC6".to_string()];
        trash.extend((0..9).map(|_| "T-FILL".to_string())); // total 11 ≥ 10
        let mut e = Engine::new(base(trash), &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // [Lucemon] mode
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().any(|c| c == "T-LUC6"),
                        "Lucemon candidate present"
                    );
                    let idx = options.iter().position(|c| c == "T-LUC6").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LUC6")),
            "Lucemon played from trash via the ≥10 mode"
        );
    }

    // Q1676: with ≥10 trash, the player may STILL choose the base purple-Lv5 mode.
    #[test]
    fn ten_plus_trash_still_allows_base_mode() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &LUCEMON6, &FILLER, &SRC]);
        let mut trash = vec!["T-P5".to_string(), "T-LUC6".to_string()];
        trash.extend((0..9).map(|_| "T-FILL".to_string()));
        let mut e = Engine::new(base(trash), &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // base purple Lv.5
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-P5").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P5")),
            "base purple-Lv5 mode still available with ≥10 trash"
        );
    }

    // [Security]: activates the same [Main] (here < 10 trash → base purple-Lv5 play).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"])); // p1 attacker
        g.players[0].security = vec!["BT7-109".into()];
        g.players[0].trash = vec!["T-P5".into()]; // a purple Lv.5 for the defender to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P5")),
            "[Security] played the purple Lv.5 from the owner's trash"
        );
    }
}
