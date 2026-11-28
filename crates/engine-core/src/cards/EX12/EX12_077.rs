//! EX12-077 Proximamon（プロキシマモン） — Digimon / White·Red·Purple / Lv.7 / DP 15000 / play 15 / Mega /
//!   Virus / [Unique]/[VB].
//! Digivolve (standard): Red·Purple Lv.6: Cost 5 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.6 w/[Gammamon] in text or w/[VB] trait: Cost 5
//!   [DNA Digivolve] Red/blue Lv.6 + black/purple Lv.6: Cost 0 (2×2 = 4 `DnaReq` lines).
//! [Effect]
//!   ＜Security A. +1＞ ＜Blocker＞
//!   [On Play] [When Digivolving] By placing 2 cards with [Gammamon] in their texts or the [VB]
//!     trait from your hand or trash as 1 of your Digimon's top or bottom digivolution cards,
//!     delete 1 of your opponent's Digimon or Tamers.
//!   [On Play] [When Digivolving] [When Attacking] [Counter] [Once Per Turn] You may play or use
//!     1 play or use cost 10 or lower card with [Gammamon] in its text or the [VB] trait from any
//!     of your Digimon's digivolution cards without paying the cost.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q6898 — 1 hand + 1 trash is allowed for box1's cost; Q6899 — the "by placing 2" is
//!   ALL-OR-NOTHING; Q6900 — one [Counter] per attack; Q6902 — the multiple boxes
//!   triggering together are ordered by the player (pending machinery).
//!
//! - box1 ([On Play]/[When Digivolving], NO OPT): the shared
//!   mixed-zone placement cost (Q6898/Q6899) onto a CHOSEN host (any of your
//!   Digimon incl. self), each placed card individually TOP (directly below the active top) or
//!   BOTTOM (§4-4-2) by a mode pick — then a mandatory delete of 1 opponent Digimon OR Tamer
//!   (a hand-built card-type-OR pool, the EX10-010 idiom).
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_077::HOST_PICK;
use crate::decision::prompt::catalog::ex12_077::PLACE_GATE;
use crate::decision::prompt::catalog::ex12_077::PLACE_PICK;
use crate::decision::prompt::catalog::ex12_077::POSITION_PICK;
// Position labels: "top or bottom digivolution cards" from the card text.
use crate::decision::prompt::catalog::ex12_077::DELETE_PICK;
use crate::decision::prompt::catalog::ex12_077::FREE_GATE;
use crate::decision::prompt::catalog::ex12_077::FREE_PICK;
use crate::decision::prompt::catalog::ex12_077::MODE_BOTTOM;
use crate::decision::prompt::catalog::ex12_077::MODE_TOP;

/// A card with [Gammamon] in its text OR the [VB] trait (any card type).
fn gammamon_text_or_vb(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_077::TEXT_GAMMAMON.matches(&d)
        || crate::card_query::catalog::ex12_077::TRAIT_EXACT_1.matches(&d)
}

/// DUAL cards can only be used, so their play-cost circle never qualifies this effect.
fn under_play_or_use_eligible(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    match PlayUsePermission::PlayOrUse.action_for(d) {
        Some(PlayUseAction::Use) => {
            let cost = ctx.option_use_cost(ctx.controller, CardZone::Under, &d);
            cost.matches(|cost| cost <= 10) && ctx.option_card_usable_free(ctx.controller, d)
        }
        Some(PlayUseAction::Play) => d.is_play_cost_at_most(10),
        None => false,
    }
}

/// box1: by placing 2 (mixed hand/trash) onto a chosen host (top/bottom each) → delete 1
/// opponent Digimon or Tamer.
static PLACE_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: gammamon_text_or_vb,
        count: CostCardCount::Exact(2),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::OwnDigimon(&HOST_PICK),
        position: CostPlacementPosition::Choose {
            prompt: &POSITION_PICK,
            top: &MODE_TOP,
            bottom: &MODE_BOTTOM,
        },
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "delete 1 of your opponent's Digimon or Tamers" — a card-type OR the AND-only Filter
        // can't express (the EX10-010 idiom).
        let opp = 1 - ctx.controller;
        let cands: Vec<Iid> = ctx
            .game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect();
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    }),
});

