//! BT15-059 Airdramon（エアドラモン） — Digimon / Black / Lv.4 / DP 4000 / play 5 / digivolve Black 2 from Lv.3 /
//!   Champion / Vaccine / [Mythical Beast]/[SoC].
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.3 w/[SoC] trait: Cost 2
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 [Marvin Jackson] from your hand as this Digimon's
//!     bottom digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! [Security] (none)

use crate::card_query::catalog::bt15_059 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_059::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt15_059::PLACE_GATE;

/// "[Marvin Jackson]" — name-contains, alias-aware.
fn is_marvin(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::Hand),
        accept: is_marvin,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&common::CARD_PLACEMENT_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let mut ops: Vec<Op> = Vec::new();
        // The benefit (mandatory once the cost is paid): ＜De-Digivolve 1＞ 1 opponent Digimon.
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)?
        {
            ops.push(Op::DeDigivolve {
                iid: target,
                max: 1,
            });
        }
        Ok(ops_or_nothing(ops))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT15-059",
    name: "エアドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[SoC] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["SoC"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST, crate::TypeTrait::SOC],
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
            "[On Play] [When Digivolving] By placing 1 [Marvin Jackson] from your hand as this Digimon's bottom digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "【登場時】【進化時】自分の手札から、「マーヴィン・ジャクソン」1枚をこのデジモンの進化元の下に置くことで、相手のデジモン1体を≪退化1≫。",
            "【登場時】【進化時】從我方手牌中，將1張「馬文・傑克遜」放置到此數碼寶貝的進化元下面，將對方1隻數碼寶貝《退化1》。",
            "【登场时】【进化时】可从我方的手牌中，将1张“马文 杰克逊”置于此数码宝贝的进化源最下方，并将对方的1只数码宝贝《退化1》。",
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
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MARVIN: CardDef = CardDef {
        number: "T-MV",
        name: "マーヴィン・ジャクソン",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place Marvin Jackson under → ＜De-Digivolve 1＞ the opponent's Lv.4 (peeled to Lv.3).
    #[test]
    fn on_play_places_marvin_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &MARVIN, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-059".into(), "T-MV".into()];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // Lv.4 over Lv.3 base
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let air = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT15-059"))
            .expect("Airdramon on field");
        assert_eq!(
            air.stack_bottom().map(String::as_str),
            Some("T-MV"),
            "Marvin Jackson placed at the bottom"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(
            opp.stack().len(),
            1,
            "opponent De-Digivolved (top peeled to Lv.3)"
        );
    }

    // No [Marvin Jackson] in hand → the whole effect does nothing (fail-closed cost).
    #[test]
    fn no_marvin_no_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-059".into()];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(
            opp.stack().len(),
            2,
            "no Marvin → no De-Digivolve → opponent unchanged"
        );
    }

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same place-Marvin-then-De-Digivolve effect, fired by digivolving.
    #[test]
    fn when_digivolving_places_marvin_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &MARVIN, &OPP_BASE, &OPP_TOP, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT15-059".into(), "T-MV".into()];
        g.players[0].deck = vec!["T-S3".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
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
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("SoC"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(
            opp.stack().len(),
            1,
            "opponent De-Digivolved via [When Digivolving] (top peeled to Lv.3)"
        );
    }

    // inherited ＜Reboot＞ on the carrier.
    #[test]
    fn inherited_grants_reboot() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-059", "T-TOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "carrier gains inherited ＜Reboot＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
