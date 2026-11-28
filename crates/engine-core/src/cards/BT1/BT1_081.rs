//! BT1-081 HerculesKabuterimon（ヘラクルカブテリモン） — Green Lv.6 Digimon, DP 10000, play cost 12, [Insectoid], Vaccine.
//! Digivolve: Lv.5 green, cost 3.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and
//!         survives the battle, it performs any security checks it normally would.)
//!         [End of Attack][Twice Per Turn] You can unsuspend this Digimon by decreasing your
//!         memory by 3.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §11-6, §4-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_081::UNSUSPEND_GATE;

const END_OF_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 3 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT1-081",
    name: "ヘラクルカブテリモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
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
    traits: &[crate::TypeTrait::INSECTOID],
    properties: &[Property::Piercing], // [Twice Per Turn] on effect index 0
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Attack][Twice Per Turn]",
            "【アタック終了時】[ターンに2回]",
            "【攻擊結束時】[每回合2次]",
            "【攻击结束时】［每回合2次］",
        )),
        text: PromptText::new(
            "[End of Attack][Twice Per Turn] You can unsuspend this Digimon by decreasing your memory by 3.",
            "【アタック終了時】[ターンに2回]メモリーを-3することで、このデジモンをアクティブにする。",
            "【攻擊結束時】[每回合2次]當記憶體-3時，此數碼寶貝將置為活動狀態。",
            "【攻击结束时】［每回合2次］可将内存值-3，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::EndOfAttack,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 2,
            condition: None,
            stages: &END_OF_ATTACK_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Attack]: pay 3 memory to unsuspend after attacking the player. (Revert the
    // Op::Unsuspend → the attacker stays suspended.)
    #[test]
    fn end_of_attack_pays_3_memory_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-081"]));
        g.players[1].security = vec!["T-SEC".into()]; // attacking the player doesn't end it
        let mut e = Engine::new(g, &reg);
        // Attack the player → security check resolves → [End of Attack] offers the cost.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // pay 3 memory
        let c = e.committed();
        assert!(
            !c.players[0].battle[0].suspended,
            "unsuspended by [End of Attack]"
        );
        assert_eq!(
            c.memory, -3,
            "decreased memory by 3 (moved toward opponent)"
        );
    }
}
