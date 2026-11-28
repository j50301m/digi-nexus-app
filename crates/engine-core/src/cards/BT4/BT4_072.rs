//! BT4-072 Gogmamon（ゴグマモン） — Black Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Rock], Vaccine.
//! Digivolve: cost 3 from a Lv.4 Black.
//! Effect: [Main] ＜Digi-Burst 1＞ (Trash 1 of this Digimon's digivolution cards to activate the
//!         effect below.)
//!         ・1 of your Digimon gets +2000 DP until the end of your opponent's next turn.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_072::BUFF_PICK;
use crate::decision::prompt::catalog::bt4_072::BURST_GATE;

const WHEN_MAIN: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&BURST_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 1,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // Q1223: "1 of your Digimon" includes Gogmamon itself.
        let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: 2000,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        }]))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT4-072",
    name: "ゴグマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    form: Form::Ultimate,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::ROCK],
    properties: &[Property::DigiBurst(1)],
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
            "[Main] ＜Digi-Burst 1＞ (Trash 1 of this Digimon's digivolution cards to activate the effect below.)・1 of your Digimon gets +2000 DP until the end of your opponent's next turn.",
            "【メイン】≪デジバースト1≫（このデジモンの進化元を、選んで1枚破棄することで、以下の効果を発揮する）・次の相手のターン終了時まで、自分のデジモン1体のDPを+2000する。",
            "【主要】《數碼爆裂1》（選擇並廢除1張此數碼寶貝的進化元卡，發揮以下的效果）・在下一個對方回合結束前，我方1隻數碼寶貝的DP值+2000。",
            "【主要】≪数码爆裂1≫（可选择并丢弃此数码宝贝的1张进化源，并发动以下效果）\n・直到下个对方的回合结束时为止，我方1只数码宝贝的DP+2000。",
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
                    .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 1)
            })),
            stages: &EffectStage::By(WHEN_MAIN),
        },
    )],
    persistent: &[Persistent {
        // inherited [All Turns] +1000 DP (live as a digivolution card under another Digimon).
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Digi-Burst 1＞: target Gogmamon itself (Q1223) → it gets +2000 DP.
    #[test]
    fn digi_burst_buffs_self() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "BT4-072"])); // 1 under-card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        ); // choose burst materials
        // Sole friendly Digimon (iid 1) — target itself.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-072".to_string()]); // 1 trashed
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000 + 2000,
            "+2000 DP on self"
        );
    }

    // inherited [All Turns] +1000 DP while Gogmamon is a digivolution card.
    #[test]
    fn inherited_plus_1000_under_carrier() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT4-072", "T-TOP"])); // Gogmamon under Topmon
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 11000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000 + 1000);
    }

    // §15-7-4: declining the burst gate trashes no digivolution card and buffs nobody.
    #[test]
    fn declining_the_burst_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "BT4-072"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            2,
            "no digivolution card was trashed"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 7000, "no +2000 DP");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
