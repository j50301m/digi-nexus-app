//! BT8-011 Cyclonemon（サイクロモン） — digimon / red·black / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Dragonkin].
//! Digivolve: colors red·black; cost 2; level 3.
//! Effect: (none)
//! Inherited: 【アタック時】DP2000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_011::DELETE_PROMPT;

fn inherited_when_attacking_delete(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(2000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-011",
    name: "サイクロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
            colors: &[Color::Black],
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
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Delete 1 of your opponent's Digimon with 2000 DP or less.",
            "【アタック時】DP2000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】消滅對方1隻DP值2000以下的數碼寶貝。",
            "【攻击时】消灭对方1只DP不高于2000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking_delete(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier top that buries Cyclonemon (its [When Attacking] fires for the carrier).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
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
        level: CardNumber::new(3),
        dp: CardNumber::new(2000), // ≤ 2000 → deletable
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // > 2000 → not a target
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [When Attacking]: the carrier (with Cyclonemon underneath) attacks the player; the
    // inherited effect deletes a ≤2000 opponent Digimon. The 5000 foe is not offered.
    #[test]
    fn inherited_when_attacking_deletes_weak_opponent() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        // Carrier over Cyclonemon — the [When Attacking] is inherited from the under-card.
        g.players[0].battle.push(inst(1, &["BT8-011", "T-CAR"]));
        g.players[1].battle.push(inst(10, &["T-WEAK"])); // 2000 → deletable
        g.players[1].battle.push(inst(11, &["T-BIG"])); // 5000 → not a candidate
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
                    assert_eq!(options, vec![10], "only the ≤2000 Digimon is a target");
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
            "the 2000 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 5000 foe survived"
        );
    }

    // A bare Cyclonemon on the field (its OWN top) has NO printed [When Attacking] — the box is
    // inherited only, so attacking with Cyclonemon-as-top deletes nothing.
    #[test]
    fn not_active_as_top_card() {
        let reg = Registry::new(vec![&CARD, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT8-011"])); // Cyclonemon as the active top
        g.players[1].battle.push(inst(10, &["T-WEAK"]));
        let mut e = Engine::new(g, &reg);
        // Attacking the player raises NO delete decision (the effect is inherited, not printed).
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no inherited box fires from the top card"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was untouched"
        );
    }
}
