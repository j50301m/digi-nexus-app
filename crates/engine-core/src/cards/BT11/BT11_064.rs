//! BT11-064 Greymon (X Antibody)（グレイモンX抗体） — Black/Red Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Dinosaur]/[X Antibody], Virus.
//! Digivolve: Black/Red Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Greymon]
//!         [Your Turn] When this Digimon would digivolve into a card with [Greymon] in its name, reduce
//!           the cost by 1 for each of that card's colors.
//! Inherited: [All Turns] When this Digimon with [Greymon] or [Omnimon] in its name would be deleted or
//!           returned to your hand or deck by an effect, by placing 1 [X Antibody] from this Digimon's
//!           digivolution cards at the bottom of its owner's deck, prevent this Digimon from leaving play.
//! Security: (none)
//!
//! References: §15-7-2.

use crate::card_query::catalog::bt11_064 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_064::PREVENT_COST_PICK;
use crate::decision::prompt::catalog::bt11_064::PREVENT_GATE;

fn would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // SELF-keyed: "when THIS Digimon would digivolve" — the digivolving instance must be this card.
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    // "into a card with [Greymon] in its name" (CONTAINS, alias-aware).
    let Some(into_def) = ctx.registry.get(into) else {
        return Ok(Outcome::Nothing);
    };
    if !query::PRINTED_1.matches(&into_def) {
        return Ok(Outcome::Nothing);
    }
    // "reduce the cost by 1 for each of that card's colors" — the count of the INTO card's colours.
    let n = into_def.printed_colors().len() as i32;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(n)))
}

/// The prevent cost's source card: [X Antibody] = the card NAMED exactly "X Antibody".
fn is_x_antibody(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_X_ANTIBODY.matches(&d)
}

