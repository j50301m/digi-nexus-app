//! BT6-041 Manticoremon（マンティコアモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Dark Animal],
//! Virus.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [When Attacking] You may trash the top card of your security stack to have 1 of your
//!         opponent's Digimon get -5000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Attacking]` (`When::WhenAttacking`): a §15-7 "by trashing the top security card" optional
//! cost → effect. Q1427: the cost is MANDATORY to pay (you CAN'T activate with an empty security
//! stack). So: offered whenever the controller has ≥1 security card (§15-7-5 — having an opponent
//! Digimon to debuff is NOT part of that); a labelled yes/no gate, then trash the security top
//! (`Op::TrashSecurityTop { n: 1 }`) AND a labelled pick of 1 opponent Digimon → `Op::ModifyDp
//! { -5000, ThisTurn }`. §15-7-2: cost and benefit are one atomic step.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_041::ACTIVATE_GATE;

use crate::decision::prompt::catalog::bt6_041::DP_DOWN_PICK;

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        if ctx.game.security_len(p) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ACTIVATE_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(iid) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_DOWN_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -5000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-041",
    name: "マンティコアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::DARK_ANIMAL],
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
            "[When Attacking] You may trash the top card of your security stack to have 1 of your opponent's Digimon get -5000 DP for the turn.",
            "【アタック時】自分のセキュリティを上から1枚破棄することで、このターンの間、相手のデジモン1体のDPを-5000する。",
            "【攻擊時】從我方安全區最上面廢除1張卡片，在這個回合，對方1隻數碼寶貝的DP值-5000。",
            "【攻击时】可丢弃我方安防区最上方的1张卡牌，本回合中，对方1只数码宝贝的DP-5000。",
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Attacking]: opt in → trash own security top + the chosen opponent gets -5000 DP. The
    // attack targets a separate suspended decoy so the debuffed bystander survives to be inspected.
    #[test]
    fn when_attacking_trashes_security_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT6-041"], false)); // attacker
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(5, &["T-FILL"], true)); // suspended decoy (attack target)
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // -5000 DP bystander
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "security top trashed (cost paid)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "bystander got -5000 DP (7000 → 2000)"
        );
    }

    // §15-7-5 (ruling 99): with the security cost payable the gate is offered even when the
    // opponent has no Digimon to debuff. Opting in really trashes the security top, the debuff half
    // finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_security_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT6-041"], false));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec![]; // no security check to resolve either
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the gate is still offered");
        let d = e.decision().expect("decision").clone();
        assert!(
            matches!(d.kind, DecisionKind::YesNo | DecisionKind::Optional { .. })
                && d.prompt.intent == PickIntent::MayActivate,
            "it is the activation gate"
        );
        r = e.answer_choice(Answer::Bool(true));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the cost really was paid — security top trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Q1427: empty security → the effect can't be paid, so it's never offered (no decision).
    #[test]
    fn when_attacking_not_offered_with_empty_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT6-041"], false));
        g.players[0].security = vec![]; // empty → can't pay the cost
        g.players[1].battle.push(inst(5, &["T-FILL"], true));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        // No gate is raised for Manticoremon's box (security empty). The attack resolves straight
        // through (the §13 check on the decoy may still pause for security — none here).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            7000,
            "no debuff — the effect was never offered"
        );
    }
}