/// box2 (quad timing, one shared key): play or use 1 cost-≤10 specified card from ANY of your
/// Digimon's digivolution cards, free.
fn play_or_use_from_under(ctx: &ActivationCtx) -> RunResult {
    let hosts: Vec<_> = ctx.all_digimons(Filter::your_digimon());
    let accept = |d: LiveCard<'_>| gammamon_text_or_vb(d) && under_play_or_use_eligible(ctx, d);
    if !hosts
        .iter()
        .any(|host| any_under_card(ctx, host.clone(), accept))
    {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&FREE_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play_where(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_from_hosts_prompt(&hosts, accept, (1, 1), &FREE_PICK),
                |def| PlayUsePermission::PlayOrUse.action_for(def) == Some(PlayUseAction::Play),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let host = selected.host();
        let stack_idx = selected.position();
        let card = ctx
            .game
            .instance(&host)
            .and_then(|inst| inst.under(ctx.registry, stack_idx));
        let op = match card {
            Some(d) if PlayUsePermission::PlayOrUse.action_for(d) == Some(PlayUseAction::Use) => {
                Op::UseOptionFree {
                    player: ctx.controller,
                    source: OptionUseSource::UnderInstance { card: selected },
                    payment: Payment::WithoutPaying,
                    used_to_security: false,
                    waive_color: false,
                }
            }
            Some(d) if d.printed_card_type() == CardType::Digimon => Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },
            Some(d) if d.printed_card_type() == CardType::Tamer => Op::PlayUnderCardAsTamer {
                card: selected,
                payment: Payment::WithoutPaying,
            },
            _ => return Ok(Outcome::Nothing), // a Digi-Egg under-card can be neither played nor used
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-077",
    name: "プロキシマモン",
    card_type: CardType::Digimon,
    colors: &[Color::White, Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    traits: &[crate::TypeTrait::UNIQUE, crate::TypeTrait::VB],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.6 w/[Gammamon] in text or w/[VB] trait: Cost 5" — the trait half.
        DigivolveReq {
            traits: &["VB"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.6 w/[Gammamon] in text: Cost 5.
        DigivolveReq {
            level: Some(6),
            cost: 5,
            in_text: Some(TextToken::Gammamon),
            ..DigivolveReq::EMPTY
        },
    ],

    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
    ],
    properties: &[Property::SecurityAttack(1), Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Counter] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】【カウンター】[ターン1回]",
                "【登場時】【進化時】【攻擊時】【反擊】［每回合1次］",
                "【登场时】【进化时】【攻击时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Counter] [Once Per Turn] You may play or use 1 play or use cost 10 or lower card with [Gammamon] in its text or the [VB] trait from any of your Digimon's digivolution cards without paying the cost.",
                "【登場時】【進化時】【アタック時】【カウンター】[ターン1回]自分のデジモンの進化元から、登場/使用コスト10以下の、「ガンマモン」の記述があるか特徴「VB」を持つカード1枚をコストを支払わず登場/使用できる。",
                "【登場時】【進化時】【攻擊時】【反擊】［每回合1次］從我方數碼寶貝的進化元中，1張登場/使用消耗值10以下、有記載「伽馬獸」或擁有「VB」特徵的卡片不需耗費消耗值即可登場/使用。",
                "【登场时】【进化时】【攻击时】【反击】[每回合1次]可以从我方数码宝贝的进化源中，不支付费用登场/使用1张登场费用/费用不高于10，且记述有“伽马兽”或拥有“VB”特征的卡牌。",
            ),
        },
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
                "[On Play] [When Digivolving] By placing 2 cards with [Gammamon] in their texts or the [VB] trait from your hand or trash as 1 of your Digimon's top or bottom digivolution cards, delete 1 of your opponent's Digimon or Tamers.",
                "【登場時】【進化時】自分の手札/トラッシュから、「ガンマモン」の記述があるか特徴「VB」を持つカード2枚を自分のデジモン1体の進化元の上か下だけに置くことで、相手のデジモン/テイマー1体を消滅させる。",
                "【登場時】【進化時】從我方手牌/廢卡區中，將2張有記載「伽馬獸」或擁有「VB」特徵的卡片只放置在我方1隻數碼寶貝的進化元上面或下面，並消滅對方1隻數碼寶貝/馴獸師。",
                "【登场时】【进化时】可从我方的手牌/废弃区中，将2张记述有“伽马兽”或拥有“VB”特征的卡牌仅置于我方1只数码宝贝的进化源最上方或最下方，并消灭对方的1只数码宝贝/驯兽师。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| play_or_use_from_under(ctx),
        };
        &[
            Effect::staged(
                When::OnPlay,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &PLACE_THEN_DELETE_STAGES,
                },
            ),
            Effect::staged(
                When::WhenDigivolving,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &PLACE_THEN_DELETE_STAGES,
                },
            ),
            BOX_0.at(When::WhenPlayedDigivolvingOrAttacking),
            BOX_0.at(When::Counter),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 15;
        g.next_iid = 100;
        g
    }

    // A [VB]-trait Digimon usable both as a placement card and an under-card to play.
    static VB_DGM: CardDef = CardDef {
        number: "T-VB77",
        name: "T-VB77",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // A [VB]-trait OPTION whose [Main] gains 4 memory (the NEW-4 use-from-under target).
    static VB_OPT: CardDef = CardDef {
        number: "T-VBOPT77",
        name: "T-VBOPT77",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::VB],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 4,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAMER77",
        name: "T-TAMER77",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VB_TAMER: CardDef = CardDef {
        number: "T-VBTAMER77",
        name: "T-VBTAMER77",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // The Digimon face cannot be played; this card must use its DUAL Option side from under.
    static VB_DUAL: CardDef = CardDef {
        number: "T-VBDUAL77",
        name: "T-VBDUAL77",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(15),
        traits: &[crate::TypeTrait::VB],
        dual: Some(DualSide {
            name: "Test Option",
            colors: &[Color::Red],
            use_cost: CardNumber::new(7),
            option_effect: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 3,
                        },
                    ]))
                },
            })],
        }),
        ..CardDef::EMPTY
    };
    // DUAL can never use this card: only the (irrelevant) Digimon-face number is ≤10.
    static VB_DUAL_USE12: CardDef = CardDef {
        number: "T-VBDUALUSE12",
        name: "T-VBDUALUSE12",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::VB],
        dual: Some(DualSide {
            name: "Test Option",
            colors: &[Color::Red],
            use_cost: CardNumber::new(12),
            option_effect: &[],
        }),
        ..CardDef::EMPTY
    };
    static HOSTB: CardDef = CardDef {
        number: "T-HOST77",
        name: "T-HOST77",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BASE6: CardDef = CardDef {
        number: "T-BASE677",
        name: "T-BASE677",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &VB_DGM,
            &VB_OPT,
            &OPP_TAMER,
            &VB_TAMER,
            &VB_DUAL,
            &VB_DUAL_USE12,
            &HOSTB,
            &BASE6,
        ])
    }

    fn finish_attack(e: &mut Engine, mut r: StepResult) -> StepResult {
        let mut steps = 0;
        while r == StepResult::AwaitDecision {
            steps += 1;
            assert!(steps <= 8, "attack follow-ups did not settle");
            r = match e
                .decision()
                .expect("attack follow-up")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                other => panic!("unexpected decision after under-card resolution: {other:?}"),
            };
        }
        r
    }

    #[test]
    fn box1_places_mixed_on_chosen_host_and_deletes_a_tamer() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-077".into(), "T-VB77".into()];
        g.players[0].trash = vec!["T-VB77".into()];
        g.players[0].battle.push(inst(1, &["T-HOST77"]));
        g.players[1].battle.push(inst(10, &["T-TAMER77"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        )); // box1 gate
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0, 1])); // hand VB + trash VB (Q6898 mixing)
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![1])); // host = the OTHER Digimon
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Number(1)); // hand card → BOTTOM
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Number(0)); // trash card → TOP (below the active top)
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // delete the TAMER
        // box2 (also triggered by the play) may then offer its gate — decline.
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack().len(),
            3,
            "both cards landed under the chosen host"
        );
        assert_eq!(host.stack_top().map(String::as_str), Some("T-HOST77"));
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent TAMER was deleted (card-type-OR pool)"
        );
    }

    // Two TRASH cards cannot ride one op (each picks its own position), so the ops must run
    // high index first — otherwise the first removal shifts the second index onto another card.
    #[test]
    fn two_trash_placements_take_the_cards_that_were_picked() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-077".into()];
        // Slots 0 and 1 are picked; slot 2 must be left behind.
        g.players[0].trash = vec!["T-VB77".into(), "T-VBOPT77".into(), "T-VB77".into()];
        g.players[0].battle.push(inst(1, &["T-HOST77"]));
        g.players[1].battle.push(inst(10, &["T-TAMER77"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        let mut picked = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(!picked))
                } // box1 gate yes, box2 no
                DecisionKind::ChooseMaterials { .. } if !picked => {
                    picked = true;
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 6]),
                    )
                }
                DecisionKind::ChooseCards { .. } if !picked => {
                    picked = true;
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(1))
                } // BOTTOM
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            host.stack().iter().any(|x| x == "T-VBOPT77"),
            "the card at slot 1 is the one that moved, got {:?}",
            host.stack()
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-VB77".to_string()],
            "slot 2 stayed behind"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card places 2 (hand+trash) under itself, then deletes the Tamer.
    #[test]
    fn when_digivolving_places_mixed_and_deletes_a_tamer() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BASE677"])); // Red Lv.6 — matches the digivolve req
        g.players[0].hand = vec!["EX12-077".into(), "T-VB77".into()];
        g.players[0].trash = vec!["T-VB77".into()];
        g.players[1].battle.push(inst(10, &["T-TAMER77"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        )); // box1 gate
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0, 1])); // hand VB + trash VB (Q6898 mixing)
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![1])); // host = self (the only Digimon)
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Number(1)); // hand card → BOTTOM
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Number(0)); // trash card → TOP (below the active top)
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // delete the TAMER
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack().len(),
            4,
            "the base + the digivolved top + both placed cards"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent TAMER was deleted (card-type-OR pool)"
        );
    }

    // Box coverage: the [Counter] registration (effect[3], same handler as box2) —
    // activated during the opponent's attack.
    #[test]
    fn counter_timing_uses_an_option_from_under_a_digimon() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10 + 4; // p0-axis: p1's turn (§16-16), room to observe the +4 gain
        let mut target = inst(4, &["EX12-077"]);
        target.suspended = true;
        g.players[0].battle.push(target);
        g.players[0]
            .battle
            .push(inst(2, &["T-VBOPT77", "T-HOST77"]));
        g.players[1].battle.push(inst(10, &["T-VB77"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(4),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the counter offer pauses");
        let mut r = e.answer_choice(Answer::Indices(vec![0])); // activate the sole field [Counter]
        assert_eq!(r, StepResult::AwaitDecision, "the box2 gate pauses");
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0])); // the single under-Option candidate
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-VBOPT77"),
            "§9-1-5: the used Option was trashed (NEW-4 use from under)"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            host.stack(),
            vec!["T-HOST77"],
            "the Option left the host's stack"
        );
    }

    #[test]
    fn box2_uses_an_option_from_under_a_digimon_new4() {
        let reg = registry();
        let mut g = game();
        g.memory = 5; // below the §1-4-2 cap so the under-Option's +4 is observable
        // 077 already on the field; a host Digimon carries a VB OPTION as a digivolution card.
        g.players[0].battle.push(inst(1, &["EX12-077"]));
        g.players[0].battle[0].entered_turn = 1;
        g.players[0]
            .battle
            .push(inst(2, &["T-VBOPT77", "T-HOST77"]));
        let mut tgt = inst(10, &["T-VB77"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        g.players[1].security = vec![SecCard::down("T-VB77".into())];
        let mut e = Engine::new(g, &reg);
        // Attack with 077 → box2 fires at the union's [When Attacking] half.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0])); // the single under-Option candidate
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0)); // any battle follow-ups
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            5 + 4,
            "the under-Option's [Main] resolved (NEW-4 use)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-VBOPT77"),
            "§9-1-5: the used Option was trashed"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            host.stack(),
            vec!["T-HOST77"],
            "the Option left the host's stack"
        );
    }

    #[test]
    fn box2_plays_a_digimon_from_under_without_paying() {
        let reg = registry();
        let mut g = game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["EX12-077"]));
        g.players[0].battle.push(inst(2, &["T-VB77", "T-HOST77"]));
        let mut foe = inst(10, &["T-VB77"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);

        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(finish_attack(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 10,
            "the under Digimon was played without paying its cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-VB77")),
            "the chosen under Digimon entered battle"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack(),
            vec!["T-HOST77"],
            "the played Digimon left its actual under-card source"
        );
    }

    #[test]
    fn box2_plays_a_tamer_from_under_without_paying() {
        let reg = registry();
        let mut g = game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["EX12-077"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-VBTAMER77", "T-HOST77"]));
        let mut foe = inst(10, &["T-VB77"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);

        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(finish_attack(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 10,
            "the under Tamer was played without paying its cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-VBTAMER77")),
            "the chosen under Tamer entered battle as a Tamer"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack(),
            vec!["T-HOST77"],
            "the played Tamer left its actual under-card source"
        );
    }

    #[test]
    fn box2_uses_a_dual_card_from_under_at_its_native_use_cost() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX12-077"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-VBDUAL77", "T-HOST77"]));
        let mut foe = inst(10, &["T-VB77"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);

        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(finish_attack(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 8,
            "the DUAL Option side resolved without paying its native use cost"
        );
        assert!(c.players[0].trash.iter().any(|card| card == "T-VBDUAL77"));
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-VBDUAL77")),
            "the DUAL card was used, never played as a Digimon"
        );
    }

    #[test]
    fn box2_does_not_offer_a_dual_card_above_its_use_cost_cap() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-077"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-VBDUALUSE12", "T-HOST77"]));
        let mut foe = inst(10, &["T-VB77"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);

        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10)
            }),
            StepResult::Idle,
            "a DUAL play cost of 8 cannot qualify its use-cost-12 Option side"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| { i.stack().iter().any(|card| card == "T-VBDUALUSE12") }),
            "the ineligible DUAL card remained at its real under-card source"
        );
    }

    #[test]
    fn printed_shape() {
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "two colour lines + the VB SDC line + the [Gammamon]-text line"
        );
        assert_eq!(CARD.dna.len(), 4, "2×2 OR-colour DNA combinations");
        assert!(CARD.effects[2].shares_box_with(&CARD.effects[3]));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Gammamon)
                    && r.level == Some(6)
                    && r.cost == 5),
            "the [Gammamon]-in-text SDC half"
        );
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "ガンマモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX12-077".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2), Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "the cost-5 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-077"),
            "digivolved onto the source"
        );
    }
}
