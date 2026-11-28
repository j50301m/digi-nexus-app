//! BT25-073 Dragomon（ダゴモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Aquabeast]/[Titan]/[TS].
//! Digivolve: Black Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3
//! [Effect]
//!   ＜Jamming＞
//!   [On Play] [When Digivolving] By trashing 1 of your Digimon's link cards, you may play or
//!     use 1 [TS] trait card with a play or use cost of 5 or less from your hand without paying
//!     the cost.
//! [Inherited]
//!   [All Turns] When this Digimon would leave the battle area, by trashing 1 of its link cards,
//!     it doesn't leave.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! References: Q4583, §15-7, §15-7-4, §15-7-5, §16-9.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_073::TRASH_GATE;
use crate::decision::prompt::catalog::bt25_073::TRASH_HOST_PICK;

use crate::decision::prompt::catalog::bt25_073::PLAY_PICK;
use crate::decision::prompt::catalog::bt25_073::PREVENT_GATE;

/// "1 [TS] trait card with a play or use cost of 5 or less" — the cost read is per-mode:
/// `play_cost` covers the play (Digimon/Tamer) AND a pure Option's use; a DUAL also qualifies
/// via its Option side's `use_cost` (the ST24-06 `data_squad_le5` template).
fn ts_le5(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt25_073::TRAIT_EXACT_1.matches(&d)
        && match PlayUsePermission::PlayOrUse.action_for(d) {
            Some(PlayUseAction::Play) => d.is_play_cost_at_most(5),
            Some(PlayUseAction::Use) => ctx
                .option_use_cost(ctx.controller, CardZone::Hand, &d)
                .at_most(5),
            None => false,
        }
}

/// `[On Play]`/`[When Digivolving]`: trash 1 link card from any of your Digimon (the §15-7
/// optional cost) to open the free [TS] ≤5 play-or-use.
static TRASH_LINK_THEN_FREE_PLAY_OR_USE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashLinks {
        host: CostPlacementHost::OwnDigimon(&TRASH_HOST_PICK),
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        play_or_use_free(
            ctx,
            &mut ops,
            PlayUsePermission::PlayOrUse,
            |d| ts_le5(ctx, d),
            &PLAY_PICK,
        )?;
        Ok(ops_or_nothing(ops))
    }),
});

