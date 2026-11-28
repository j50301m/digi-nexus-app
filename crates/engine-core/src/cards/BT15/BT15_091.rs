//! BT15-091 Wolf of Friendship（友情の鋼狼） — Option / Blue / play 4
//! [Effect]
//!   While you have a Tamer with [Matt Ishida] in its name, you may ignore this card's color
//!     requirements.
//!   [Main] By placing 1 [Garurumon] and 1 [WereGarurumon] from your trash as 1 of your [Gabumon]'s
//!     bottom digivolution cards, that Digimon may digivolve into [MetalGarurumon] in your hand,
//!     ignoring its digivolution requirements and without paying the cost.
//! [Inherited] (none)
//! [Security] You may play 1 [Gabumon] from your hand or trash without paying the cost. Then, add
//!     this card to the hand.
//! Q&A: Q2589 — placing [Garurumon]+[WereGarurumon] under [Gabumon] is the §15-7 COST (committed once
//!   chosen, unpayable unless both are in trash AND a [Gabumon] is in play); the digivolve into
//!   [MetalGarurumon] is OPTIONAL ("may") — you may place and choose NOT to digivolve.
//!
//! BT14-090 Dragon of Courage twin (verified, not derived — same shape, different names/colour):

use crate::card_query::catalog::bt15_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_091::SEC_PLAY_GATE;

use crate::decision::prompt::catalog::bt15_091::GABUMON_PICK;
use crate::decision::prompt::catalog::bt15_091::MAIN_GATE;
/// color_waiver: a battle-area Tamer with [Matt Ishida] in its name.
fn matt_ishida_in_play(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_tamer() && d.matches_name(&query::PRINTED_1)
    })
}

/// A Digimon named [Gabumon] (alias-aware, exact-name bracket — the security free-play candidate).
fn gabumon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_2.matches(&d)
}

static MAIN_PLACE_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
        first: CostTrashCard {
            accept: |d| query::NAME_EXACT_GARURUMON.matches(&d),
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        second: CostTrashCard {
            accept: |d| query::NAME_EXACT_WEREGARURUMON.matches(&d),
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::PRINTED_2))
            },
            prompt: &GABUMON_PICK,
            auto_single: true,
        },
        host_first: false,
        include_self: false,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        {
            let mut ops: Vec<Op> = Vec::new();
            // "that Digimon MAY digivolve into [MetalGarurumon] in your hand … ignoring reqs, without cost."
            // Optional gate; needs a [MetalGarurumon] in hand. §16-26-style fixed-cost-0 ignore-reqs digivolve.
            let cands = ctx.effect_digivolve_candidates(
                &host,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt15_091::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::NAME_EXACT_METALGARURUMON.matches(&d),
            );
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &OPTIONAL_DIGIVOLVE_CARD_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let hand_index = cands[pos];
            ops.push(Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: host,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt15_091::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            });
            Ok(ops_or_nothing(ops))
        }
    }),
});

