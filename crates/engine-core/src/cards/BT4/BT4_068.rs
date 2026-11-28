//! BT4-068 Baboongamon（バブンガモン） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion, [Beast], Vaccine.
//! Digivolve: cost 2 from a Lv.3 Black.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the
//!         effect below.)
//!         ・Trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon with a play cost of 7 or less.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_068::BURST_GATE;
use crate::decision::prompt::catalog::bt4_068::DEDIGIVOLVE_PICK;

const WHEN_MAIN: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&BURST_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 2,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(7),
            false,
            &DEDIGIVOLVE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT4-068",
    name: "バブンガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::BEAST],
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.)・Trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon with a play cost of 7 or less. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・登場コスト7以下の相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・將對方1隻登場消耗值7以下的數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為LV3的數碼寶貝就無法再廢除）。",
            "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・将对方1只登场费用不高于7的数码宝贝《退化1》\n（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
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
            stages: &EffectStage::By(WHEN_MAIN),
        },
    )],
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
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 (play cost 5 ≤ 7) over a Lv.3 → ＜De-Digivolve 1＞ trashes the top, reverting
    // it to the Lv.3.
    static FOE_LV4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_LV3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digi_burst_dedigivolves_low_cost_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE_LV4, &FOE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "BT4-068"]));
        g.players[1].battle.push(stack_of(10, &["T-F3", "T-F4"])); // top Lv.4 over a Lv.3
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
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-068".to_string()]); // 2 trashed
        // ＜De-Digivolve 1＞ trashed the top of the target → it is now the Lv.3.
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(foe.stack(), vec!["T-F3".to_string()]);
    }

    // §15-7-4: declining the burst gate trashes no digivolution card and de-digivolves nobody.
    #[test]
    fn declining_the_burst_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE_LV4, &FOE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "BT4-068"]));
        g.players[1].battle.push(stack_of(10, &["T-F3", "T-F4"]));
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
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(foe.stack().len(), 2, "the target is untouched");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
