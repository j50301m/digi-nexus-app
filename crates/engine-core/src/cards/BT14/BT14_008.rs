//! BT14-008 Gizamon（ギザモン） — digimon / red / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Sea Animal].
//! Digivolve: colors red; cost 0; level 2.
//! Effect: (none)
//! Inherited: 【アタック時】［ターンに1回］DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_008::DELETE_PICK;

fn inherited_when_attacking_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT14-008",
    name: "ギザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SEA_ANIMAL],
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
            "[When Attacking][Once Per Turn] Delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【アタック時】［ターンに1回］DP3000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】［每回合1次］消滅對方1隻DP值3000以下的數碼寶貝。",
            "【攻击时】[每回合1次]消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking_delete(ctx),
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
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_3K: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_5K: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: delete the ≤3000 opponent; the 5000 one is out of range.
    #[test]
    fn deletes_le_3000_on_attack() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_3K, &OPP_5K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // Gizamon under HOST; carrier attacks the player.
        g.players[0]
            .battle
            .push(inst(1, &["BT14-008", "T-HOST"], false));
        g.players[1].battle.push(inst(10, &["T-O3"], false));
        g.players[1].battle.push(inst(11, &["T-O5"], false));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
            "deleted the ≤3000 opp"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 5000 opp survives"
        );
    }
}
