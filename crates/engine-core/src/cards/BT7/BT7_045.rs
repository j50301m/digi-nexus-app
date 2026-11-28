//! BT7-045 Tortomon（トータモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, [Reptile], Vaccine.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] You may reveal 1 green Digimon card from your hand and place it on top
//!            of your deck to have this Digimon get +3000 DP for the turn.
//! Security: (none)
//! JA inherited: 【アタック時】自分の手札から、緑のデジモンカード1枚をオープンしてデッキの上に戻すことで、
//!               このターンの間、このデジモンのDPを+3000する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_045::GATE;
use crate::decision::prompt::catalog::bt7_045::PICK;

fn green_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Green)
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::RevealHand {
        accept: |_, d| green_digimon(d),
        then: CostRevealAction::ReturnToDeckTop,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 3000,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT7-045",
    name: "トータモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
    traits: &[crate::TypeTrait::REPTILE],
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
            "[When Attacking] You may reveal 1 green Digimon card from your hand and place it on top of your deck to have this Digimon get +3000 DP for the turn.",
            "【アタック時】自分の手札から、緑のデジモンカード1枚をオープンしてデッキの上に戻すことで、このターンの間、このデジモンのDPを+3000する。",
            "【攻擊時】從我方手牌中，翻開1張綠色的數碼寶貝卡並放回卡組上面，在這個回合，此數碼寶貝的DP值+3000。",
            "【攻击时】可从我方的手牌中，翻开1张绿色数码宝贝卡牌放回到卡组最上方，本回合中，此数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier whose stack has Tortomon as a digivolution card (so the inherited box is live).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_D: CardDef = CardDef {
        number: "T-GRND",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_D: CardDef = CardDef {
        number: "T-REDD",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The inherited box exists with the right shape.
    #[test]
    fn inherited_when_attacking_box_present() {
        let reg = Registry::new(vec![&CARD]);
        let d = reg.get("BT7-045").expect("registered");
        assert_eq!(d.effects.len(), 1);
        assert_eq!(d.effects[0].when, When::WhenAttacking);
        assert_eq!(d.effects[0].active_at, ActiveAt::Inherited);
    }

    // Carrier (with Tortomon underneath) attacks; pay the cost (reveal + place a green Digimon on
    // top) → the attacker gets +3000 DP for the turn.
    #[test]
    fn paying_buffs_attacker_3000() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &GREEN_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        // iid 1: a green attacker (6000) with Tortomon as a digivolution card.
        let mut atk = inst(1, &["BT7-045", "T-CARR"]);
        atk.entered_turn = 0; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-GRND".into()]; // a green Digimon to reveal
        g.players[0].deck = vec!["T-GRND".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut buffed_dp = None;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseCards { .. } => {
                    // After this pick the buff op applies; read effective DP from committed at the end.
                    buffed_dp = Some(());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(buffed_dp.is_some(), "the reveal-pick was offered");
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000 + 3000,
            "+3000 for the turn"
        );
        // The revealed green Digimon moved to the deck top, left the hand.
        assert_eq!(
            c.players[0].deck.last().map(|card| card.number()),
            Some(&"T-GRND".to_string())
        );
        assert!(c.players[0].hand.is_empty());
    }

    // No green Digimon in hand → the cost can't be paid → no prompt, no buff.
    #[test]
    fn no_green_digimon_no_buff() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        let mut atk = inst(1, &["BT7-045", "T-CARR"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-REDD".into()]; // a RED Digimon — not eligible
        g.players[0].deck = vec!["T-REDD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000,
            "no buff (cost unpayable)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-REDD"),
            "red Digimon untouched"
        );
    }
}
