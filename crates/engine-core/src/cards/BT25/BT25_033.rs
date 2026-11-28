//! BT25-033 Aegiomon（アイギオモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Shaman]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Barrier＞
//!   [On Play] [When Digivolving] By adding your top security card to the hand, 1 of your
//!     opponent's Digimon gets -5000 DP for the turn.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! Security: (none)
//! (ja) ≪防壁≫【登場時】【進化時】自分のセキュリティを上から1枚手札に加えることで、ターン終了まで、
//!   相手のデジモン1体をDP-5000。 [Inherited] ≪防壁≫
//!
//! Q&A references: Q2070.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_033::COST_GATE;
use crate::decision::prompt::catalog::bt25_033::DEBUFF_PICK;

/// `[On Play]`/`[When Digivolving]`: by adding the top security card to the hand, 1 opponent
/// Digimon gets -5000 DP for the turn.
static PAY_SECURITY_DEBUFF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
    benefit: &EffectStage::Process(|ctx, _| {
        {
            let mut ops: Vec<Op> = Vec::new();
            // MANDATORY once paid; with no opponent Digimon the pick auto-skips (§15-7-5 — the add
            // itself already resolved).
            if let Some(t) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
            {
                ops.push(Op::ModifyDp {
                    iid: t,
                    delta: -5000,
                    duration: Duration::ThisTurn,
                });
            }
            Ok(ops_or_nothing(ops))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT25-033",
    name: "アイギオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2 (colour-free line).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Barrier],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By adding your top security card to the hand, 1 of your opponent's Digimon gets -5000 DP for the turn.",
            "【登場時】【進化時】自分のセキュリティを上から1枚手札に加えることで、ターン終了まで、相手のデジモン1体をDP-5000。",
            "【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌，在回合結束前，對方1隻數碼寶貝的DP值-5000。",
            "【登场时】【进化时】可将我方安防区最上方的1张卡牌加入手牌，直到回合结束为止，对方1只数码宝贝的DP-5000。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY_SECURITY_DEBUFF_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY_SECURITY_DEBUFF_STAGES,
            },
        ),
    ],
    // [Inherited] ＜Barrier＞ — a role-scoped persistent grant (BT15-037 idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4K: CardDef = CardDef {
        number: "T-OPP4K",
        name: "Softmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP7K: CardDef = CardDef {
        number: "T-OPP7K",
        name: "Toughmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &OPP4K, &OPP7K, &FILL])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    // [On Play], paid: the security card reaches the hand; a 4000 DP target drops to 0 and is
    // deleted by the §17-1-3-1 rule check; a 7000 DP target survives at 2000.
    #[test]
    fn on_play_paid_debuffs_and_dp_zero_deletes() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-033".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle = vec![inst(10, &["T-OPP4K"]), inst(11, &["T-OPP7K"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("debuff pick");
        assert_eq!(d.prompt.label.clone(), Some(DEBUFF_PICK.text().clone()));
        match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![10, 11]),
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-FILL"),
            "the security card reached the hand"
        );
        assert!(c.players[0].security.is_empty());
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "4000 - 5000 → 0 DP → deleted by the rule check"
        );
        assert!(c.players[1].trash.iter().any(|t| t == "T-OPP4K"));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 7000 DP one survives"
        );
    }

    // Declined / unpayable: nothing happens (0 security ⇒ no prompt at all).
    #[test]
    fn on_play_declined_or_no_security_does_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-033".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle = vec![inst(10, &["T-OPP4K"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "declined — the stack is untouched"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));

        // 0 security: the gate is never offered.
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-033".into()];
        g.players[1].battle = vec![inst(10, &["T-OPP4K"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }

    // [When Digivolving] shares the same body: digivolving fires the gate too.
    #[test]
    fn when_digivolving_fires_the_same_effect() {
        // The printed line needs a YELLOW Lv.3 source.
        static BASE_Y3: CardDef = CardDef {
            number: "T-BASEY3",
            name: "Basemon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP4K, &FILL, &BASE_Y3]);
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-BASEY3"])];
        g.players[0].hand = vec!["BT25-033".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle = vec![inst(10, &["T-OPP4K"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deleted at 0 DP"
        );
        assert!(c.players[0].security.is_empty(), "the cost was paid");
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
