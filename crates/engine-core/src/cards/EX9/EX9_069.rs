//! EX9-069 Analog Youth（アナログの少年） — Tamer / White / play cost 3 / [DM].
//! [Effect]
//!   [Start of Your Main Phase] You may place 1 card from your hand face down as any of your [DM] trait
//!     Digimon's bottom digivolution card.
//!   [Your Turn] When face-down cards are placed as any of your Digimon's digivolution cards, by
//!     suspending this Tamer, gain 1 memory. Then, if you have 7 or fewer cards in your hand, ＜Draw 1＞.
//!   [Opponent's Turn] All of your Digimon with face-down digivolution cards gain ＜Reboot＞.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! Q&A references: Q4829, Q4978, Q4830.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_069::PLACE_GATE;
use crate::decision::prompt::catalog::ex9_069::PLACE_HOST;
use crate::decision::prompt::catalog::ex9_069::SUSPEND_GATE;

/// effect[0] `[Start of Your Main Phase]`: you may place 1 hand card face down under a [DM] Digimon.
fn start_of_main_place(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "any of your [DM] Digimon" — no host / empty hand ⇒ the optional clause is skipped.
    let hosts = ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::ex9_069::TRAIT_EXACT_1),
    );
    let hand_nonempty = !ctx.game.own_hand().is_empty();
    if hosts.is_empty() || !hand_nonempty {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        match place_one_hand_facedown_required_step(ctx, host)? {
            Some(op) => Ok(Outcome::Sequence(vec![op])),
            None => Ok(Outcome::Nothing),
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// effect[1] `[Your Turn]` (`When::AnyUnderPlaced`): when FACE-DOWN cards are placed under any of your
/// battle-area Digimon, suspend this Tamer, +1 memory, then ＜Draw 1＞ if hand ≤7.
const FACE_DOWN_PLACED_GAIN_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::UnderPlaced {
            host, face_down, ..
        } = &ctx.event
        else {
            return false;
        };
        // "when FACE-DOWN cards are placed": the event counts the face-down cards it added (§4-7-9
        // keeps them out of `placed`); a placement of face-up cards only does not qualify.
        if *face_down == 0 {
            return false;
        }
        // Q4829: only battle-area hosts (a breeding-area placement never reaches this sweep, but gate
        // defensively — `find_instance` is battle-only, so a breeding host would fail this too).
        if crate::find_instance(ctx.game, host.clone()).is_none_or(|(o, _)| o != ctx.controller) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2: the suspend cost must be payable (Q4978: not paying it skips the memory + draw).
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
            Ok(Outcome::then_sequence(
                vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }],
                |ctx, _applied| {
                    // The hand threshold is read after the memory gain.
                    Ok(if ctx.game.hand_len(ctx.controller) <= 7 {
                        Outcome::Sequence(vec![Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-069",
    name: "アナログの少年",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] You may place 1 card from your hand face down as any of your [DM] trait Digimon's bottom digivolution card.",
                "【自分のメインフェイズ開始時】自分の手札1枚を特徴に「DM」を持つ自分のデジモンの進化元の下に裏向きで置ける。",
                "【我方主要階段開始時】可將我方1張手牌背面朝上放置在我方擁有「DM」特徵的數碼寶貝進化元下面。",
                "【我方的主要阶段开始时】可以将我方1张手牌正面朝下置于我方拥有“DM”特征的数码宝贝进化源最下方。",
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
                "[Your Turn] When face-down cards are placed as any of your Digimon's digivolution cards, by suspending this Tamer, gain 1 memory. Then, if you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【自分のターン】自分のデジモンの進化元に裏向きのカードが置かれたとき、このテイマーをレストさせることで、メモリー+1。その後、自分の手札が7枚以下なら、≪1ドロー≫。",
                "【我方回合】背面朝上的卡片放置在我方數碼寶貝的進化元時，使此馴獸師休息，記憶體+1。之後，若我方手牌在7張卡片以下，《1抽》。",
                "【我方的回合】当我方数码宝贝的进化源中放置正面朝下的卡牌时，可将此驯兽师转换为休息状态，并使内存值+1。此后，若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_place(ctx),
            },
        ),
        Effect::staged(
            When::AnyUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &FACE_DOWN_PLACED_GAIN_MEMORY_STAGES,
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
    // `[Opponent's Turn]` board aura: your Digimon that have ≥1 face-down digivolution card gain
    // ＜Reboot＞. `YourInstanceMatching` reads the static face-down count (no recursion).
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourInstanceMatching(|d, inst| {
            d.is_digimon() && inst.face_down_under_count() > 0
        }),
        turn: TurnScope::OpponentTurn,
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
    // A [DM] Digimon host. Its own [Main] places the DECK TOP face down under itself (a face-down
    // placement) — driving the [Your Turn] AnyUnderPlaced observer.
    static DM_HOST: CardDef = CardDef {
        number: "T-DMH",
        name: "DMhostmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DM],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceFacedownAsDigivolution {
                            player: ctx.controller,
                            host: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                            source: FacedownSource::DeckTop,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A [DM] Digimon whose [Main] places a FACE-UP trash card under itself (non-empty `placed`) —
    // the [Your Turn] observer must NOT fire for a face-up placement.
    static DM_FACEUP: CardDef = CardDef {
        number: "T-DMU",
        name: "DMfaceupmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DM],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: ctx.controller,
                            host: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HAND",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: yes-gate → pick a [DM] host → place a hand card face down under it.
    // [Start of Your Main Phase] (effect index 0) end-to-end: advancing out of Breeding really
    // places the hand card face down under the [DM] host.
    #[test]
    fn start_of_main_end_to_end_places_hand_card_facedown() {
        let reg = Registry::new(vec![&CARD, &DM_HOST, &HANDCARD, &OPP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing out of Breeding opens Main
        g.turn_count = 4;
        g.memory = 4;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-069"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-DMH"])); // the [DM] host
        g.players[0].hand = vec!["T-HAND".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[
                Answer::Iids(vec![2]),    // the "you may place" gate
                Answer::Iids(vec![2]),    // the [DM] host that receives it
                Answer::Indices(vec![0]), // the hand card to place
                // the face-down placement now triggers effect[1] — accept its §15-7-4 suspend gate.
                Answer::Bool(true),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-HAND"),
            "the hand card left the hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.facedown_digivolution().len()),
            Some(1),
            "…placed face down under the [DM] host"
        );
        assert_eq!(c.phase, Phase::Main);
    }

    #[test]
    fn start_of_main_places_hand_card_facedown_under_dm() {
        let reg = Registry::new(vec![&CARD, &DM_HOST, &HANDCARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-069"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-DMH"])); // a [DM] host
        g.players[0].hand = vec!["T-HAND".into()];
        // yes-gate, then host pick (iid 2), then place-cost hand pick (index 0).
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-069".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match start_of_main_place(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::PlaceFacedownAsDigivolution { host: expected_instance_0, .. } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
                "places the hand card face down under the [DM] host (iid 2), got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [Your Turn]: a FACE-DOWN placement under a battle-area Digimon → suspend the Tamer, +1 memory,
    // ＜Draw 1＞ (hand ≤7). Driven end-to-end through the AnyUnderPlaced sweep.
    #[test]
    fn face_down_placement_suspends_gains_and_draws() {
        let reg = Registry::new(vec![&CARD, &DM_HOST, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-069"])); // the Tamer (unsuspended)
        g.players[0].battle.push(on_field(2, &["T-DMH"])); // the [DM] host that self-places face down
        g.players[0].deck = vec!["T-PLN".into(); 4]; // deck top → placed face down + the draw
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory - mem_before, 1, "+1 memory");
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ (hand ≤7)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // §15-7-4: the suspend cost is the player's choice — declining ends the whole clause (Q4978), so
    // the Tamer stays unsuspended and no memory or card is gained.
    #[test]
    fn declining_the_suspend_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &DM_HOST, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-069"]));
        g.players[0].battle.push(on_field(2, &["T-DMH"]));
        g.players[0].deck = vec!["T-PLN".into(); 4];
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("a readable decision").clone();
            let decline = d.prompt.label.as_ref() == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate;
            saw_gate |= decline;
            r = e.answer_choice(Answer::Bool(!decline));
        }
        assert!(saw_gate, "the suspend cost was offered as a gate");
        let c = e.committed();
        assert_eq!(c.memory, mem_before, "declined → no memory");
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "declined → no ＜Draw 1＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "declined → the Tamer never suspended"
        );
    }

    // [Your Turn] negative: a FACE-UP placement (non-empty `placed`) never triggers (revert-proof for
    // the face-down-only gate).
    #[test]
    fn face_up_placement_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &DM_FACEUP, &HANDCARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-069"]));
        g.players[0].battle.push(on_field(2, &["T-DMU"])); // places a FACE-UP trash card under itself
        g.players[0].trash = vec!["T-HAND".into()];
        g.players[0].deck = vec!["T-PLN".into(); 4];
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory, mem_before, "a face-up placement gains no memory");
        assert_eq!(c.players[0].hand.len(), hand_before, "no draw");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Tamer stays unsuspended"
        );
    }

    // [Your Turn] direct-body negative: an empty `placed` but a breeding-area host is not in battle →
    // the host-in-battle gate rejects it (Q4829; iid 99 isn't on any battle field).
    #[test]
    fn breeding_or_unknown_host_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &DM_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-069"]));
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-069".into()),
            0,
            crate::LiveEvent::UnderPlaced {
                origin: crate::UnderPlacementOriginData::default(),
                host: 99, // not a battle-area instance
                by: 0,
                face_down: 1,
                tamer: false,
                placed: Vec::new(),
                self_cycle: false,
            },
            When::AnyUnderPlaced,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a non-battle host never triggers (Q4829)"
        );
    }

    // [Opponent's Turn] aura: a Digimon WITH a face-down digivolution card gains ＜Reboot＞ on the
    // opponent's turn; one WITHOUT does not (revert-proof for the instance-state scope).
    #[test]
    fn reboot_aura_only_on_facedown_digimon_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &DM_HOST, &HANDCARD]);
        let mut g = Game::new();
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-069"])); // the Tamer
        let mut with_fd = on_field(2, &["T-DMH"]);
        with_fd.set_facedown_digivolution(vec!["T-HAND".into()]); // has a face-down dv card
        g.players[0].battle.push(with_fd);
        g.players[0].battle.push(on_field(3, &["T-DMH"])); // no face-down dv card
        let mut tamer = on_field(4, &["EX9-069"]);
        tamer.set_facedown_digivolution(vec!["T-HAND".into()]); // a Tamer's stored card (§4-8)
        g.players[0].battle.push(tamer);
        // Opponent's turn (turn = 1, controller of the Tamer = p0).
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 4, Property::Reboot),
            "a Tamer with a face-down card under it is not a Digimon"
        );
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 2, Property::Reboot, true);
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Reboot),
            "a Digimon with a face-down dv card gains ＜Reboot＞ on the opponent's turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Reboot),
            "a Digimon without a face-down dv card does not"
        );
        // On YOUR turn the [Opponent's Turn] aura is off.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Reboot),
            "the aura is [Opponent's Turn]-only"
        );
    }

    // [Security]: a checked Analog Youth is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["EX9-069".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-069")),
            "the Tamer played from security for free"
        );
    }
}
