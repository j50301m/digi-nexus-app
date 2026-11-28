//! BT18-001 DemiMeramon（プチメラモン） — digi-egg / red / Lv.2 / DP — / play — / In-Training / — / [Flame].
//! Digivolve: (none).
//! Effect: (none)
//! Inherited: 【アタック時】[ターンに1回]赤の自分のテイマーがいるなら、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_001::DELETE_PICK;

/// "If you have a red Tamer" — the controller has at least one red Tamer in the battle area.
fn has_red_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
    })
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !has_red_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-001",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If you have a red Tamer, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【アタック時】[ターンに1回]赤の自分のテイマーがいるなら、DP3000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】［每回合1次］若場上存在我方紅色馴獸師，消滅對方1隻DP值3000以下的數碼寶貝。",
            "【攻击时】[每回合1次]若我方的场上存在红色驯兽师，则消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤3000 (eligible)
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BF",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // >3000 (not eligible)
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking] with a red Tamer in play → delete the ≤3000 foe; the >3000 one survives.
    #[test]
    fn deletes_le_3000_when_red_tamer() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_TAMER, &WEAK_FOE, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT18-001", "T-CAR"], false));
        g.players[0].battle.push(stack_of(2, &["T-RT"], false)); // a red Tamer
        g.players[1].battle.push(stack_of(10, &["T-WF"], false)); // 3000 ≤3000 eligible
        g.players[1].battle.push(stack_of(11, &["T-BF"], false)); // 4000 >3000 not eligible
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤3000 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >3000 foe survives"
        );
    }

    // No red Tamer (only a blue Tamer) → the gate fails, the delete never opens.
    #[test]
    fn no_delete_without_red_tamer() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLUE_TAMER, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT18-001", "T-CAR"], false));
        g.players[0].battle.push(stack_of(2, &["T-BT"], false)); // a blue Tamer (wrong colour)
        g.players[1].battle.push(stack_of(10, &["T-WF"], false));
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        let mut picks = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                picks += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(picks, 0, "no red Tamer → the delete never offered");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the foe survives"
        );
    }

    // Regression: "if you have a red Tamer" is the Tamer's CURRENT colour. A printed-blue
    // Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the delete opens.
    // (The printed read answered "blue" and never offered it.)
    #[test]
    fn deletes_with_a_tamer_that_is_red_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLUE_TAMER, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT18-001", "T-CAR"], false));
        let mut tamer = stack_of(2, &["T-BT"], false); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(stack_of(10, &["T-WF"], false));
        g.players[1].security = vec!["T-WF".into()];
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
            "the Tamer is red NOW ⇒ the ≤3000 foe was deleted"
        );
    }
}
