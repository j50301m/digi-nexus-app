//! BT6-015 SaviorHuckmon（セイバーハックモン） — Red Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Dragonkin], Data.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: [When Digivolving] You may play 1 Digimon card with [Sistermon] in its name from your
//!         hand without paying its memory cost.
//! Inherited: [When Attacking][Once Per Turn] If you have a Digimon with [Sistermon] in its name in
//!            play, unsuspend this Digimon.
//! Security: (none)

use crate::card_query::catalog::bt6_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_015::PLAY_SISTERMON;

fn when_digivolving_play_sistermon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |argument_0| {
            sistermon_digimon(&argument_0, &crate::card_query::catalog::bt6_015::PRINTED_1)
        },
        &PLAY_SISTERMON,
    )
}

fn inherited_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::PRINTED_1)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-015",
    name: "セイバーハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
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
    traits: &[crate::TypeTrait::DRAGONKIN],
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
                "[When Digivolving] You may play 1 Digimon card with [Sistermon] in its name from your hand without paying its memory cost.",
                "【進化時】自分の手札から、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have a Digimon with [Sistermon] in its name in play, unsuspend this Digimon.",
                "【アタック時】［ターンに1回］名称に「シスタモン」を含む自分のデジモンがいるとき、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］場上存在我方名稱包含「修女獸」的數碼寶貝時，此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]当我方场上存在名称中包含“修女兽”的数码宝贝时，将此数码宝贝转换为活跃状态。",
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
                run: |ctx| when_digivolving_play_sistermon(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static VICT: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn digivolving_plays_a_sistermon_for_free_when_accepted() {
        let reg = Registry::new(vec![&CARD, &BASE, &SISTER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].battle.push(stack_of(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT6-015".into(), "T-SIS".into()];
        let mut e = Engine::new(g, &reg);
        // Digivolve SaviorHuckmon onto the base ⇒ [When Digivolving] gate.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("the play-Sistermon yes/no gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        // YES opens the mandatory "which Sistermon to play" pick (a single candidate still PROMPTS),
        // so drive the whole chain: accept the gate, then choose the only Sistermon (index 0).
        let mut r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("a decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Sistermon entered the battle area (now 2 instances: SaviorHuckmon stack + Sistermon).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIS")),
            "Sistermon played for free",
        );
    }

    #[test]
    fn inherited_unsuspends_when_you_have_a_sistermon() {
        let reg = Registry::new(vec![&CARD, &TOP, &SISTER, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker (T-TOP over SaviorHuckmon) + a Sistermon in play.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-015", "T-TOP"], false));
        g.players[0].battle.push(stack_of(2, &["T-SIS"], false));
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true)); // suspended target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        // The attacker suspends to attack, then the inherited box unsuspends it.
        let atk = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(!atk.suspended, "unsuspended by the inherited box");
    }

    #[test]
    fn inherited_does_not_unsuspend_without_a_sistermon() {
        let reg = Registry::new(vec![&CARD, &TOP, &SISTER, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-015", "T-TOP"], false)); // no Sistermon on board
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let atk = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(atk.suspended, "stays suspended without a Sistermon");
    }
}
