//! BT3-017 Valkyrimon（ヴァルキリモン） — digimon / red / Lv.6 / DP 9000 / play 11 / Mega / Free / [Warrior].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: 【進化時】DP4000以下の相手のデジモン1体を消滅させる。【アタック時】DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_017::DELETE_PICK;

fn delete_le_4000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT3-017",
    name: "ヴァルキリモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WARRIOR],
    effect_texts: &[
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【進化時】DP4000以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅對方1隻DP值4000以下的數碼寶貝。",
                "【进化时】消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【アタック時】DP4000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值4000以下的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于4000的数码宝贝。",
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
                run: |ctx| delete_le_4000(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le_4000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The red Lv.5 Valkyrimon digivolves from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: the ≤4000 opponent Digimon is deleted; the 6000 one is out of range.
    #[test]
    fn when_digivolving_deletes_a_weak_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &WEAK, &BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT3-017".into()];
        g.players[0].deck = vec!["T-F".into()]; // §8-1-3 bonus draw source
        g.players[1].battle = vec![
            stack_of(2, &["T-WEAK"], false),
            stack_of(3, &["T-BIG"], false),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&2));
                    assert!(!options.contains(&3), "the 6000 Digimon is out of range");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 2));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 3));
    }

    // effect[1] [When Attacking]: same delete-≤4000 body, driven by a real attack.
    #[test]
    fn when_attacking_deletes_a_weak_opponent() {
        let reg = Registry::new(vec![&CARD, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT3-017"], false));
        g.players[1].battle = vec![
            stack_of(2, &["T-WEAK"], false),
            stack_of(3, &["T-BIG"], false),
        ];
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&2));
                    assert!(!options.contains(&3), "the 6000 Digimon is out of range");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤4000 opponent was deleted via [When Attacking]"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 3));
    }
}