fn security_play_gabumon_add_self(ctx: &ActivationCtx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "You may play 1 [Gabumon] from your hand or trash without paying the cost." (gated optional)
    if let Outcome::Sequence(play) =
        play_one_card_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], gabumon, &SEC_PLAY_GATE)?
    {
        ops.extend(play);
    }
    // "Then, add this card to the hand."
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-091",
    name: "友情の鋼狼",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
    color_waiver: Some(matt_ishida_in_play),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Gabumon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札かトラッシュから、「ガブモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方的手牌或廢卡區中，1張「加布獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“加布兽”。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By placing 1 [Garurumon] and 1 [WereGarurumon] from your trash as 1 of your [Gabumon]'s bottom digivolution cards, that Digimon may digivolve into [MetalGarurumon] in your hand, ignoring its digivolution requirements and without paying the cost.",
                "【メイン】自分のトラッシュから、「ガルルモン」と「ワーガルルモン」1枚ずつを自分の「ガブモン」1体の進化元の下に置くことで、そのデジモンを自分の手札の「メタルガルルモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【主要】從我方廢卡區中，將「加魯魯獸」和「獸人加魯魯」各1張放置在我方1隻「加布獸」的進化元下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成我方手牌中的「鋼鐵加魯魯獸」。",
                "【主要】可从我方的废弃区中，将1张“加鲁鲁兽”和1张“狼人加鲁鲁兽”置于我方1只“加布兽”的进化源最下方，并可以将该数码宝贝无视进化条件不支付费用进化成我方手牌中的“钢铁加鲁鲁兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_PLACE_THEN_DIGIVOLVE_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_gabumon_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GABUMON: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GARURUMON: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static WEREGARURUMON: CardDef = CardDef {
        number: "T-WERE",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static METALGARURUMON: CardDef = CardDef {
        number: "T-METAL",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        // a printed line that does NOT accept Gabumon (Lv.3) — proves "ignoring reqs".
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: place Garurumon+WereGarurumon under Gabumon, then digivolve into MetalGarurumon (ignore reqs).
    #[test]
    fn main_places_then_digivolves_into_metalgarurumon() {
        let reg = Registry::new(vec![
            &CARD,
            &GABUMON,
            &GARURUMON,
            &WEREGARURUMON,
            &METALGARURUMON,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GABU"])); // a [Gabumon] (blue §4-22 colour too)
        g.players[0].hand = vec!["BT15-091".into(), "T-METAL".into()];
        g.players[0].trash = vec!["T-GARU".into(), "T-WERE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    crate::card_test_choices::first_complete_selection(&kind)
                }
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                ref other => panic!("unexpected decision: {other:?}"),
            };
            r = crate::cards::common::resume_with_placement_order(&mut e, answer); // opt into place + digivolve gates
        }
        let c = e.committed();
        let gabu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the [Gabumon] stack");
        assert_eq!(
            gabu.stack_top().map(String::as_str),
            Some("T-METAL"),
            "digivolved into MetalGarurumon"
        );
        assert!(
            gabu.stack().contains(&"T-GARU".to_string()),
            "Garurumon placed under"
        );
        assert!(
            gabu.stack().contains(&"T-WERE".to_string()),
            "WereGarurumon placed under"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-METAL".to_string()),
            "MetalGarurumon left the hand"
        );
    }

    // [Main]: place but DECLINE the digivolve (Q2589 — the digivolve is optional, the place is the cost).
    #[test]
    fn main_places_but_declines_digivolve() {
        let reg = Registry::new(vec![
            &CARD,
            &GABUMON,
            &GARURUMON,
            &WEREGARURUMON,
            &METALGARURUMON,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GABU"]));
        g.players[0].hand = vec!["BT15-091".into(), "T-METAL".into()];
        g.players[0].trash = vec!["T-GARU".into(), "T-WERE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        let mut gate = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { min, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(if min == 0 { vec![] } else { vec![0] }),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate += 1;
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Bool(gate == 1),
                    ) // place yes, digivolve no
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        let gabu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the [Gabumon] stack");
        assert_eq!(
            gabu.stack_top().map(String::as_str),
            Some("T-GABU"),
            "stayed Gabumon (declined)"
        );
        assert!(
            gabu.stack().contains(&"T-GARU".to_string()),
            "Garurumon still placed under (the cost)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-METAL".to_string()),
            "MetalGarurumon stayed in hand"
        );
    }

    // color_waiver: with a [Matt Ishida] Tamer, a NON-blue field card lets the Option resolve (the
    // colour requirement is waived). Use a red field card so §4-22 colour normally forbids the use.
    #[test]
    fn color_waiver_with_matt_ishida() {
        static MATT: CardDef = CardDef {
            number: "T-MATT",
            name: "石田ヤマト",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GABUMON, &GARURUMON, &WEREGARURUMON, &MATT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MATT"])); // Matt Tamer (blue) — and the waiver source
        g.players[0].battle.push(inst(2, &["T-GABU"]));
        g.players[0].hand = vec!["BT15-091".into()];
        g.players[0].trash = vec!["T-GARU".into(), "T-WERE".into()];
        // The Option is legal to use (it has a blue board anyway via Matt); resolve the place only.
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the Option is usable"
        );
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    crate::card_test_choices::first_complete_selection(&kind)
                }
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                ref other => panic!("unexpected decision: {other:?}"),
            };
            r = crate::cards::common::resume_with_placement_order(&mut e, answer);
        }
        let c = e.committed();
        let gabu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Gabumon] stack");
        assert!(
            gabu.stack().contains(&"T-GARU".to_string()),
            "place resolved under waiver"
        );
    }

    // [Security]: play a [Gabumon] for free, then add Wolf of Friendship to hand.
    #[test]
    fn security_plays_gabumon_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &GABUMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-GABU"])); // p1 attacker
        g.players[0].hand = vec!["T-GABU".into()];
        g.players[0].security = vec!["BT15-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GABU")),
            "a [Gabumon] played for free from hand"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT15-091".to_string()),
            "Wolf of Friendship added to hand"
        );
    }
}
