//! BT5-018 Dorbickmon（ドルビックモン） — Red Digimon, Lv.6, DP 11000, play cost 12, Mega, [Dragonkin]/[Big
//! Death-Stars], Virus.
//! Digivolve: Red Lv.5: Cost 3.
//! Effect: [When Attacking] You may trash 1 red Digimon card in your hand to add the trashed card's
//!         DP to this Digimon for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1294, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_018::TRASH_GATE;
use crate::decision::prompt::catalog::bt5_018::TRASH_PICK;

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Red)
            },
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let added = input
                .paid()
                .and_then(|paid| paid.trashed_hand_cards(ctx.registry).next())
                .map_or(CardNumber::ABSENT, |card| card.dp());
            let delta = added;
            if !delta.exists() {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::modify_dp_amount(me, delta, Duration::ThisTurn))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT5-018",
    name: "ドルビックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::BIG_DEATH_STARS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may trash 1 red Digimon card in your hand to add the trashed card's DP to this Digimon for the turn.",
            "【アタック時】自分の手札から、赤のデジモンカード1枚を破棄することで、このターンの間、破棄したデジモンカードのDPをこのデジモンのDPにプラスする。",
            "【攻擊時】從我方手牌中，廢除1張紅色的數碼寶貝卡，在這個回合，被廢除的數碼寶貝卡DP值增加至此數碼寶貝DP值。",
            "【攻击时】可从我方的手牌中丢弃1张红色数码宝贝卡牌，本回合中，将被丢弃数码宝贝卡牌的DP加到此数码宝贝的DP上。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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

    static RED_DGM: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE_DGM: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn trashes_red_digimon_to_add_its_dp() {
        let reg = Registry::new(vec![&CARD, &RED_DGM, &BLUE_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        let mut a = inst(1, &["BT5-018"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[0].hand = vec!["T-RED".into(), "T-BLUE".into()];
        g.players[1].security = vec!["T-RED".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Only the red Digimon (T-RED) is offered.
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the red Digimon is a candidate");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-RED"),
            "the red Digimon was trashed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            14000,
            "11000 + 3000 (trashed card's DP)"
        );
    }

    #[test]
    fn decline_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &RED_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        let mut a = inst(1, &["BT5-018"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[0].hand = vec!["T-RED".into()];
        g.players[1].security = vec!["T-RED".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RED"),
            "declined → card kept"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 11000, "no DP added");
    }
}
