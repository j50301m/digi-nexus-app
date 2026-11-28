//! BT6-094 Red Reamer（レッドリーマー） — option / red / Lv.— / DP — / play 4 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP6000以下の相手のデジモン1体を消滅させる。相手のデジモンが3体以上いるとき、代わりにDP13000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_094::DELETE_PICK;

fn delete_body(ctx: &Ctx) -> RunResult {
    // "If your opponent has 3 or more Digimon in play … 13000 or less instead" — the higher cap
    // replaces the base 6000 cap (a single deletion either way).
    let opp_count = ctx.all_digimons(Filter::opponent_digimon()).len();
    let cap: i32 = if opp_count >= 3 { 13000 } else { 6000 };
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(CardNumber::new(cap).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-094",
    name: "レッドリーマー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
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
                "[Main] Delete 1 of your opponent's Digimon with 6000 DP or less. If your opponent has 3 or more Digimon in play, delete 1 of your opponent's Digimon with 13000 DP or less instead.",
                "【メイン】DP6000以下の相手のデジモン1体を消滅させる。相手のデジモンが3体以上いるとき、代わりにDP13000以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值6000以下的數碼寶貝。場上存在對方的數碼寶貝3隻以上時，則消滅對方1隻DP值13000以下的數碼寶貝。",
                "【主要】消灭对方1只DP不高于6000的数码宝贝。当对方场上存在3只或更多数码宝贝时，则效果改为消灭对方1只DP不高于13000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A RED Digimon on the user's field satisfies the §4-22 colour requirement to USE this Red Option.
    static USER_RED: CardDef = CardDef {
        number: "T-URED",
        name: "Userredmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Fewer than 3 opp Digimon → only ≤6000 may be deleted (the 12000 can't be picked).
    #[test]
    fn base_cap_6000_when_under_three() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG, &USER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-094".into()];
        g.players[0].battle.push(stack_of(1, &["T-URED"])); // §4-22: a red Digimon to use the red Option
        g.players[1].battle.push(stack_of(20, &["T-SML"])); // 6000
        g.players[1].battle.push(stack_of(21, &["T-BIG"])); // 12000 (2 total < 3)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only the 6000 is a legal target; delete it.
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "6000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "12000 survives"
        );
    }

    // effect[1] [Security]: activates the same delete body off a security check — the attacker
    // (DP 6000, and only 1 opponent Digimon in play → base cap) is a legal, deletable target.
    #[test]
    fn security_deletes_the_attacker_under_base_cap() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-SML"])); // 6000 DP attacker
        g.players[0].security = vec!["BT6-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker was deleted via [Security]"
        );
    }

    // 3+ opp Digimon → the cap rises to 13000, so the 12000 can be deleted.
    #[test]
    fn raised_cap_13000_when_three_or_more() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG, &USER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-094".into()];
        g.players[0].battle.push(stack_of(1, &["T-URED"])); // §4-22: a red Digimon to use the red Option
        g.players[1].battle.push(stack_of(20, &["T-SML"]));
        g.players[1].battle.push(stack_of(21, &["T-BIG"])); // 12000
        g.players[1].battle.push(stack_of(22, &["T-SML"])); // 3 total
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![21])), StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 21),
            "12000 deleted"
        );
    }
}
