//! BT4-059 Lilamon（ライラモン） — Green Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Fairy], Data.
//! Digivolve: cost 3 from a Lv.4 Green.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the
//!         effect below.) ・Suspend 1 of your opponent's Digimon.
//! Inherited: [When Attacking] If you have a Tamer in play, suspend 1 of your opponent's Digimon.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_059::BURST_GATE;
use crate::decision::prompt::catalog::bt4_059::SUSPEND_PICK;

fn suspend_one_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-059",
    name: "ライラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::FAIRY],
    properties: &[Property::DigiBurst(2)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Tamer in play, suspend 1 of your opponent's Digimon.",
                "【アタック時】自分のテイマーがいるとき、相手のデジモン1体をレストさせる。",
                "【攻擊時】場上存在我方馴獸師時，使對方1隻數碼寶貝休息。",
                "【攻击时】当我方的场上存在驯兽师时，将对方的1只数码宝贝转换为休息状态。",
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
                "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.)・Suspend 1 of your opponent's Digimon.",
                "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・相手のデジモン1体をレストさせる。",
                "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・使對方1隻數碼寶貝休息。",
                "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid
                        .clone()
                        .clone()
                        .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 2)
                })),
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::DigiBurst,
                    offer: CostOffer::Optional(&BURST_GATE),
                    payment: CostPlan::One(CostPart::DigiBurst {
                        count: 2,
                        may_decline: false,
                    }),
                    benefit: &EffectStage::Process(|ctx, _| suspend_one_opponent(ctx)),
                }),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // Q1215: a Tamer of ANY colour in play satisfies the condition.
                    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
                        d.is_tamer()
                    }) {
                        return Ok(Outcome::Nothing);
                    }
                    suspend_one_opponent(ctx)
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RTAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red], // Q1215: any colour
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_digi_burst_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-G4", "T-G4", "BT4-059"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        ); // choose burst materials
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-059".to_string()]);
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    #[test]
    fn inherited_suspends_with_tamer_in_play() {
        // Lilamon as a digivolution card under a Lv.6 attacker; with a (red) Tamer in play the
        // inherited [When Attacking] suspends an opponent Digimon (Q1215: any colour).
        let reg = Registry::new(vec![&CARD, &TOP6, &OPP, &RTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT4-059", "T-TOP6"]));
        g.players[0].battle.push(stack_of(2, &["T-RTMR"])); // a Tamer in play
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision); // suspend target
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    #[test]
    fn inherited_no_suspend_without_tamer() {
        let reg = Registry::new(vec![&CARD, &TOP6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT4-059", "T-TOP6"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        // No Tamer in play ⇒ no suspend decision; the attack resolves straight through.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    // §15-7-4: declining the burst gate trashes no digivolution card and suspends nobody.
    #[test]
    fn declining_the_burst_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-G4", "T-G4", "BT4-059"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            3,
            "no digivolution card was trashed"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended),
            "nothing was suspended"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