/// Inherited `[All Turns]` would-leave self-prevent: trash 1 of ITS link cards → it doesn't
/// leave (the BT25-066 body on the inherited slot).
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
    number: "BT25-073",
    name: "ダゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AQUABEAST,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] By trashing 1 of your Digimon's link cards, you may play or use 1 [TS] trait card with a play or use cost of 5 or less from your hand without paying the cost.",
                "【登場時】【進化時】自分のデジモンのリンクカード1枚を破棄することで、自分の手札から、特徴「TS」を持つ登場/使用コスト5以下のカード1枚をコストを支払わず登場/使用できる。",
                "【登場時】【進化時】廢除1張我方數碼寶貝的連線卡片，從我方手牌中，1張擁有「TS」特徵登場/使用消耗值5以下的卡片不需耗費消耗值即可登場/使用。",
                "【登场时】【进化时】可丢弃我方数码宝贝的1张链接卡牌，并可以从我方的手牌中，不支付费用登场/使用1张拥有“TS”特征且登场费用/费用不高于5的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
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
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_LINK_THEN_FREE_PLAY_OR_USE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_LINK_THEN_FREE_PLAY_OR_USE_STAGES,
            },
        ),
        // [Inherited] [All Turns] would-leave prevent (host's own stack).
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0, // no [Once Per Turn] printed — prevents repeatedly
                condition: None,
                stages: &WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ≤cost-5 [TS] Digimon in hand (the free-play candidate).
    static TS5: CardDef = CardDef {
        number: "T-TS5",
        name: "Tsfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A [TS] card OVER the line — never offered.
    static TS6: CardDef = CardDef {
        number: "T-TS6",
        name: "Tssixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: trash the OTHER Digimon's link card (any friendly holder qualifies) → the ≤5
    // [TS] hand card is played free (the cost-6 one is not offered).
    #[test]
    fn on_play_trashes_any_friendly_link_and_plays_ts_free() {
        let reg = Registry::new(vec![&CARD, &TS5, &TS6, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-FILL"], &["T-FILL"]));
        g.players[0].hand = vec!["BT25-073".into(), "T-TS6".into(), "T-TS5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![2], "only the link-holding Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-TS5".to_string()],
                        "only the ≤cost-5 [TS] card is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 7, "only Dragomon's own play cost paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.links().is_empty()),
            "the link card was trashed as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TS5")),
            "the [TS] card was played for free"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Dragomon also trashes a friendly
    // link card to free-play a ≤5-cost [TS] hand card.
    #[test]
    fn when_digivolving_trashes_link_and_plays_ts_free() {
        let reg = Registry::new(vec![&CARD, &TS5, &TS6, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TS5"], &[])); // digivolve source (Black Lv.4)
        g.players[0].battle.push(inst(2, &["T-FILL"], &["T-FILL"]));
        g.players[0].hand = vec!["BT25-073".into(), "T-TS6".into(), "T-TS5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("TS"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![2], "only the link-holding Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.links().is_empty()),
            "the link card was trashed as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TS5")),
            "the [TS] card was played for free"
        );
    }

    // §15-7-3 fail-closed: with no friendly link card the gate is never offered.
    #[test]
    fn no_link_cards_means_no_gate() {
        let reg = Registry::new(vec![&CARD, &TS5, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-FILL"], &[]));
        g.players[0].hand = vec!["BT25-073".into(), "T-TS5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("no payable cost → no gate");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the [TS] card stayed in hand");
    }

    // §15-7-4/-5 (ruling 99): with a payable link card but NOTHING the free play/use could land
    // (only an over-cost [TS] card in hand), the gate is still offered; answering yes really
    // trashes the link card and the play half is simply skipped.
    #[test]
    fn the_trash_gate_is_offered_with_no_playable_ts_card() {
        let reg = Registry::new(vec![&CARD, &TS5, &TS6, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-FILL"], &["T-FILL"]));
        g.players[0].hand = vec!["BT25-073".into(), "T-TS6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&TRASH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to free-play");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.links().is_empty()),
            "the cost really was paid"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-TS6".to_string()],
            "the over-cost [TS] card stayed in hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Inherited would-leave prevent: a deletion of the host (Dragomon buried) is bought off by
    // trashing 1 of its link cards.
    #[test]
    fn inherited_prevents_leave_by_trashing_own_link() {
        let reg = Registry::new(vec![&CARD, &TS6, &FILL, &DEL]);
        let mut g = base();
        // Dragomon buried under T-TS6; the host holds 1 link card.
        g.players[0]
            .battle
            .push(inst(1, &["BT25-073", "T-TS6"], &["T-FILL"]));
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
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&PREVENT_GATE)
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(saw_gate, "the prevent gate was offered");
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(me.is_some(), "the host didn't leave");
        assert!(
            me.is_some_and(|i| i.links().is_empty()),
            "the link card was trashed"
        );
    }

    #[test]
    fn static_shape() {
        assert!(CARD.properties.contains(&Property::Jamming));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(4) && r.cost == 3)
        );
        let game = Game::new();
        let registry = Registry::new(vec![&CARD, &TS5, &TS6, &FILL]);
        let ctx = Ctx::test_new(
            &game,
            &registry,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(ts_le5(&ctx, LiveCard::loose(&TS5)));
        assert!(
            !ts_le5(&ctx, LiveCard::loose(&TS6)),
            "cost 6 is over the line"
        );
        assert!(!ts_le5(&ctx, LiveCard::loose(&FILL)), "no [TS] trait");
    }
}
