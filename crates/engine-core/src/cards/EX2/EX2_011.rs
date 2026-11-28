//! EX2-011 Gallantmon（デュークモン） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Holy Warrior]/[Royal Knight].
//! Digivolve: Red Lv.5: Cost 4.
//! [Effect]
//!   [Your Turn] This Digimon gets +2000 DP.
//!   [Your Turn] While you have a red Tamer in play, add 2000 to the maximum DP you can choose with
//!     DP-based deletion effects.
//!   [When Attacking] Choose any number of your opponent's Digimon whose total DP adds up to 6000 or
//!     less and delete them.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3294/Q3295 — the "add 2000 to the maximum" line raises the numeric maximum shown by DP-based
//!                 deletion effects, but NOT a "≤ this Digimon's DP" threshold.
//!   Q3296 — this card's OWN [When Attacking] sum-cap (6000) IS raised by its "add 2000" line: with a
//!           red Tamer in play the sum-cap becomes 8000.
//!   Q3297 — the "add 2000" bonus also raises the maximum of the controller's OTHER deletion effects.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_011::ATTACK_SUM_PROMPT;

fn is_red_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.has_color(Color::Red)
}

/// box1 PROVIDER: "[Your Turn] While you have a red Tamer in play, add 2000 to the maximum …".
fn red_tamer_cap_bonus_condition(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        is_red_tamer(d)
    })
}

/// box2 `[When Attacking]`: sum-capped delete, cap = 6000 + the live DP-deletion-cap bonus (Q3296).
fn when_attacking_sum_delete(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus());
    let chosen =
        ctx.pick_digimons_sum_capped_prompt(Filter::opponent_digimon(), cap, &ATTACK_SUM_PROMPT)?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-011",
    name: "デュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-3",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Choose any number of your opponent's Digimon whose total DP adds up to 6000 or less and delete them.",
            "【アタック時】DPの合計が6000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。",
            "【攻擊時】選擇對方DP值合計6000以下的數碼寶貝，消滅全數所選擇的數碼寶貝。",
            "【攻击时】选择对方DP合计不高于6000的数码宝贝，消灭所有被选中的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_sum_delete(ctx),
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: red_tamer_cap_bonus_condition,
                grants: &[Modifier::DpDeletionCapBonus {
                    amount: 2000,
                    scope: DpDeletionCapScope::YourEffects,
                }],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DP3000: CardDef = CardDef {
        number: "T-3K",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DP4000: CardDef = CardDef {
        number: "T-4K",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTAMER",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box0 [Your Turn] +2000 DP: effective DP 14000 on your turn, 12000 on the opponent's.
    #[test]
    fn your_turn_plus_2000_dp() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-011"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            14000,
            "+2000 on your turn"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "no bonus on the opponent's turn"
        );
    }

    // box2 [When Attacking]: cap 6000, no red Tamer → delete two 3000s (total 6000).
    #[test]
    fn attack_sum_deletes_within_6000() {
        let reg = Registry::new(vec![&CARD, &DP3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-011"]));
        g.players[1].battle.push(inst(10, &["T-3K"]));
        g.players[1].battle.push(inst(11, &["T-3K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimonSumCapped { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both 3000s deleted (6000 cap)"
        );
    }

    // Q3296: with a red Tamer, box1 raises the sum-cap to 8000, so a 4000 + 4000 pair fits.
    #[test]
    fn red_tamer_raises_own_sum_cap_to_8000() {
        let reg = Registry::new(vec![&CARD, &DP4000, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-011"]));
        g.players[0].battle.push(inst(2, &["T-RTAMER"]));
        g.players[1].battle.push(inst(10, &["T-4K"]));
        g.players[1].battle.push(inst(11, &["T-4K"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_cap_8000 = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimonSumCapped {
                    dp_cap, options, ..
                } if options.contains(&10) => {
                    if dp_cap == 8000 {
                        saw_cap_8000 = true;
                    }
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_cap_8000, "red Tamer raised the sum-cap to 8000 (Q3296)");
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both 4000s deleted (8000 cap)"
        );
    }

    // Regression: "while you have a red Tamer in play" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer ⇒ the sum
    // cap is 8000 (Q3296) and both 4000s are deleted. (The printed read answered "blue": cap 6000.)
    #[test]
    fn a_tamer_that_is_red_only_by_effect_raises_own_sum_cap_to_8000() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BTAMER",
            name: "李健良",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DP4000, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-011"]));
        let mut tamer = inst(2, &["T-BTAMER"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(10, &["T-4K"]));
        g.players[1].battle.push(inst(11, &["T-4K"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_cap_8000 = false;
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10, 11])],
            |d| {
                if let DecisionKind::ChooseDigimonSumCapped { dp_cap, .. } = &d.kind {
                    saw_cap_8000 = *dp_cap == 8000;
                }
            },
        );
        assert!(saw_cap_8000, "the Tamer is red NOW ⇒ the sum-cap is 8000");
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both 4000s deleted (8000 cap)"
        );
    }
}
