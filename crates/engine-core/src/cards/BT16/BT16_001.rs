//! BT16-001 Poromon（ポロモン） — digi-egg / red / Lv.2 / DP — / play — / In-Training / — / [Mini Bird].
//! Digivolve: (none).
//! Effect: (none)
//! Inherited: 【アタック時】[ターンに1回]このデジモンが2色以上なら、DP2000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_001::DELETE_PICK;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has 2 or more colors" — the carrier's effective colours (Q-idiom BT8-085).
    if ctx.game.effective_colors(ctx.registry, &me).len() < 2 {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(2000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT16-001",
    name: "ポロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINI_BIRD],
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
            "[When Attacking] [Once Per Turn] If this Digimon has 2 or more colors, delete 1 of your opponent's Digimon with 2000 DP or less.",
            "【アタック時】[ターンに1回]このデジモンが2色以上なら、DP2000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】［每回合1次］若此數碼寶貝2色以上，消滅對方1隻DP值2000以下的數碼寶貝。",
            "【攻击时】[每回合1次]若此数码宝贝的颜色为2种或更多，则消灭对方1只DP不高于2000的数码宝贝。",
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

    // A 2-colour carrier (red+blue) — its OWN colours are ≥2, so the inherited box fires.
    static TWO_COLOR: CardDef = CardDef {
        number: "T-2C",
        name: "Twocolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A mono-colour carrier (red only) — <2 colours, so the box does nothing.
    static ONE_COLOR: CardDef = CardDef {
        number: "T-1C",
        name: "Onecolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000), // ≤2000 (eligible)
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BF",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000), // >2000 (NOT eligible)
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: a 2-colour carrier deletes the ≤2000 opp; the >2000 one survives.
    #[test]
    fn two_color_carrier_deletes_le_2000() {
        let reg = Registry::new(vec![&CARD, &TWO_COLOR, &WEAK_FOE, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        let mut atk = stack_of(1, &["BT16-001", "T-2C"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-WF"], false)); // 2000 ≤2000 (eligible)
        g.players[1].battle.push(stack_of(11, &["T-BF"], false)); // 3000 >2000 (not eligible)
        g.players[1].security = vec!["T-WF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤2000 foe"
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
            "the ≤2000 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >2000 foe survives"
        );
    }

    // [When Attacking]: a mono-colour carrier never opens the delete (its own colours are <2).
    #[test]
    fn one_color_carrier_no_delete() {
        let reg = Registry::new(vec![&CARD, &ONE_COLOR, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        let mut atk = stack_of(1, &["BT16-001", "T-1C"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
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
        assert_eq!(picks, 0, "mono-colour carrier never offers the delete");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the foe survives"
        );
    }
}
