//! BT19-015 Gallantmon（デュークモン） — Digimon / Red / Lv.6 / DP 12000 / play cost 12 / Mega / Virus /
//!   [Holy Warrior] [Royal Knight].
//! Digivolve: Red Lv.5: Cost 4.
//! Effect: [When Digivolving] Delete 1 of your opponent's Digimon with 8000 DP or less. If this
//!           effect didn't delete, until the end of your opponent's turn, this Digimon gains
//!           ＜Piercing＞ and gets +3000 DP.
//!         [Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3070 — if the opponent has a choosable ≤8000 Digimon you MUST choose it (the delete is
//!        mandatory). Q3071 — choosing a Digimon that is then NOT deleted (e.g. a deletion-immune
//!        target) still counts as "didn't delete".

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_015::DELETE_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // N1: the shown numeric cap (8000) is augmented by the controller's DP-deletion-cap bonus.
    let cap = CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus());
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?;
    // "If this effect didn't delete" — read from the applied report (Q3071) → ＜Piercing＞ + 3000 DP
    // until the opponent's turn ends.
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::Piercing,
                duration: Duration::UntilNextTurn,
            },
            Op::ModifyDp {
                iid: me,
                delta: 3000,
                duration: Duration::UntilNextTurn,
            },
        ]))
    })
}

fn opponent_deleted_gain_2(ctx: &Ctx) -> RunResult {
    if opponent_digimon_deleted_on_your_turn(ctx) {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT19-015",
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
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, gain 2 memory.",
                "【自分のターン】[ターンに1回]相手のデジモンが消滅したとき、メモリー+2。",
                "【我方回合】［每回合1次］對方的數碼寶貝消滅時，記憶體+2。",
                "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Digimon with 8000 DP or less. If this effect didn't delete, until the end of your opponent's turn, this Digimon gains ＜Piercing＞ and gets +3000 DP.",
                "【進化時】DP8000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のターン終了まで、このデジモンは≪貫通≫を得て、DP+3000。",
                "【進化時】消滅對方1隻DP值8000以下的數碼寶貝。若以此效果沒有消滅，在對方回合結束前，此數碼寶貝獲得《貫通》、DP值+3000。",
                "【进化时】消灭对方1只DP不高于8000的数码宝贝。若通过此效果没有消灭，则直到对方的回合结束为止，此数码宝贝获得《贯通》效果，且DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_deleted_gain_2(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000), // exactly the cap → eligible
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000), // above the cap → not eligible
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn has_dp_buff(inst: &Instance, delta: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
    }

    fn game_with_gallantmon_under_lv5() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        // Gallantmon in hand, an Lv.5 red on the field to digivolve from.
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["BT19-015".into()];
        g
    }

    // [When Digivolving] with an eligible ≤8000 opponent → mandatory delete + (M1) +2 memory.
    #[test]
    fn when_digivolving_deletes_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &LV5, &WEAK]);
        let mut g = game_with_gallantmon_under_lv5();
        g.players[1].battle.push(inst(10, &["T-WK"])); // 8000 = eligible (forced)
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "opp ≤8000 deleted"
        );
        // memory 6 − 4 (Red Lv.5 digivolve cost) + 2 (the [Your Turn] deletion memory) = 4.
        assert_eq!(
            c.memory, 4,
            "+2 memory when the opponent's Digimon was deleted"
        );
    }

    // [When Digivolving] with NO eligible target → no delete; gains ＜Piercing＞ + 3000 DP.
    #[test]
    fn when_digivolving_no_target_grants_piercing_and_dp() {
        let reg = Registry::new(vec![&CARD, &LV5, &BIG]);
        let mut g = game_with_gallantmon_under_lv5();
        g.players[1].battle.push(inst(10, &["T-BG"])); // 9000 > cap → not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp not deleted (above cap)"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("デュークモン");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "gained ＜Piercing＞"
        );
        assert!(has_dp_buff(me, 3000), "gained +3000 DP");
    }

    // (Q3071): the only ≤8000 target can't be deleted by effects — the pick is still
    // mandatory (Q3070), the deletion is prevented, and "this effect didn't delete" is read from
    // the applied report ⇒ ＜Piercing＞ + 3000 DP.
    #[test]
    fn fallback_grants_piercing_and_dp_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV5, &IMMUNE]);
        let mut g = game_with_gallantmon_under_lv5();
        g.players[1].battle.push(inst(10, &["T-IMM"])); // 8000 ⇒ eligible, but immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune ≤8000 opp is still offered");
                    saw_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_pick,
            "the delete pick is mandatory even though the target is immune"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("デュークモン");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "Q3071: the target was chosen but not deleted ⇒ ＜Piercing＞"
        );
        assert!(has_dp_buff(me, 3000), "Q3071: … and +3000 DP");
        // No opponent Digimon was deleted ⇒ the [Your Turn] +2 never fired: 6 − 4 (digivolve) = 2.
        assert_eq!(c.memory, 2, "no deletion ⇒ no +2 memory");
    }
}
