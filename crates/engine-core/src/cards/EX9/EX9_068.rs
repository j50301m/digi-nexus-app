//! EX9-068 Analogman（アナログマン） — Tamer / Black / play cost 4 / [DM].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When any of your play cost 7 or higher [Cyborg], [Machine] or [DM] trait Digimon are
//!     played, by suspending this Tamer, ＜Draw 1＞ and gain 1 memory. Then, you may place 1 card from
//!     your hand face down as any of those Digimon's bottom digivolution card.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4828 — the "Then, …" part after the "by suspending this Tamer" cost can't be processed if the
//!   cost isn't paid (the whole clause is one gated unit; not paying the suspend cost skips the
//!   face-down placement too).
//!
//! References: §15-7-2, §6-2-1-1.

use crate::card_query::catalog::ex9_068 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex9_068::PLAYED_HOST_PICK;

use crate::decision::prompt::catalog::ex9_068::SUSPEND_GATE;

/// The triggering played Digimon: play cost ≥7 AND carries the [Cyborg], [Machine] or [DM] trait.
fn cost7_cyborg_machine_dm(d: &impl CardTraits) -> bool {
    d.is_play_cost_at_least(7)
        && (crate::card_query::catalog::ex9_068::TRAIT_EXACT_CYBORG.matches(&d)
            || crate::card_query::catalog::ex9_068::TRAIT_EXACT_MACHINE.matches(&d)
            || crate::card_query::catalog::ex9_068::TRAIT_EXACT_DM.matches(&d))
}

/// effect[0] `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn_set_three(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// effect[1] `[Your Turn]`: when your cost-≥7 [Cyborg]/[Machine]/[DM] Digimon are played, suspend this
/// Tamer, ＜Draw 1＞ + gain 1 memory, then optionally place 1 hand card face down under THAT Digimon.
fn played_cost7_draw_gain_place_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        let host = iid.clone();
        // "ANY OF YOUR play cost 7+ [Cyborg]/[Machine]/[DM] Digimon" — own side + the played card qualifies.
        if *player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| cost7_cyborg_machine_dm(&d))
        {
            return false;
        }
        true
    })
}

