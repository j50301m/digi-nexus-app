//! BT1-039 Cerberusmon（ケルベロモン） — Blue Lv.5 Digimon, DP 6000, play cost 6, [Dark Animal], Vaccine.
//! Digivolve: Lv.4 blue, cost 3.
//! Effect: [When Attacking][Twice Per Turn] You can unsuspend this Digimon by trashing 3
//!         cards in your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_039::TRASH_PICK;
use crate::decision::prompt::catalog::bt1_039::UNSUSPEND_GATE;

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        if ctx.game.own_hand().len() < 3 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(3),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT1-039",
    name: "ケルベロモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::DARK_ANIMAL], // [Twice Per Turn] on effect index 0
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking][Twice Per Turn]",
            "【アタック時】[ターンに2回]",
            "【攻擊時】[每回合2次]",
            "【攻击时】［每回合2次］",
        )),
        text: PromptText::new(
            "[When Attacking][Twice Per Turn] You can unsuspend this Digimon by trashing 3 cards in your hand.",
            "【アタック時】[ターンに2回]自分の手札を3枚破棄することで、このデジモンをアクティブにする。",
            "【攻擊時】[每回合2次]廢除我方3張手牌後，此數碼寶貝置為活動狀態。",
            "【攻击时】［每回合2次］可丢弃3张我方的手牌，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 2,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static H: CardDef = CardDef {
        number: "T-H",
        name: "Handmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Attacking, paying the §15-7 cost (trash 3) unsuspends Cerberusmon. (Revert the
    // `Op::Unsuspend` and the attacker stays suspended after declaring.)
    #[test]
    fn trashing_3_unsuspends_on_attack() {
        let reg = Registry::new(vec![&CARD, &FOE, &H]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-039"], false));
        g.players[0].hand = vec!["T-H".into(), "T-H".into(), "T-H".into(), "T-H".into()];
        g.players[1].battle.push(inst(2, &["T-FOE"], true)); // suspended → legal target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // pay the cost
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle[0].suspended, "unsuspended by the cost");
        assert_eq!(c.players[0].hand.len(), 1, "3 of the 4 hand cards trashed");
    }
}
