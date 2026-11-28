//! BT23-084 Erika Mishima.
//! tamer; green; play cost 4; level none; DP none.
//! Traits: Hudie, CS.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Security] Play this card without paying the cost.[Start of Your Main Phase] If you have a Digimon with the [CS] trait, gain 1 memory.[End of Your Turn] By suspending this Tamer and returning 1 of your Digimon with the [Hudie] trait to the hand, you may play 1 level 3 Digimon card with the [CS] trait from your hand to your empty breeding area without paying the cost.
//! Inherited:
//! [Your Turn] While this Digimon is [Hudiemon], [Eater Legion] or [Eater EDEN], it gains ＜Alliance＞.
//! Security:
//! None.

use crate::card_query::catalog::bt23_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_084::BREED_PICK;
use crate::decision::prompt::catalog::bt23_084::COST_GATE;
use crate::decision::prompt::catalog::bt23_084::HUDIE_PICK;

/// "1 level 3 Digimon card with the [CS] trait" — the breeding-play hand target.
fn lv3_cs_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::bt23_084::TRAIT_EXACT_1.matches(&d)
}

/// The level-3 [CS] hand cards this effect could play. §15-1-4: an occupied breeding area makes
/// the play impossible, so there is nothing to ask about.
fn breeding_targets(ctx: &Ctx) -> Vec<(usize, CardId)> {
    if ctx.game.breeding(ctx.controller).next().is_some() {
        return Vec::new();
    }
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(lv3_cs_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Start of Your Main Phase]`: if you have a [CS] trait Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_084::TRAIT_EXACT_1),
        )
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[End of Your Turn]`: suspend this Tamer + return 1 [Hudie] to hand → play 1 level-3 [CS]
/// Digimon card from hand to your EMPTY breeding area for free (no [On Play], Q5357).
static END_OF_TURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::suspend_self(),
        CostStep::material(SuspendMaterial::ReturnFieldToHand {
            candidates: |ctx| {
                ctx.all_digimons(
                    Filter::your_digimon()
                        .with_trait(&crate::card_query::catalog::bt23_084::TRAIT_EXACT_2)
                        .exclude(ctx.self_iid.clone()),
                )
            },
            prompt: &HUDIE_PICK,
        }),
    )),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        // §15-7-2 / §15-8-3-7 (Q3663): the hand is read, and chosen from, after the return —
        // a returned level-3 [CS] [Hudie] is simply one of the candidates.
        let cands = breeding_targets(ctx);
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&(hand_index, _)) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &BREED_PICK),
            )?
            .first()
            .and_then(|&pos| cands.get(pos))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayHandCardToBreeding {
            player: p,
            hand_index,
            payment: Payment::WithoutPaying,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT23-084",
    name: "御島エリカ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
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
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Digimon with the [CS] trait, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「CS」を持つ自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方擁有「CS」特徵的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在拥有“CS”特征的数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer and returning 1 of your Digimon with the [Hudie] trait to the hand, you may play 1 level 3 Digimon card with the [CS] trait from your hand to your empty breeding area without paying the cost.",
                "【自分のターン終了時】このテイマーをレストさせ、特徴に「フーディエ」を持つ自分のデジモン1体を手札に戻すことで、自分の手札から、特徴に「CS」を持つLv.3のデジモンカード1枚を空いている自分の育成エリアにコストを支払わずに登場できる。",
                "【我方回合結束時】使此馴獸師休息，將我方1隻擁有「蝴蝶」特徵的數碼寶貝放回手牌，從我方手牌中，1張擁有「CS」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，然后将我方1只拥有“Hudie”特征的数码宝贝放回到手牌中，并可以从我方的手牌中，不支付费用将1张拥有“CS”特征的Lv.3数码宝贝卡牌登场到我方空闲的养成区中。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_STAGES,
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                // "While this Digimon is [Hudiemon], [Eater Legion] or [Eater EDEN]" — the carrier's
                // top name (alias-aware).
                pctx.this_card().is_some_and(|d| {
                    d.matches_name(&query::PRINTED_1)
                        || d.matches_name(&query::PRINTED_2)
                        || d.matches_name(&query::PRINTED_3)
                })
            },
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUDIE: CardDef = CardDef {
        number: "T-HUD",
        name: "Hudmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    // A [Hudie] Digimon that is ALSO a level-3 [CS] card — returning it to hand makes it the target.
    static HUDIE_CS3: CardDef = CardDef {
        number: "T-HUDCS3",
        name: "Hudcs3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // The breeding-play target — its [On Play] Draw 1 is the Q5357 canary (must NOT fire).
    static CS3: CardDef = CardDef {
        number: "T-CS3",
        name: "CS3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HUDIEMON: CardDef = CardDef {
        number: "T-HUDIEMON",
        name: "フーディエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    static OTHERTOP: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn eot_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 40;
        g
    }

    fn drive_eot(e: &mut Engine) {
        drive_eot_with_play(e, true);
    }

    fn drive_eot_with_play(e: &mut Engine, accept: bool) {
        let mut saw_benefit = false;
        let mut r = e.act(Action::AdvancePhase); // Main → end of turn fires [End of Your Turn]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.label.as_ref(),
                        Some(BREED_PICK.text())
                    );
                    assert_eq!((min, max), (0, 1));
                    saw_benefit = true;
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .suspended
                    );
                    assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 2));
                    e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_benefit);
    }

    // [End of Your Turn]: suspend Erika + return the [Hudie] → the level-3 [CS] lands in the
    // EMPTY breeding area, and Q5357: its [On Play] canary does NOT fire.
    #[test]
    fn end_of_turn_plays_to_breeding_without_on_play() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &HUDIE, &CS3, &FILLER]);
            let mut g = eot_game();
            g.players[0].battle.push(inst(1, &["BT23-084"]));
            g.players[0].battle.push(inst(2, &["T-HUD"]));
            g.players[0].hand = vec!["T-CS3".into()];
            g.players[0].deck = vec!["T-FILL".into(); 2];
            g.players[1].deck = vec!["T-FILL".into(); 3]; // the next turn's draw
            let mut e = Engine::new(g, &reg);
            drive_eot_with_play(&mut e, accept);
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .is_some_and(|i| i.suspended),
                "Erika suspended (cost part 1)"
            );
            assert!(
                c.players[0].hand.iter().any(|x| x == "T-HUD"),
                "the [Hudie] returned to hand"
            );
            if accept {
                assert!(
                    c.players[0]
                        .breeding
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some("T-CS3")),
                    "the level-3 [CS] was played into the breeding area"
                );
            } else {
                assert!(c.players[0].breeding.is_empty());
                assert!(c.players[0].hand.iter().any(|x| x == "T-CS3"));
            }
            // Q5357: the breeding play triggers NO [On Play] — the canary never drew from p0's deck.
            assert_eq!(
                c.players[0].deck.len(),
                2,
                "Q5357: no [On Play] draw on a breeding-area play"
            );
        }
    }

    // Q3663: with NO level-3 [CS] card in hand, the [Hudie] the cost returns is itself one — the gate
    // must be offered, and that card is then the breeding target.
    #[test]
    fn returned_hudie_is_itself_the_breeding_target() {
        let reg = Registry::new(vec![&CARD, &HUDIE_CS3, &FILLER]);
        let mut g = eot_game();
        g.players[0].battle.push(inst(1, &["BT23-084"]));
        g.players[0].battle.push(inst(2, &["T-HUDCS3"]));
        g.players[0].hand = vec![]; // nothing to play from hand yet
        g.players[1].deck = vec!["T-FILL".into(); 3]; // the next turn's draw
        let mut e = Engine::new(g, &reg);
        drive_eot(&mut e);
        let c = e.committed();
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HUDCS3")),
            "the returned [Hudie] was played into the breeding area"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-HUDCS3"),
            "it left the hand again"
        );
    }

    // §15-7-4/-5 (ruling 99): an OCCUPIED breeding area and no level-3 [CS] card in hand are the
    // benefit's business — the gate is still offered, and answering yes really pays both halves.
    #[test]
    fn the_cost_gate_is_offered_with_an_occupied_breeding_area() {
        let reg = Registry::new(vec![&CARD, &HUDIE, &CS3, &FILLER]);
        let mut g = eot_game();
        g.players[0].battle.push(inst(1, &["BT23-084"]));
        g.players[0].battle.push(inst(2, &["T-HUD"]));
        g.players[0].breeding.push(inst(5, &["T-FILL"]));
        // A level-3 [CS] card IS in hand: only the occupied breeding area stops the play.
        g.players[0].hand = vec!["T-FILL".into(), "T-CS3".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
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
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { options, .. } => panic!(
                    "the breeding play cannot happen, so nothing may be asked about it: {options:?}"
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with no landing spot");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CS3"),
            "the level-3 [CS] card stayed in hand — it was never asked for"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend half of the cost was paid"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HUD"),
            "the [Hudie] half of the cost was paid (it is in the hand)"
        );
        assert_eq!(
            c.players[0].breeding.len(),
            1,
            "nothing was played into the occupied breeding area"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // The N7 opponent-scoped Return immunity on the [Hudie] does NOT block your OWN cost return.
    #[test]
    fn return_immunity_does_not_block_own_cost_return() {
        let reg = Registry::new(vec![&CARD, &HUDIE, &CS3, &FILLER]);
        let mut g = eot_game();
        g.players[0].battle.push(inst(1, &["BT23-084"]));
        let mut hudie = inst(2, &["T-HUD"]);
        hudie.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[0].battle.push(hudie);
        g.players[0].hand = vec!["T-CS3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        drive_eot(&mut e);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HUD"),
            "the scoped immunity never gates the owner's own cost return"
        );
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CS3")),
            "the breeding play still resolved"
        );
    }

    // Inherited [Your Turn]: the carrier gains ＜Alliance＞ only while named
    // Hudiemon/Eater Legion/Eater EDEN, and only on your turn.
    #[test]
    fn inherited_alliance_gated_on_host_name_and_turn() {
        let reg = Registry::new(vec![&CARD, &HUDIEMON, &OTHERTOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(2, &["BT23-084", "T-HUDIEMON"]));
        g.players[0].battle.push(inst(3, &["BT23-084", "T-OTHER"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "[Hudiemon] carrier gains ＜Alliance＞ on your turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Alliance),
            "an other-named carrier gains nothing"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "[Your Turn] only — no grant on the opponent's turn"
        );
    }

    // [Start of Your Main Phase]: a [CS] Digimon → +1 memory (the [CS] here is the tamer's own
    // trait on a DIGIMON — a Tamer alone does not satisfy "a Digimon with the [CS] trait").
    #[test]
    fn start_of_main_needs_cs_digimon() {
        let reg = Registry::new(vec![&CARD, &CS3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-084"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "a Tamer alone is not a [CS] Digimon"
        );
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-084"]));
        g.players[0].battle.push(inst(2, &["T-CS3"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "a [CS] Digimon → +1");
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &HUDIE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-HUD"]));
        g.players[0].security = vec!["BT23-084".into()];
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-084")),
            "Erika Mishima played from security for free"
        );
    }
}