const PLAYED_COST7_DRAW_GAIN_PLACE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2: the suspend cost must be payable (Q4828: not paying it skips the entire clause).
        // §15-7-4: paying the suspend is the player's choice — the gate is the run's first question.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let subjects: Vec<Iid> = ctx
                .event
                .digimon_plays()
                .filter(|play| {
                    play.player == ctx.controller
                        && play.facts.as_ref().is_some_and(|facts| {
                            facts.play_cost().matches(|cost| cost >= 7)
                                && (facts.matches_trait(&query::TRAIT_EXACT_CYBORG)
                                    || facts.matches_trait(&query::TRAIT_EXACT_MACHINE)
                                    || facts.matches_trait(&query::TRAIT_EXACT_DM))
                        })
                })
                .map(|play| play.iid.clone())
                .collect();

            Ok(Outcome::then_sequence(
                vec![
                    Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    },
                    Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ],
                move |ctx, _applied| {
                    // The optional placement reads the post-draw hand.
                    if !ctx.game.own_hand().is_empty()
                        && let Some(host) = ctx
                            .pick_from_iids_prompt(
                                subjects
                                    .into_iter()
                                    .filter(|iid| ctx.game.instance(iid).is_some())
                                    .collect(),
                                0,
                                1,
                                &PLAYED_HOST_PICK,
                            )?
                            .first()
                            .cloned()
                        && let Some(place_op) = place_one_hand_facedown_required_step(ctx, host)?
                    {
                        return Ok(Outcome::Sequence(vec![place_op]));
                    }
                    Ok(Outcome::Nothing)
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-068",
    name: "アナログマン",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::DM],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your play cost 7 or higher [Cyborg], [Machine] or [DM] trait Digimon are played, by suspending this Tamer, ＜Draw 1＞ and gain 1 memory. Then, you may place 1 card from your hand face down as any of those Digimon's bottom digivolution card.",
                "【自分のターン】特徴に「サイボーグ型」/「マシーン型」/「DM」を持つ登場コスト7以上の自分のデジモンが登場したとき、このテイマーをレストさせることで、≪1ドロー≫し、メモリー+1。その後、自分の手札1枚をそのデジモンの進化元の下に裏向きで置ける。",
                "【我方回合】我方擁有「生化型」/「機械型」/「DM」特徵登場消耗值7以上的數碼寶貝登場時，使此馴獸師休息，《1抽》、記憶體+1。之後，可將我方1張手牌背面朝上放置在該數碼寶貝的進化元下面。",
                "【我方的回合】当我方拥有“改造型”/“机械型”/“DM”特征且登场费用为7或更高的数码宝贝登场时，可将此驯兽师转换为休息状态，并《抽1张卡》，且内存值+1。此后，可以将我方1张手牌正面朝下置于该数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_set_three(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    played_cost7_draw_gain_place_trigger,
                )),
                stages: &PLAYED_COST7_DRAW_GAIN_PLACE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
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
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A play-cost-7 [Cyborg] Digimon (the triggering played Digimon + the face-down host).
    static CYBORG7: CardDef = CardDef {
        number: "T-CY7",
        name: "Cyborg7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A play-cost-4 [Cyborg] Digimon (cost gate must reject it).
    static CYBORG4: CardDef = CardDef {
        number: "T-CY4",
        name: "Cyborg4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A play-cost-7 NON-trait Digimon (trait gate must reject it).
    static PLAIN7: CardDef = CardDef {
        number: "T-PL7",
        name: "Plain7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HAND",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Start of Your Turn] negative: >2 memory → no set (revert-proof for the `<= 2` gate).
    #[test]
    fn start_of_turn_no_set_above_two() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 5, "no set when memory > 2");
    }

    // effect[1] `[Your Turn]` end-to-end: really playing the cost-7 [Cyborg] Digimon suspends the
    // Tamer, draws, gains 1 memory, and buries a hand card face down under the JUST-PLAYED Digimon.
    #[test]
    fn cost7_play_end_to_end() {
        let reg = Registry::new(vec![&CARD, &CYBORG7, &HANDCARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"])); // the Tamer, unsuspended
        g.players[0].hand = vec!["T-CY7".into(), "T-HAND".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3]; // the ＜Draw 1＞
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),       // §15-7-4: accept the suspend cost
                Answer::Iids(vec![100]),  // choose the just-played host
                Answer::Indices(vec![0]), // the hand card to bury
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("the Tamer is still there")
                .suspended,
            "the §15-7-2 suspend cost was paid"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-CY7"))
            .expect("the cost-7 [Cyborg] landed");
        assert_eq!(
            played.facedown_digivolution(),
            vec!["T-HAND".to_string()],
            "the face-down card went under the JUST-PLAYED Digimon, not the Tamer"
        );
        assert_eq!(c.memory, 10 - 7 + 1, "play cost 7, then +1 memory");
        assert_eq!(c.players[0].deck.len(), 2, "＜Draw 1＞ landed");
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-HAND"),
            "the buried card left the hand"
        );
    }

    // The optional placement reads the hand after ＜Draw 1＞, so a newly drawn card is offered.
    #[test]
    fn newly_drawn_card_is_visible_at_the_place_pause() {
        let reg = Registry::new(vec![&CARD, &CYBORG7, &HANDCARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"]));
        g.players[0].hand = vec!["T-CY7".into()];
        g.players[0].deck = vec!["T-OPP".into(), "T-OPP".into(), "T-HAND".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_place = false;
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Iids(vec![])],
            |d| {
                saw_place |= matches!(d.kind, DecisionKind::ChooseDigimon { min: 0, .. })
                    && d.prompt.intent == PickIntent::Choose;
            },
        );
        assert!(
            saw_place,
            "the drawn card makes the optional placement prompt appear"
        );
        assert!(
            e.committed().players[0].hand.iter().any(|c| c == "T-HAND"),
            "declining keeps the newly drawn card in hand"
        );
    }

    // An aura that raises every friendly battle-area card's play cost by 3 (N2, the
    // grantable `Modifier::PlayCost` — a current fact the print cannot see).
    static COST_AURA: CardDef = CardDef {
        number: "T-AURA-C",
        name: "Cost Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::PlayCost(3)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "play cost 7 or higher" reads the played Digimon's CURRENT play cost. A
    // printed-4 [Cyborg] that the board raises to 7 qualifies ⇒ the Tamer suspends and draws. (The
    // printed read saw 4 and never triggered.)
    #[test]
    fn cost4_play_raised_to_7_by_the_board_triggers() {
        let reg = Registry::new(vec![&CARD, &CYBORG4, &OPP, &COST_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"]));
        g.players[0].battle.push(on_field(2, &["T-AURA-C"]));
        g.players[0].hand = vec!["T-CY4".into()]; // printed 4 (the hand stays empty after: no place gate)
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),   // §15-7-4: accept the suspend cost
                Answer::Iids(vec![]), // decline the post-draw optional placement
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("tamer")
                .suspended,
            "the played [Cyborg] costs 4 + 3 = 7 NOW ⇒ the Tamer paid the suspend cost"
        );
        assert_eq!(c.players[0].deck.len(), 2, "＜Draw 1＞ landed");
    }

    // [Your Turn] direct body: a cost-7 [Cyborg] played → suspend, draw, gain, and (yes) place a hand
    // card face down UNDER THE PLAYED Digimon (host = the AnyPlayed iid).
    #[test]
    fn cost7_play_suspends_draws_gains_and_places_under_host() {
        let reg = Registry::new(vec![&CARD, &CYBORG7, &HANDCARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-CY7"])); // the just-played cost-7 [Cyborg]
        g.players[0].hand = vec!["T-HAND".into()]; // a hand card to place face down
        g.players[0].deck = vec!["T-OPP".into(); 3];
        // accept the suspend cost, yes-gate for the place, then the hand-card pick (index 0).
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Iids(vec![2]),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-068".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: crate::CardAtEvent::capture(&g, &reg, 2),

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayed,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends this Tamer, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                    "＜Draw 1＞, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::GainMemory { delta: 1, .. })),
                    "gains 1 memory, got {ops:?}"
                );
                // The face-down host MUST be the just-played Digimon (iid 2), NOT the Tamer.
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::PlaceFacedownAsDigivolution { host: 2, .. }
                    )),
                    "places the hand card face down UNDER the played Digimon (host=2), got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [Your Turn] negative: a cost-4 [Cyborg] played → nothing (cost gate, revert-proof).
    #[test]
    fn cost4_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &CYBORG4, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"]));
        g.players[0].battle.push(on_field(2, &["T-CY4"]));
        g.players[0].hand = vec!["T-HAND".into()];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-068".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: crate::CardAtEvent::capture(&g, &reg, 2),

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayed,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                {
                    let effect = CARD
                        .effects
                        .iter()
                        .find(|effect| effect.when == When::WhenPlayed)
                        .unwrap();
                    let Some(EffectCondition::AtTrigger(qualifies)) = effect.condition else {
                        panic!("expected an event-time condition");
                    };
                    if qualifies(&ctx) {
                        effect.test_run(&ctx).expect("no pause")
                    } else {
                        crate::OutcomeData::Nothing
                    }
                },
                crate::OutcomeData::Nothing
            ),
            "a cost-4 play never triggers (cost gate)"
        );
    }

    // [Your Turn] negative: a cost-7 NON-trait Digimon played → nothing (trait gate, revert-proof).
    #[test]
    fn cost7_non_trait_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN7, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"]));
        g.players[0].battle.push(on_field(2, &["T-PL7"]));
        g.players[0].hand = vec!["T-HAND".into()];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-068".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: crate::CardAtEvent::capture(&g, &reg, 2),

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayed,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                {
                    let effect = CARD
                        .effects
                        .iter()
                        .find(|effect| effect.when == When::WhenPlayed)
                        .unwrap();
                    let Some(EffectCondition::AtTrigger(qualifies)) = effect.condition else {
                        panic!("expected an event-time condition");
                    };
                    if qualifies(&ctx) {
                        effect.test_run(&ctx).expect("no pause")
                    } else {
                        crate::OutcomeData::Nothing
                    }
                },
                crate::OutcomeData::Nothing
            ),
            "a cost-7 non-trait play never triggers (trait gate)"
        );
    }

    // [Your Turn]: cost-7 [Cyborg] but the place is DECLINED → still suspends/draws/gains, no place.
    #[test]
    fn place_declined_still_draws_and_gains() {
        let reg = Registry::new(vec![&CARD, &CYBORG7, &HANDCARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"]));
        g.players[0].battle.push(on_field(2, &["T-CY7"]));
        g.players[0].hand = vec!["T-HAND".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        // accept the suspend cost, then decline the place.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Bool(false),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-068".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: crate::CardAtEvent::capture(&g, &reg, 2),

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayed,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "still suspends"
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::PlaceFacedownAsDigivolution { .. })),
                    "declined → no face-down placement, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // §15-7-4: the suspend cost is the player's choice — declining the gate ends the whole clause
    // (Q4828), so nothing suspends, draws or is placed.
    #[test]
    fn declining_the_suspend_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &CYBORG7, &HANDCARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-068"]));
        g.players[0].battle.push(on_field(2, &["T-CY7"]));
        g.players[0].hand = vec!["T-HAND".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-068".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 2,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: crate::CardAtEvent::capture(&g, &reg, 2),

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::WhenPlayed,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "declined → no suspend, no draw, no memory, no placement"
        );
    }

    // [Security]: a checked Analogman is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["EX9-068".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-068")),
            "the Tamer played from security for free"
        );
    }
}
