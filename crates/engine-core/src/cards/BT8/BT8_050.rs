//! BT8-050 Exermon（エキサモン） — Green Digimon, Lv.4, DP 5000, play cost 5, Champion, [Insectoid], Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [When Digivolving] You may suspend 1 of your Digimon to suspend 1 of your opponent's
//!         Digimon.
//! Inherited: [All Turns] This Digimon gets +1000 DP for each of your other suspended Digimon.
//! Security: (none)
//!
//! Q&A references: Q1734.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_050::COST_PICK;
use crate::decision::prompt::catalog::bt8_050::OPP_PICK;
use crate::decision::prompt::catalog::bt8_050::SUSPEND_GATE;

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            // §15-7-2: the cost is "suspend 1 of YOUR Digimon" — only an unsuspended one can be suspended.
            // Q1734: this Digimon itself is allowed (it is unsuspended just after digivolving).
            let cost_pool = Filter::your_digimon().suspended(false);
            if ctx.all_digimons(cost_pool.clone()).is_empty() {
                return Vec::new(); // unpayable cost or declined → no benefit
            }
            ctx.all_digimons(cost_pool)
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(opp) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &OPP_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: opp }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT8-050",
    name: "エキサモン",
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
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may suspend 1 of your Digimon to suspend 1 of your opponent's Digimon.",
            "【進化時】自分のデジモン1体をレストさせることで、相手のデジモン1体をレストさせる。",
            "【進化時】使我方1隻數碼寶貝休息，並使對方1隻數碼寶貝休息。",
            "【进化时】可将我方的1只数码宝贝转换为休息状态，并将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_matching(
                    InstanceFilter::your_digimon()
                        .suspended(true)
                        .exclude(pctx.self_iid.clone()),
                )
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 carrier to bury Exermon so its `ActiveAt::Inherited` box becomes live.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g
    }

    // [When Digivolving]: opt in, suspend another friendly Digimon as the cost, suspend an opponent.
    #[test]
    fn suspends_own_to_suspend_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE3, &OTHER, &FOE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE3"], false)); // the digivolving source
        g.players[0].battle.push(inst(2, &["T-OTH"], false)); // the cost target
        g.players[0].hand = vec!["BT8-050".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // gate yes → cost pick (own) → opponent pick.
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![2]));
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "own cost suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent suspended"
        );
    }

    // Q1734: this Digimon ITSELF may be the suspend cost (it is unsuspended just after digivolving).
    #[test]
    fn may_suspend_self_as_cost() {
        let reg = Registry::new(vec![&CARD, &BASE3, &FOE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE3"], false)); // becomes Exermon (iid 1)
        g.players[0].hand = vec!["BT8-050".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    // The cost pick offers Exermon itself (iid 1).
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Exermon suspended itself"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent suspended"
        );
    }

    // Declining the optional cost does nothing (§15-7-2).
    #[test]
    fn declining_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE3, &OTHER, &FOE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE3"], false));
        g.players[0].battle.push(inst(2, &["T-OTH"], false));
        g.players[0].hand = vec!["BT8-050".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Bool(false)); // decline the gate
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "nothing suspended"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent untouched"
        );
    }

    // Inherited: a Digimon carrying Exermon gets +1000 per other suspended Digimon (shared body).
    // The box is `ActiveAt::Inherited`, so Exermon must be a digivolution card UNDER a carrier
    // (a naked Exermon on top scans as `ActiveAt::Top` and the inherited persistent never applies).
    #[test]
    fn inherited_other_suspended_dp() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["BT8-050", "T-TOP"], false)); // TOP (5000) over Exermon
        g.players[0].battle.push(inst(2, &["T-OTH"], true)); // 1 other suspended
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 1000,
            "5000 + 1 other suspended"
        );
    }
}
