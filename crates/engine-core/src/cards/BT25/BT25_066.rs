//! BT25-066 Guardromon（ガードロモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Machine]/[Iliad]/[TS].
//! Digivolve: Black Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [All Turns] When this Digimon would leave the battle area, by trashing 1 of its link cards,
//!     it doesn't leave.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! Q&A: (no official Q&A)
//!
//! Q&A references: Q4583.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_066::PREVENT_GATE;

/// `[All Turns]` `When::WouldLeave` self-prevent: trash 1 link card → it doesn't leave.
static WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // "when THIS Digimon would leave"
        }
        // §15-7-2: the cost is payable only with ≥1 link card.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashLinks {
            host: CostPlacementHost::This,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-066",
    name: "ガードロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When this Digimon would leave the battle area, by trashing 1 of its link cards, it doesn't leave.",
            "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンのリンクカード1枚を破棄することで、離れない。",
            "【雙方回合】此數碼寶貝即將離開戰鬥區時，廢除1張此數碼寶貝的連線卡片，即不會離開。",
            "【双方的回合】当此数码宝贝将要离开战斗区时，可丢弃此数码宝贝的1张链接卡牌，并使其不会离开。",
        ),
    }],
    effects: &[Effect::staged(
        When::WouldLeave,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0, // no [Once Per Turn] printed — prevents repeatedly
            condition: None,
            stages: &WOULD_LEAVE_PREVENT_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main] helper Option that deletes iid 1 (opens the WouldLeave window by effect).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // Paying the cost prevents the leave: the link card goes to the trash, Guardromon stays.
    #[test]
    fn trashing_a_link_card_prevents_the_leave() {
        let reg = Registry::new(vec![&CARD, &FILL, &DEL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-066"], &["T-FILL"]));
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&PREVENT_GATE) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(saw_gate, "the prevent gate was offered");
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(me.is_some(), "Guardromon didn't leave");
        assert!(
            me.is_some_and(|i| i.links().is_empty()),
            "the link card was trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-FILL"),
            "cost paid to the trash"
        );
    }

    // Declining the gate lets the deletion through.
    #[test]
    fn declining_lets_the_deletion_through() {
        let reg = Registry::new(vec![&CARD, &FILL, &DEL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-066"], &["T-FILL"]));
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(c.players[0].battle.is_empty(), "deleted after declining");
        assert!(
            c.players[0].trash.iter().any(|t| t == "BT25-066"),
            "Guardromon in the trash"
        );
    }

    // With no link cards the cost is unpayable: no gate, the leave proceeds.
    #[test]
    fn no_link_cards_means_no_gate() {
        let reg = Registry::new(vec![&CARD, &FILL, &DEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-066"], &[]));
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::Idle, "no decision without a payable cost");
        let c = e.committed();
        assert!(c.players[0].battle.is_empty(), "deleted");
    }

    // No [Once Per Turn]: with 2 link cards the prevent fires again on a second deletion attempt.
    #[test]
    fn prevents_repeatedly_while_links_last() {
        let reg = Registry::new(vec![&CARD, &FILL, &DEL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-066"], &["T-FILL", "T-FILL"]));
        g.players[0].hand = vec!["T-DEL".into(), "T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        for hand_idx in [0, 0] {
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                // D3: with 2 link cards the picked cost also asks WHICH link pays.
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(me.is_some(), "survived both deletion attempts");
        assert!(
            me.is_some_and(|i| i.links().is_empty()),
            "both link cards paid"
        );
    }

    // Static shape: ＜Blocker＞ + digivolve lines + inherited [All Turns] +1000 DP.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 2)
        );

        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-066", "T-FILL"], &[]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 1000,
            "[All Turns] +1000"
        );
    }
}
