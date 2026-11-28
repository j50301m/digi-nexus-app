//! EX1-059 Ogremon（オーガモン） — Digimon / Purple / Lv.4 / DP 5000 / play cost 6 / Champion / Virus / [Demon].
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [When Attacking] You may trash 1 card in your hand to give this Digimon
//!         ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)
//! Inherited: [When Attacking] You may trash 1 card in your hand to give this Digimon +2000 DP for
//!         the turn.
//! Security: (none)
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_059::DP_GATE;
use crate::decision::prompt::catalog::ex1_059::SECATK_GATE;
use crate::decision::prompt::catalog::ex1_059::TRASH_PICK;

/// Printed `[When Attacking]`: trash 1 hand card → the attacker gains ＜Security Attack +1＞ this turn.
static WHEN_ATTACKING_SECATK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SECATK_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![me],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

/// Inherited `[When Attacking]`: trash 1 hand card → the attacking host gains +2000 DP this turn.
static WHEN_ATTACKING_DP_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.self_iid.clone().is_none() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DP_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: me,
                delta: 2000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX1-059",
    name: "オーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON],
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
                "[When Attacking] You may trash 1 card in your hand to give this Digimon +2000 DP for the turn.",
                "【アタック時】自分の手札を1枚破棄することで、このターンの間、このデジモンのDPを+2000する。",
                "【攻擊時】廢除我方手牌1張，在這個回合，此數碼寶貝的DP值+2000。",
                "【攻击时】可丢弃我方的1张手牌，本回合中，此数码宝贝的DP+2000。",
            ),
        },
        EffectText {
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
                "[When Attacking] You may trash 1 card in your hand to give this Digimon ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【アタック時】自分の手札を1枚破棄することで、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【攻擊時】廢除我方手牌1張，在這個回合，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【攻击时】可丢弃我方的1张手牌，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_SECATK_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_DP_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 host that digivolved from Ogremon (Ogremon sits under it, carrying the inherited box).
    static HOST5: CardDef = CardDef {
        number: "T-HOST5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    // Printed [When Attacking]: opt in → trash 1 hand card → the attacker gains ＜Security Attack +1＞.
    #[test]
    fn printed_trash_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-059"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ]; // security so attacking the player doesn't end the game
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the hand card was trashed"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the attacker gained ＜Security Attack +1＞ for the turn"
        );
    }

    // Printed [When Attacking] declined: no trash, no grant.
    #[test]
    fn printed_decline_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-059"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ]; // security so attacking the player doesn't end the game
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "hand card kept (declined)"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "no grant"
        );
    }

    // Inherited [When Attacking]: the HOST (Ogremon buried) attacks → trash 1 hand card → +2000 DP.
    #[test]
    fn inherited_trash_grants_dp() {
        let reg = Registry::new(vec![&CARD, &HOST5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        // HOST5 (Lv.5, DP 7000) on top with Ogremon as its digivolution card.
        g.players[0].battle.push(inst(1, &["EX1-059", "T-HOST5"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ]; // security so attacking the player doesn't end the game
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the hand card was trashed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            9000,
            "host base 7000 + 2000 for the turn"
        );
    }
}
