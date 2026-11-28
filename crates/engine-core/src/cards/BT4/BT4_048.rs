//! BT4-048 WarGreymon（ウォーグレイモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega, [Dragonkin], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Yellow.
//! Effect: [When Attacking][Once Per Turn] You may add the top card of your security stack to
//!         your hand to unsuspend this Digimon and have 1 of your opponent's Digimon get -6000 DP
//!         for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1209, Q1210, Q1211, §13, §15-7, §15-7-5, §17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_048::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt4_048::GATE;

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GATE),
        payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::then_sequence(
                    vec![Op::Unsuspend { iid: me }],
                    |ctx, _| {
                        let Some(target) = ctx.pick_digimon_prompt(
                            Filter::opponent_digimon(),
                            false,
                            &DEBUFF_PICK,
                        )?
                        else {
                            return Ok(Outcome::Nothing);
                        };
                        Ok(Outcome::Sequence(vec![Op::ModifyDp {
                            iid: target,
                            delta: -6000,
                            duration: Duration::ThisTurn,
                        }]))
                    },
                ))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT4-048",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] You may add the top card of your security stack to your hand to unsuspend this Digimon and have 1 of your opponent's Digimon get -6000 DP for the turn.",
            "【アタック時】［ターンに1回］自分のセキュリティを上から1枚手札に加えることで、このデジモンをアクティブにし、このターンの間、相手のデジモン1体のDPを-6000する。",
            "【攻擊時】［每回合1次］從最上面將1張我方安全區的卡片加入手牌，並將此數碼寶貝置為活動狀態，在這個回合，對方1隻數碼寶貝的DP值-6000。",
            "【攻击时】[每回合1次]可将我方安防区最上方的1张卡牌加入手牌，并将此数码宝贝转换为活跃状态，本回合中，对方1只数码宝贝的DP-6000。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    #[test]
    fn adds_security_unsuspends_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT4-048", false));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(on_field(10, "T-OPP", true)); // suspended ⇒ attackable
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        // Attack the suspended opponent Digimon; the [When Attacking] fires.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::AwaitDecision
        );
        // Gate yes, then the (forced) debuff target — the sole opponent.
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(
            !e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(e.game().players[0].security.len(), 1);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        // Security top added to hand (one fewer security card, one more in hand).
        assert_eq!(c.players[0].security.len(), 1);
        assert!(c.players[0].hand.iter().any(|x| x == "T-SEC"));
        // The 11000 attacker beat the debuffed 8000−6000=2000 (now-deleted) Digimon, so iid 10
        // is gone; the unsuspend kept the attacker active (no observable softlock).
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
    }

    #[test]
    fn cannot_activate_with_empty_security() {
        // Q1210: no security card ⇒ no offer (the cost is unpayable).
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(on_field(1, "BT4-048", false));
        g.players[0].security = vec![]; // empty
        g.players[1].battle.push(on_field(10, "T-OPP", true));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        // No gate is offered; the attack resolves straight through.
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no decision raised with empty security"
        );
        // The 11000 attacker still beats the 8000 Digimon in battle (no -6000 needed), so iid 10
        // is deleted — but no security card moved to hand (the effect never activated).
        assert!(e.committed().players[0].hand.is_empty());
    }
}
