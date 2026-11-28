//! ST18-01 Fluffymon（フラフィモン） — Green Digi-Egg, Lv.2, In-Training, [Mini Bird][LIBERATOR].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] You may suspend 1 other Digimon with as much or
//!            less DP as this Digimon.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_01::SUSPEND_PROMPT;

fn inherited_attack_suspend(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "with as much or less DP as this Digimon" — the cap is the host's CURRENT effective DP.
    let cap = ctx.dp(&host);
    // "1 OTHER Digimon" (either side, exclude the host) with effective DP ≤ cap. Optional ("may").
    let target = ctx.pick_digimon_prompt(
        Filter::any_digimon().exclude(Some(host)).max_dp(cap),
        true,
        &SUSPEND_PROMPT,
    )?;
    Ok(match target {
        Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST18-01",
    name: "フラフィモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINI_BIRD, crate::TypeTrait::LIBERATOR],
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
            "[When Attacking] [Once Per Turn] You may suspend 1 other Digimon with as much or less DP as this Digimon.",
            "【アタック時】[ターンに1回]このデジモンのDP以下の他のデジモン1体をレストできる。",
            "【攻擊時】［每回合1次］1隻DP值低於等於此數碼寶貝的其他數碼寶貝可以休息。",
            "【攻击时】[每回合1次]可以将另1只DP不高于此数码宝贝DP的数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_attack_suspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SUSPENDED_TGT: CardDef = CardDef {
        number: "T-STG",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW_DP: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000), // ≤ 5000 host → a legal suspend target
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HIGH_DP: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000), // > 5000 host → NOT a legal suspend target
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // p0 host (egg underneath, DP 5000) attacks p1's suspended 3000 Digimon. The inherited
    // [When Attacking] offers to suspend 1 other Digimon with DP ≤ 5000.
    fn setup() -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &HOST, &SUSPENDED_TGT, &LOW_DP, &HIGH_DP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        // p0: host with Fluffymon as its digivolution card (egg under the Rookie).
        g.players[0].battle = vec![inst(1, &["ST18-01", "T-HOST"], false)];
        // p1: a suspended target to attack + a low-DP and a high-DP unsuspended Digimon.
        g.players[1].battle = vec![
            inst(2, &["T-STG"], true),
            inst(3, &["T-LOW"], false),
            inst(4, &["T-HIGH"], false),
        ];
        (reg, g)
    }

    #[test]
    fn suspends_a_le_dp_digimon_on_attack() {
        let (reg, g) = setup();
        let mut e = Engine::new(g, &reg);
        // Attack the suspended p1 Digimon (iid 2). The inherited [When Attacking] then asks
        // yes/no, then to pick a ≤5000-DP other Digimon — pick the 4000 one (iid 3).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The host (1) and the 6000-DP Digimon (4) are NOT legal; the 4000 one (3) is.
                    assert!(options.contains(&3), "low-DP target must be legal");
                    assert!(!options.contains(&4), "high-DP target must be excluded");
                    assert!(!options.contains(&1), "the host itself must be excluded");
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "the 4000-DP Digimon should be suspended by Fluffymon's inherited effect"
        );
    }
}
