//! BT23-051 Golemon（ゴーレモン） — digimon / black·red / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Mineral]·[Hudie]·[CS].
//! Digivolve: colors black·red; cost 3; level 3.
//! Effect: [特殊進化] 〔進化〕特徴に「CS」を持つLv.3:コスト2
//! ≪連携≫≪ブロッカー≫【お互いのターン】[ターンに1回]このデジモンがレストしたとき、DP4000以下の相手のデジモン1体を消滅させる。【自分のターン】このデジモンは相手のデジモンにアタックできない。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_051::DELETE_PICK;

/// `[All Turns][Once Per Turn]` when THIS Digimon suspends → delete 1 opponent Digimon ≤4000 DP.
fn when_suspended_delete(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends" (broadcast event)
    }
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Delete { iid: target }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT23-051",
    name: "ゴーレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed "Black·Red Lv.3 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MINERAL,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Alliance, Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon suspends, delete 1 of your opponent's Digimon with 4000 DP or less.",
            "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、DP4000以下の相手のデジモン1体を消滅させる。",
            "【雙方回合】［每回合1次］此數碼寶貝休息時，消滅對方1隻DP值4000以下的數碼寶貝。",
            "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，消灭对方1只DP不高于4000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_suspended_delete(ctx),
        },
    )],
    // [Your Turn] This Digimon can't attack your opponent's Digimon (N9).
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::AttackDigimon)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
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
    // A Main-phase helper that suspends iid 1 by effect.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [All Turns][OPT]: an effect suspends Golemon → delete the ≤4000-DP opponent (the 6000-DP one
    // is not a candidate).
    #[test]
    fn when_suspended_deletes_small_opponent() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-051"], false));
        g.players[0].battle.push(inst(9, &["T-SUS"], false));
        g.players[1].battle.push(inst(10, &["T-SMALL"], false));
        g.players[1].battle.push(inst(11, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "the 4000-DP Digimon is a candidate");
                    assert!(
                        !options.contains(&11),
                        "the 6000-DP Digimon exceeds the cap"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4000-DP Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6000-DP Digimon survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Golemon stays suspended"
        );
    }

    // N9: on YOUR turn, Golemon can't declare an attack on an opponent Digimon — the player attack
    // stays legal.
    #[test]
    fn your_turn_cant_attack_digimon_but_can_attack_player() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-051"], false));
        g.players[1].battle.push(inst(10, &["T-SMALL"], true)); // suspended — otherwise legal
        g.players[1].security = vec![SecCard::down("T-SMALL".into())];
        let reader = crate::sim::Reader::new(&g, &reg);
        assert!(
            !reader.can_attack(1, crate::AttackTargetData::Digimon(10)),
            "[Your Turn]: the Digimon-targeted declaration is barred (Restriction::AttackDigimon)"
        );
        assert!(
            reader.can_attack(1, crate::AttackTargetData::Player),
            "the player attack stays legal"
        );
        // On the OPPONENT's turn the [Your Turn] persistent is dormant (no modifier).
        g.turn = 1;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackDigimon)),
            "the restriction is [Your Turn]-scoped"
        );
    }
}
