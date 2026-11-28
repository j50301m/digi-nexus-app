//! BT18-003 Wanyamon（ワニャモン） — Digimon (Digi-Egg) / Yellow / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] If you have a yellow Tamer, 1 of your opponent's
//!            Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! - Inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`): live
//!   while Wanyamon sits under the attacking carrier. The gate "If you have a yellow Tamer" reads the
//!   CONTROLLER's board (any yellow Tamer in the battle area). No yellow Tamer → nothing. Then 1
//!   opponent Digimon gets -2000 DP for the turn (`Op::ModifyDp { delta: -2000, ThisTurn }`,
//!   mandatory when a target exists; the -2000 can drop a Digimon to/below 0, but ModifyDp alone
//!   never deletes — §17 the rule check handles a ≤0 DP).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_003::DEBUFF_PICK;

/// "If you have a yellow Tamer" — the controller has at least one yellow Tamer in the battle area.
fn has_yellow_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
    })
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !has_yellow_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-003",
    name: "ワニャモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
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
            "[When Attacking] [Once Per Turn] If you have a yellow Tamer, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック時】[ターンに1回]黄の自分のテイマーがいるなら、ターン終了まで、相手のデジモン1体をDP-2000。",
            "【攻擊時】［每回合1次］若場上存在我方黃色馴獸師，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】[每回合1次]若我方的场上存在黄色驯兽师，则直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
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
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking] with a yellow Tamer → the chosen foe loses 2000 DP for the turn.
    #[test]
    fn debuffs_opp_when_yellow_tamer() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &YELLOW_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT18-003", "T-CAR"], false));
        g.players[0].battle.push(stack_of(2, &["T-YT"], false)); // a yellow Tamer
        g.players[1].battle.push(stack_of(10, &["T-FOE"], false)); // 5000 DP
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 2000,
            "the foe lost 2000 DP"
        );
    }

    // No yellow Tamer (only a red one) → the gate fails, no debuff offered.
    #[test]
    fn no_debuff_without_yellow_tamer() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT18-003", "T-CAR"], false));
        g.players[0].battle.push(stack_of(2, &["T-RT"], false)); // a red Tamer (wrong colour)
        g.players[1].battle.push(stack_of(10, &["T-FOE"], false));
        g.players[1].security = vec!["T-FOE".into()];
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
        assert_eq!(picks, 0, "no yellow Tamer → no debuff");
        assert_eq!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|_| ()),
            Some(())
        );
    }

    // Regression: "if you have a yellow Tamer" is the Tamer's CURRENT colour. A
    // printed-red Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer — the
    // debuff fires. (The printed read answered "red" and offered nothing.)
    #[test]
    fn debuffs_with_a_tamer_that_is_yellow_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT18-003", "T-CAR"], false));
        let mut tamer = stack_of(2, &["T-RT"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(stack_of(10, &["T-FOE"], false));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000 - 2000,
            "the Tamer is yellow NOW ⇒ the foe lost 2000 DP"
        );
    }
}
