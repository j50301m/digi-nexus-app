//! BT17-035 Taomon（タオモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / digivolve Yellow 3 from Lv.4
//!   / Ultimate / Data / [Wizard].
//! Effect: ＜Barrier＞
//!         [When Digivolving] You may use 1 Option card that has [Plug-In] in its name or is
//!           yellow from your hand with the cost reduced by 2.
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has [Sakuyamon] in its name, you
//!           may use 1 Option card that has [Plug-In] in its name or is yellow from your hand with
//!           the cost reduced by 2.
//! Security: (none)
//! Q&A: Q2785 — neither the [When Digivolving] effect nor the inherited effect ignores COLOUR
//!   requirements; only the [Plug-In]/yellow Option's §4-22 colours must still be met when used
//!   (the reduction touches the cost only, never the colour gate).
//!
//! - The discounted use has explicit UseOnly authority, including a qualifying DUAL Option
//!   side. Q2785: the discount never waives color requirements.
//!
//! - inherited `[When Attacking][Once Per Turn]`: the SAME discounted use, GATED on the carrier
//!   having [Sakuyamon] in its name (the carrier's current top, §2-3-1-3).

use crate::card_query::catalog::bt17_035 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_035::USE_GATE;
use crate::decision::prompt::catalog::bt17_035::USE_PICK;

/// "1 Option card that has [Plug-In] in its name or is yellow" — an Option whose NAME contains
/// "Plug-In" (§2-3-1-3 name-contains, NOT the trait) OR whose colour set includes yellow.
fn plug_in_name_or_yellow_option(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) || d.printed_colors().contains(&Color::Yellow)
}

// [When Digivolving]: optional discounted (−2) use of a [Plug-In]/yellow Option from the hand.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::UseOnly,
        plug_in_name_or_yellow_option,
        2,
        &USE_GATE,
        &USE_PICK,
    )?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

// Inherited [When Attacking][Once Per Turn]: same use, gated on [Sakuyamon] in the carrier's name.
fn inherited_when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_SAKUYAMON) {
        return Ok(Outcome::Nothing); // "If this Digimon has [Sakuyamon] in its name"
    }
    when_digivolving(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT17-035",
    name: "タオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Barrier],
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
                "[When Digivolving] You may use 1 Option card that has [Plug-In] in its name or is yellow from your hand with the cost reduced by 2.",
                "【進化時】自分の手札から、名称に「プラグイン」を含むか黄のオプションカード1枚を支払う使用コスト-2で使用できる。",
                "【進化時】從我方手牌中，1張名稱包含「外掛程式」或黃色行動卡耗費消耗值-2即可使用。",
                "【进化时】可以从我方的手牌中，以需支付的费用-2使用1张名称中包含“插件”或黄色的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has [Sakuyamon] in its name, you may use 1 Option card that has [Plug-In] in its name or is yellow from your hand with the cost reduced by 2.",
                "【アタック時】[ターンに1回]このデジモンが名称に「サクヤモン」を含むなら、自分の手札から、名称に「プラグイン」を含むか黄のオプションカード1枚を支払う使用コスト-2で使用できる。",
                "【攻擊時】［每回合1次］若此數碼寶貝名稱包含「沙古牙獸」，從我方手牌中，1張名稱包含「外掛程式」或黃色行動卡耗費消耗值-2即可使用。",
                "【攻击时】[每回合1次]若此数码宝贝的名称中包含“咲耶兽”，则可以从我方的手牌中，以需支付的费用-2使用1张名称中包含“插件”或黄色的选项卡牌。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "キュウビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A yellow Option, use cost 3, [Main] draws 1 — qualifies (yellow) and is cost-reduced by 2.
    static YELLOW_OPT: CardDef = CardDef {
        number: "T-YOPT",
        name: "Plainplug",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A BLUE Option whose name does NOT contain Plug-In → never a candidate (Q2785: colour binds,
    // and it isn't named Plug-In so it doesn't qualify at all).
    static BLUE_OPT: CardDef = CardDef {
        number: "T-BOPT",
        name: "Blueopt",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_barrier() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT17-035"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "printed ＜Barrier＞"
        );
    }

    // [When Digivolving]: yes → use the yellow Option for 3 − 2 = 1, its [Main] draws 1.
    #[test]
    fn when_digivolving_uses_yellow_option_cost_minus_2() {
        let reg = Registry::new(vec![&CARD, &LV4, &YELLOW_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L4"])); // Lv.4 digivolve source
        g.players[0].hand = vec!["BT17-035".into(), "T-YOPT".into()];
        g.players[0].deck = vec!["T-L4".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3 - 1, "digivolve 3 + Option use (3 - 2 = 1)");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YOPT"),
            "§9-1-5 used Option trashed"
        );
    }

    // A BLUE non-Plug-In Option is NOT a candidate (Q2785: colour requirement not waived; and it
    // doesn't match the [Plug-In]/yellow predicate) → the gate is never offered.
    #[test]
    fn blue_non_plugin_option_not_offered() {
        let reg = Registry::new(vec![&CARD, &LV4, &BLUE_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L4"]));
        g.players[0].hand = vec!["BT17-035".into(), "T-BOPT".into()];
        g.players[0].deck = vec!["T-L4".into(); 4];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // No candidate → no gate; the digivolve resolves directly.
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BOPT"),
            "the blue Option stayed unused"
        );
    }

    // box1 inherited [When Attacking][OPT]: a carrier with [Sakuyamon] in its name → the same
    // discounted use, driven by an attack instead of a digivolve.
    #[test]
    fn inherited_when_attacking_uses_yellow_option_when_sakuyamon() {
        static SAKUYAMON: CardDef = CardDef {
            number: "T-SAKU",
            name: "サクヤモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(10),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SAKUYAMON, &YELLOW_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        // Taomon buried under [Sakuyamon] → its inherited box is live AND gated open.
        g.players[0].battle.push(inst(1, &["BT17-035", "T-SAKU"]));
        g.players[0].hand = vec!["T-YOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the yellow Option
            ],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "the yellow Option used at 3 - 2 = 1");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YOPT"),
            "§9-1-5 used Option trashed"
        );
    }
    #[test]
    fn yellow_dual_is_used_at_minus_two_while_yellow_digimon_is_not_offered() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["ST3-05"]));
        g.players[0].hand = vec!["BT17-035".into(), "BT25-043".into(), "ST3-04".into()];
        g.players[0].deck = vec!["ST1-02".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseCards { options, .. } = e.decision().unwrap().kind.selection_kind()
        else {
            panic!("card pick");
        };
        assert_eq!(options, &["BT25-043"]);
        let mut state = e.answer_choice(Answer::Indices(vec![0]));
        for _ in 0..8 {
            if state != StepResult::AwaitDecision {
                break;
            }
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                state = e.resume(Answer::Optional(None));
                continue;
            }
            state = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(state, StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "evolve 3, use 6-2");
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "BT25-043")
        );
        assert!(e.committed().players[0].hand.iter().any(|c| c == "ST3-04"));
    }
}
