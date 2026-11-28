//! BT1-079 Lillymon（リリモン） — Green Lv.5 Digimon, DP 6000, play cost 7, Ultimate, [Fairy], Data.
//! Digivolve: Lv.4 Green: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] Suspend 1 of your opponent's Digimon without ＜Blocker＞.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_079::SUSPEND_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-079",
    name: "リリモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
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
    traits: &[crate::TypeTrait::FAIRY],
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
            "[When Attacking] Suspend 1 of your opponent's Digimon without ＜Blocker＞.",
            "【アタック時】≪ブロッカー≫を持たない相手のデジモン1体をレストさせる。",
            "【攻擊時】使對方1隻未持有《格擋》的數碼寶貝休息。",
            "【攻击时】将对方1只没有《阻挡者》效果的数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // "without ＜Blocker＞": exclude opponent Digimon that currently have the keyword.
                let cands: Vec<Iid> = ctx
                    .all_digimons(Filter::opponent_digimon())
                    .into_iter()
                    .filter(|iid| !ctx.has_keyword(iid, Property::Blocker))
                    .collect();
                let target = ctx.pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?;
                Ok(Outcome::Sequence(
                    target.into_iter().map(|iid| Op::Suspend { iid }).collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn suspends_the_only_non_blocker() {
        // One ＜Blocker＞ + one plain opponent; the plain one is the sole legal target (forced).
        // The ＜Blocker＞ is set suspended so it can't redirect the player-attack (no block prompt),
        // keeping the test focused on Lillymon's "without ＜Blocker＞" target filter.
        let reg = Registry::new(vec![&CARD, &TOP, &PLAIN, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-079", "T-TOP"], false));
        g.players[1].battle.push(stack_of(20, &["T-BLK"], true)); // <Blocker>, excluded + can't block
        g.players[1].battle.push(stack_of(21, &["T-PLAIN"], false)); // the target
        g.players[1].security = vec!["T-PLAIN".into()]; // so the player-attack resolves cleanly
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // The suspend pick excludes the ＜Blocker＞ (iid 20); only the plain iid 21 is offered.
        match e.decision().expect("suspend pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![21]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![21])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .unwrap()
                .suspended
        );
    }

    #[test]
    fn no_non_blocker_target_does_nothing() {
        let reg = Registry::new(vec![&CARD, &TOP, &PLAIN, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-079", "T-TOP"], false));
        g.players[1].battle.push(stack_of(20, &["T-BLK"], true)); // only a (suspended) Blocker
        g.players[1].security = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        // No suspend target → no prompt at all (reaching Idle directly proves the effect was inert).
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[1].security.is_empty(),
            "the player-attack resolved (security checked)"
        );
    }
}