static INHERITED_WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false;
        }
        if by_player.is_none() {
            return false; // effect leave only
        }
        if !top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            d.matches_name(&query::PRINTED_1) || d.matches_name(&query::NAME_CONTAINS_OMNIMON)
        }) {
            return false;
        }
        // §15-7-2: the cost must be PAYABLE — an [X Antibody]-named under-card to place at deck bottom.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::This,
            accept: is_x_antibody,
            count: CostCardCount::Exact(1),
            distinct_names: false,
            auto_all: false,
            prompt: &PREVENT_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-064",
    name: "グレイモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Greymon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon with [Greymon] or [Omnimon] in its name would be deleted or returned to your hand or deck by an effect, by placing 1 [X Antibody] from this Digimon's digivolution cards at the bottom of its owner's deck, prevent this Digimon from leaving play.",
                "【お互いのターン】名称に「グレイモン」か「オメガモン」を含むこのデジモンが効果で消滅するときか、手札、デッキに戻るとき、このデジモンの進化元から、「X抗体」1枚をデッキの下に戻すことで、消滅せず、手札、デッキに戻らない。",
                "【雙方回合】名稱包含「暴龍獸」或「奧米加獸」的此數碼寶貝因效果即將消滅時，或即將放回手牌、卡組時，從此數碼寶貝的進化元中，將1張「X抗體」放回卡組下面，即不會消滅，不會放回手牌、卡組。",
                "【双方的回合】当名称中包含“暴龙兽”或“奥米加兽”的此数码宝贝因效果将要被消灭时，或将要放回到手牌、卡组时，可从此数码宝贝的进化源中，将1张“X抗体”放回到卡组最下方，并使此数码宝贝不会被消灭，不会放回到手牌、卡组。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon would digivolve into a card with [Greymon] in its name, reduce the cost by 1 for each of that card's colors.",
                "【自分のターン】このデジモンが名称に「グレイモン」を含むカードに進化するとき、そのカードの色1色ごとに支払うコスト-1。",
                "【我方回合】此數碼寶貝進化成名稱包含「暴龍獸」的卡片時，該卡片每有1種顏色，耗費消耗值-1。",
                "【我方的回合】当此数码宝贝将要进化成名称中包含“暴龙兽”的卡牌时，该卡牌每有1种颜色，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_digivolve_reduce(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 2-colour [Greymon]-name target (cost reduced by 2).
    static METALGREY: CardDef = CardDef {
        number: "T-MG",
        name: "メタルグレイモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static XAB_OPT: CardDef = CardDef {
        number: "T-XABO",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static GREY_TOP: CardDef = CardDef {
        number: "T-GTOP",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    fn del(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] WouldDigivolve: digivolving Greymon X into a 2-colour [Greymon]-name card reduces the
    // cost by 2 (one per colour).
    #[test]
    fn digivolve_into_two_colour_greymon_reduces_cost_by_two() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &METALGREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        // Greymon X (top) sits on a Greymon base.
        g.players[0].battle.push(inst(1, &["T-GREY", "BT11-064"]));
        g.players[0].hand = vec!["T-MG".into()];
        g.players[0].deck = vec!["T-GREY".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-MG"),
            "digivolved into MetalGreymon X"
        );
        // The Black Lv.4 line cost 5 − 2 (two colours) = 3 paid.
        assert_eq!(
            before - crate::memory_from(c, 0),
            5 - 2,
            "cost reduced by 2 (two-colour target)"
        );
    }

    // Inherited WouldLeave prevent: effect delete prevented by an [X Antibody]-named under-card.
    #[test]
    fn effect_delete_prevented() {
        let reg = Registry::new(vec![&CARD, &GREY_TOP, &XAB_OPT, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        let mut mon = inst(1, &["T-XABO", "BT11-064", "T-GTOP"]);
        mon.suspended = false;
        g.players[0].battle.push(mon);
        g.players[1].battle.push(inst(20, &["T-GTOP"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Digimon did NOT leave (prevent paid)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 1,
            "[X Antibody] went to the deck bottom"
        );
    }

    // §15-7-2: the prevent's `cost` is the REAL deck-bottom return of the [X Antibody]
    // under-card (the engine's cost gate reads that op's report; an empty / stand-in cost would be
    // vacuously "paid"). Pure run of the inherited box on the carrier's effect-leave.
    #[test]
    fn prevent_cost_is_the_real_x_antibody_return() {
        let reg = Registry::new(vec![&CARD, &GREY_TOP, &XAB_OPT, &GREYMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        // p0 stack: [Greymon (idx 0), X Antibody (idx 1), Greymon X (buried), WarGreymon (top)].
        g.players[0]
            .battle
            .push(inst(1, &["T-GREY", "T-XABO", "BT11-064", "T-GTOP"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT11-064".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::Deleted,
            },
            When::WouldLeave,
            Some(PrintedOn::inherited("BT11-064".into())),
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let effect = CARD
            .effects
            .iter()
            .find(|effect| effect.timing() == When::WouldLeave)
            .expect("registered prevent");
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            effect.test_run(&ctx).expect("no pause")
        else {
            panic!("expected a prevent");
        };
        let (outcome, _) =
            crate::sim::Sim::test_cost_body(effect, &ctx, &answers).expect("payment resolves");
        assert!(matches!(
            outcome,
            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                replace: crate::ReplaceData::PreventLeave,
                ..
            })
        ));
        assert!(
            matches!(
                           cost.as_slice(),
                           [crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                               host: 1,
            cards: crate::UnderCardSetData::Chosen(stack_indices),
                            .. }] if stack_indices == &vec![crate::SelectedUnderCardData::test_selected(1, 1)]
                       ),
            "the cost names the [X Antibody] under-card (index 1), not the Greymon: {cost:?}"
        );
    }

    #[test]
    fn two_single_colour_lines_plus_special() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("グレイモン") && r.cost == 0)
        );
    }

    // A SECOND card named [X Antibody] (another printing) — so a test can tell which one paid.
    static XAB_ALIAS: CardDef = CardDef {
        number: "T-XABA",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [X Antibody] digivolution cards, WHICH one pays the prevent is
    // the player's choice. Slot 0 is a non-qualifying [Greymon], so the second candidate is the
    // THIRD slot — an answer read as a slot index would return the wrong card.
    #[test]
    fn the_player_chooses_which_x_antibody_pays_the_prevent() {
        let reg = Registry::new(vec![
            &CARD, &GREY_TOP, &XAB_OPT, &XAB_ALIAS, &DELETER, &GREYMON,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(
            1,
            &["T-GREY", "T-XABO", "T-XABA", "BT11-064", "T-GTOP"],
        ));
        g.players[1].battle.push(inst(20, &["T-GTOP"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    candidates = options.clone();
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND [X Antibody]
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["T-XABO".to_string(), "T-XABA".to_string()],
            "both [X Antibody] digivolution cards were offered"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck,
            vec!["T-XABA".to_string()],
            "the [X Antibody] the player chose went to the deck bottom"
        );
        let mon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            mon.stack().contains(&"T-XABO".to_string()),
            "the [X Antibody] the player did NOT choose stayed under it"
        );
    }
}
