//! EX2-010 WarGrowlmon（メガログラウモン） — Digimon / Red / Lv.5 / DP 8000 / play 8 / Ultimate / Virus / [Cyborg].
//! Digivolve: Red Lv.4: Cost 3.
//! [Effect]
//!   [When Attacking] Delete 1 of your opponent's Digimon with 4000 DP or less. If you have a red
//!     Tamer in play, delete 1 of your opponent's Digimon with 6000 DP or less instead.
//! [Inherited]
//!   [Your Turn] Add 1000 to the maximum DP you can choose with DP-based deletion effects.
//! [Security] (none)
//! Q&A:
//!   Q3291 — an "add X000 to the maximum" effect raises the numeric maximum SHOWN by DP-based
//!           deletion effects (e.g. a "3000 DP or less" becomes "4000 DP or less").
//!   Q3292 — it does NOT raise a "≤ this Digimon's DP" threshold (no numeric value shown).
//!   Q3293 — the inherited bonus adds to the maximum of ALL your DP-based deletion effects, not just
//!           the carrier's.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_010::ATTACK_DELETE_PROMPT;

/// "you have a red Tamer in play" — a battle-area Tamer that IS red now (§2-2,).
fn is_red_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.has_color(Color::Red)
}
fn controls_red_tamer(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, is_red_tamer)
}

fn when_attacking_delete(ctx: &Ctx) -> RunResult {
    let base: i32 = if controls_red_tamer(ctx) { 6000 } else { 4000 };
    let cap = CardNumber::new(base).plus(ctx.dp_deletion_cap_bonus());
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(cap),
        false,
        &ATTACK_DELETE_PROMPT,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX2-010",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Delete 1 of your opponent's Digimon with 4000 DP or less. If you have a red Tamer in play, delete 1 of your opponent's Digimon with 6000 DP or less instead.",
            "【アタック時】DP4000以下の相手のデジモン1体を消滅させる。赤の自分のテイマーがいるとき、代わりにDP6000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】消滅對方1隻DP值4000以下的數碼寶貝。場上存在我方紅色馴獸師時，則消滅對方1隻DP值6000以下的數碼寶貝。",
            "【攻击时】消灭对方1只DP不高于4000的数码宝贝。当我方的场上存在红色驯兽师时，则效果改为消灭对方1只DP不高于6000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_delete(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 1000,
                scope: DpDeletionCapScope::YourEffects,
            }],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DP5000: CardDef = CardDef {
        number: "T-5K",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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

    // Without a red Tamer the cap is 4000 → a 5000 foe is not deletable.
    #[test]
    fn attack_without_red_tamer_cannot_delete_5000() {
        let reg = Registry::new(vec![&CARD, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-010"]));
        g.players[1].battle.push(inst(10, &["T-5K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "5000 survives 4000 cap"
        );
    }

    // With a red Tamer the cap is 6000 → the 5000 foe is deletable.
    #[test]
    fn attack_with_red_tamer_deletes_5000() {
        let reg = Registry::new(vec![&CARD, &DP5000, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-010"]));
        g.players[0].battle.push(inst(2, &["T-RTAMER"]));
        g.players[1].battle.push(inst(10, &["T-5K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "5000 deleted with 6000 cap"
        );
    }

    // Regression: "if you have a red Tamer in play" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer ⇒ cap 6000
    // ⇒ the 5000 foe is deleted. (The printed read answered "blue": cap 4000, it survived.)
    #[test]
    fn attack_with_a_tamer_that_is_red_only_by_effect_deletes_5000() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BTAMER",
            name: "李健良",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DP5000, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-010"]));
        let mut tamer = inst(2, &["T-BTAMER"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(10, &["T-5K"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the Tamer is red NOW ⇒ cap 6000 ⇒ the 5000 foe was deleted"
        );
    }

    // Inherited PROVIDER: buried WarGrowlmon adds +1000 to the DP-deletion cap on the controller's turn only.
    #[test]
    fn inherited_provides_cap_bonus_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &DP5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-010", "T-5K"])); // EX2-010 buried (top = last)
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter().any(|m| matches!(
                m,
                Modifier::DpDeletionCapBonus {
                    amount: 1000,
                    scope: DpDeletionCapScope::YourEffects
                }
            )),
            "+1000 cap bonus on the controller's turn"
        );
        g.turn = 1;
        let mods_opp = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods_opp
                .iter()
                .any(|m| matches!(m, Modifier::DpDeletionCapBonus { .. })),
            "[Your Turn] only — nothing on the opponent's turn"
        );
    }
    #[test]
    fn inherited_bonus_changes_which_digimon_is_deleted() {
        crate::persistent_test_support::assert_deletion_cap(&CARD, 1000);
    }
}
