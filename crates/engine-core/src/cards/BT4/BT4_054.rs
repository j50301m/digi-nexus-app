//! BT4-054 Sunflowmon（サンフラウモン） — Green Digimon, Lv.4, DP 5000, play cost 5, Champion, [Vegetation], Data.
//! Digivolve: cost 2 from a Lv.3 Green.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the
//!         effect below.) ・1 of your opponent's suspended Digimon doesn't unsuspend during your
//!         opponent's next unsuspend phase.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_054::BURST_GATE;
use crate::decision::prompt::catalog::bt4_054::SKIP_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-054",
    name: "サンフラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::VEGETATION],
    properties: &[Property::DigiBurst(2)],
    effect_texts: &[EffectText {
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.)・1 of your opponent's suspended Digimon doesn't unsuspend during your opponent's next unsuspend phase.",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・レスト状態の相手のデジモン1体は、次の相手のアクティブフェイズではアクティブにならない。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・對方1隻休息狀態的數碼寶貝，在對方下一個活動階段無法為活動狀態。",
            "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・对方1只处于休息状态的数码宝贝，在对方的下个激活阶段中不能转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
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
                benefit: &EffectStage::Process(|ctx, _| {
                    // Q1213: only a SUSPENDED opponent Digimon is a legal target.
                    let Some(target) = ctx.pick_digimon_prompt(
                        Filter::opponent_digimon().suspended(true),
                        false,
                        &SKIP_PICK,
                    )?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::SkipNextUnsuspend {
                        iid: target,
                    }]))
                }),
            }),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn digi_burst_marks_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-G3", "T-G3", "BT4-054"], false)); // 2 digivolution cards
        g.players[1].battle.push(stack_of(10, &["T-OPP"], true)); // suspended ⇒ targetable
        g.players[1].battle.push(stack_of(11, &["T-OPP"], false)); // unsuspended ⇒ not (Q1213)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        ); // choose burst materials
        // Only the suspended Digimon (iid 10) is offered ⇒ forced.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-054".to_string()]); // 2 trashed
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
    fn no_suspended_opponent_still_pays_cost() {
        // §16-14: activating ＜Digi-Burst＞ pays the cost (trash 2 digivolution cards) even when
        // there is no legal target for the benefit (Q1213 only restricts the target to suspended
        // Digimon, it does not refund the cost). Matches GeoGreymon (BT4-012). The empty pick
        // auto-resolves, so the action completes to Idle with the cost paid.
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-G3", "T-G3", "BT4-054"], false));
        g.players[1].battle.push(stack_of(11, &["T-OPP"], false)); // unsuspended only
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        ); // burst gate
        let c = e.committed();
        // No legal target, but the Digi-Burst cost is still paid ⇒ only Sunflowmon remains.
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-054".to_string()]);
    }

    // §15-7-4: declining the burst gate trashes no digivolution card and marks nobody.
    #[test]
    fn declining_the_burst_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-G3", "T-G3", "BT4-054"], false));
        g.players[1].battle.push(stack_of(10, &["T-OPP"], true));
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
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
