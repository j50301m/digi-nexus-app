//! EX8-001 Koromon（コロモン） — digi-egg / red / Lv.2 / DP — / play — / In-Training / — / [Lesser]·[LIBERATOR].
//! Digivolve: (none).
//! Effect: (none)
//! Inherited: 【アタック時】[ターンに1回]このデジモンが名称に「ティラノモン」を含むか特徴に「恐竜型」を持つなら、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::card_query::catalog::ex8_001 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_001::DELETE_PICK;

/// `[When Attacking][Once Per Turn]`: gate on the CARRIER having [Tyrannomon] in its name OR the
/// [Dinosaur] trait; then delete 1 opponent Digimon with ≤3000 effective DP.
fn when_attacking_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The gate reads the CARRIER's effective name / traits (not the egg's).
    let has_name = ctx.matches_name(&me, &query::NAME_CONTAINS_TYRANNOMON);
    let has_dino = top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::ex8_001::TRAIT_EXACT_1.matches(&d));
    if !has_name && !has_dino {
        return Ok(Outcome::Nothing);
    }
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX8-001",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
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
            "[When Attacking] [Once Per Turn] If this Digimon has [Tyrannomon] in its name or the [Dinosaur] trait, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【アタック時】[ターンに1回]このデジモンが名称に「ティラノモン」を含むか特徴に「恐竜型」を持つなら、DP3000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】［每回合1次］若此數碼寶貝名稱包含「巨龍獸」或擁有「恐龍型」特徵，消滅對方1隻DP值3000以下的數碼寶貝。",
            "【攻击时】[每回合1次]若此数码宝贝的名称中包含“巨龙兽”或拥有“恐龙型”特征，则消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_delete(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dinosaur]-trait Lv.3 carrier over Koromon → the trait gate matches.
    static DINO: CardDef = CardDef {
        number: "T-DINO",
        name: "ダイナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A [Tyrannomon]-named carrier (no [Dinosaur] trait) → the name gate matches.
    static TYRANNO: CardDef = CardDef {
        number: "T-TYR",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A carrier that matches neither gate.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤3000 DP opponent target.
    static FOE_SMALL: CardDef = CardDef {
        number: "T-FSM",
        name: "SmallFoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A >3000 DP opponent (never a target).
    static FOE_BIG: CardDef = CardDef {
        number: "T-FBG",
        name: "BigFoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g
    }

    // [When Attacking] with a [Dinosaur] carrier → delete the ≤3000 opponent Digimon; the >3000 one
    // survives (revert-sensitive: without the body no deletion happens).
    #[test]
    fn dinosaur_carrier_deletes_small_opponent() {
        let reg = Registry::new(vec![&CARD, &DINO, &FOE_SMALL, &FOE_BIG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-001", "T-DINO"])); // Koromon under Dinomon
        g.players[1].battle.push(inst(10, &["T-FSM"])); // ≤3000 → the delete target
        g.players[1].battle.push(inst(11, &["T-FBG"])); // >3000 → never a target
        g.players[1].security = vec!["T-FSM".into()]; // so the attack doesn't win the game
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
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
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
            "the ≤3000 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >3000 opponent survives"
        );
    }

    // A [Tyrannomon]-named carrier also satisfies the gate (name branch).
    #[test]
    fn tyrannomon_name_carrier_deletes_small_opponent() {
        let reg = Registry::new(vec![&CARD, &TYRANNO, &FOE_SMALL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-001", "T-TYR"]));
        g.players[1].battle.push(inst(10, &["T-FSM"]));
        g.players[1].security = vec!["T-FSM".into()];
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
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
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
            "[Tyrannomon] name gate fired the delete"
        );
    }

    // A carrier matching neither gate → no deletion (revert-proof: gate must hold).
    #[test]
    fn plain_carrier_does_not_delete() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FOE_SMALL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-001", "T-PLAIN"]));
        g.players[1].battle.push(inst(10, &["T-FSM"]));
        g.players[1].security = vec!["T-FSM".into()];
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
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "neither name nor trait matches → no deletion"
        );
    }
}
