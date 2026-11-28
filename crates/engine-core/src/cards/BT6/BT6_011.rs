//! BT6-011 BaoHuckmon（バオハックモン） — digimon / red / Lv.4 / DP 6000 / play 5 / Champion / Data / [Dinosaur].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: (none)
//! Inherited: 【アタック時】［ターンに1回］名称に「シスタモン」を含む自分のデジモンがいるとき、DP5000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::card_query::catalog::bt6_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_011::DELETE_PROMPT;

fn inherited_delete(ctx: &Ctx) -> RunResult {
    // "If you have a Digimon with [Sistermon] in its name in play".
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::NAME_CONTAINS_1)
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-011",
    name: "バオハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If you have a Digimon with [Sistermon] in its name in play, delete 1 of your opponent's Digimon with 5000 DP or less.",
            "【アタック時】［ターンに1回］名称に「シスタモン」を含む自分のデジモンがいるとき、DP5000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】［每回合1次］場上存在我方名稱包含「修女獸」的數碼寶貝時，消滅對方1隻DP值5000以下的數碼寶貝。",
            "【攻击时】[每回合1次]当我方场上存在名称中包含“修女兽”的数码宝贝时，消灭对方1只DP不高于5000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_delete(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 red attacker carrying BaoHuckmon.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SISTER: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000), // ≤ 5000 ⇒ deletable
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000), // > 5000 ⇒ not a target
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn deletes_when_you_have_a_sistermon() {
        let reg = Registry::new(vec![&CARD, &TOP, &SISTER, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-011", "T-TOP"], false)); // attacker w/ BaoHuckmon
        g.players[0].battle.push(stack_of(2, &["T-SIS"], false)); // a Sistermon in play
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], true)); // suspended ≤5000 target
        g.players[1].battle.push(stack_of(11, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        // attack the suspended weak target (legal §11-2-7-1). The [When Attacking] then raises a
        // labeled ChooseDigimon over the ≤5000 opponent Digimon — a single candidate still PROMPTS
        // (a forced single target is shown/confirmed, not auto-applied), so drive it.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("a decision")
                .kind
                .selection_kind()
                .clone();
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
        assert_eq!(r, StepResult::Idle);
        // The [When Attacking] deletes the chosen ≤5000 opponent Digimon (T-WEAK = iid 10).
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤5000 target deleted"
        );
    }

    #[test]
    fn no_delete_without_sistermon_player_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &SISTER, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-011", "T-TOP"], false)); // no Sistermon
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], false)); // a ≤5000 Digimon, not attacked
        g.players[1].security = vec!["T-WEAK".into()]; // 1 security so the player attack resolves
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        // With no Sistermon, the ≤5000 opponent Digimon survives (the inherited delete never fired).
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }
}
