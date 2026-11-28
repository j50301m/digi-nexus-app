//! BT8-109 Flame Hellscythe（フレイムヘルサイズ） — Purple/Yellow Option, play cost 6.
//! Effect: [Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, you may play 1 purple
//!         or yellow Digimon card with 6000 DP or less from your trash without paying its memory cost.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Two boxes share one `[Main]` body (effect[0] Hand, effect[1] Security):
//!   1. "1 of your opponent's Digimon gets -6000 DP for the turn" — a single labeled pick →
//!      `Op::ModifyDp { -6000, ThisTurn }`. No opponent Digimon ⇒ that step does nothing, but the
//!      effect continues to step 2.
//!   2. "you may play 1 purple or yellow Digimon card with 6000 DP or less from your trash, free" — a
//!      gated optional play-from-trash (`common::play_one_card_from_zones_step` over `[Zone::Trash]`)
//!      with the `purple_or_yellow_le_6000_digimon` predicate (a Digimon whose PRINTED colours include
//!      Purple OR Yellow AND printed DP ≤ 6000). The helper prompts the yes/no gate then the card pick,
//!      and plays it FREE via `Op::PlayCardFromZone`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_109::DEBUFF_PICK;

/// "1 purple or yellow Digimon card with 6000 DP or less" — PRINTED colours (Purple OR Yellow) AND
/// PRINTED DP ≤ 6000 (the card is in the trash, so printed stats).
fn purple_or_yellow_le_6000_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Purple)
            || d.printed_colors().contains(&Color::Yellow))
        && d.is_dp_at_most(6000)
}

fn main_flame_hellscythe(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "1 of your opponent's Digimon gets -6000 DP for the turn."
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid,
            delta: -6000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        play_from_trash(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| play_from_trash(ctx)))
    }
}

fn play_from_trash(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Trash], purple_or_yellow_le_6000_digimon)
}

pub static CARD: CardDef = CardDef {
    number: "BT8-109",
    name: "フレイムヘルサイズ",
    card_type: CardType::Option,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(6),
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
                "[Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, you may play 1 purple or yellow Digimon card with 6000 DP or less from your trash without paying its memory cost.",
                "【メイン】このターンの間、相手のデジモン1体をDP-6000。その後、自分のトラッシュから、紫か黄のDP6000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-6000。之後，從我方廢卡區中，1張紫色或黃色DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】本回合中，对方1只数码宝贝的DP-6000。此后，可以从我方的废弃区中，不支付费用登场1张DP不高于6000的紫色或黄色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_flame_hellscythe(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_flame_hellscythe(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // §4-22 colour fodder for the purple/yellow Option: purple+yellow matches BOTH required colours
    // (every Option colour must be matched by a field Digimon/Tamer to USE it from hand).
    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "PurpleYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent at 6000 DP: -6000 drops it to 0 → deleted.
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A purple Lv.4 6000-DP trash target (eligible to play free).
    static PUR6: CardDef = CardDef {
        number: "T-P6",
        name: "Purple6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A purple Lv.5 7000-DP trash card (NOT eligible — DP > 6000).
    static PUR7: CardDef = CardDef {
        number: "T-P7",
        name: "Purple7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: -6000 deletes the 6000-DP opponent, then play a purple 6000-DP Digimon from trash free.
    #[test]
    fn main_debuffs_then_plays_eligible_trash_digimon() {
        let reg = Registry::new(vec![&CARD, &PUR, &OPP6, &PUR6, &PUR7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-PUR"));
        g.players[0].hand = vec!["BT8-109".into()];
        g.players[0].trash = vec!["T-P6".into(), "T-P7".into()]; // P6 eligible, P7 not (7000 DP)
        g.players[1].battle.push(inst(10, "T-O6"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // the -6000 target
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 10),
                        0,
                        "DP applies before the independent may"
                    );
                    assert!(
                        e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "no rule check within the box"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the 6000-DP purple is eligible; the 7000-DP one is excluded.
                    assert!(
                        options.iter().any(|c| c == "T-P6") && !options.iter().any(|c| c == "T-P7")
                    );
                    let idx = options.iter().position(|c| c == "T-P6").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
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
            "6000-DP opponent deleted by -6000"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P6")),
            "the purple 6000-DP Digimon was played from trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-P6"),
            "left the trash"
        );
    }

    // [Main]: declining the play gate applies only the -6000 (no play).
    #[test]
    fn main_decline_play_only_debuffs() {
        let reg = Registry::new(vec![&CARD, &PUR, &OPP6, &PUR6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-PUR"));
        g.players[0].hand = vec!["BT8-109".into()];
        g.players[0].trash = vec!["T-P6".into()];
        g.players[1].battle.push(inst(10, "T-O6"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-P6"),
            "trash Digimon NOT played (declined)"
        );
    }

    // [Security] activates the [Main].
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &PUR, &OPP6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-PUR")); // p1 attacker
        g.players[0].security = vec!["BT8-109".into()];
        g.players[1].battle.push(inst(10, "T-O6")); // p1's 6000-DP Digimon
        // p0 (security owner) has an empty trash → step 2 finds no candidate (no gate).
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
            "[Security] [Main] -6000 deleted it"
        );
    }
}
