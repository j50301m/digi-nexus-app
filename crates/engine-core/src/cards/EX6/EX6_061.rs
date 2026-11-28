//! EX6-061 Leviamon（リヴァイアモン） — Purple/Blue Digimon, Lv.6, DP 13000, play cost 13, Mega, Virus,
//!   [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Purple/Blue Lv.5: Cost 5.
//! [Effect]
//!   [All Turns] [Once Per Turn] When an opponent's Digimon or one of your [Seven Great Demon
//!     Lords] trait Digimon is played, by trashing 1 card in your hand, return the bottom 3
//!     digivolution cards of 1 of your opponent's Digimon to the bottom of the deck. Then, if they
//!     have as many or fewer total Digimon and Tamers as you, delete 1 of their Digimon with no
//!     digivolution cards.
//!   [All Turns] When this Digimon would leave the battle area other than by battle, place 1 [Seven
//!     Great Demon Lords] trait card from your trash as the bottom digivolution card of your [Gate
//!     of Deadly Sins] in the breeding area.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3803 (the 1st [All Turns] effect DOES trigger when THIS card itself is played — a
//!   [Seven Great Demon Lords] Digimon of yours); Q3804 ("other than by battle" glossary); Q3805
//!   (can't place THIS Digimon itself under the Gate — it isn't in the trash yet).
//!
//! Boxes (whole-card ownership):
//!
//! References: §15-7, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_061::DELETE_PICK;
use crate::decision::prompt::catalog::ex6_061::RETURN_TARGET_PICK;
use crate::decision::prompt::catalog::ex6_061::TRASH_GATE;
use crate::decision::prompt::catalog::ex6_061::TRASH_HAND_PICK;

/// The opponent's / your total field Digimon + Tamers (BT15-081 idiom). A pure board read.
fn total_digimon_and_tamers(ctx: &Ctx, player: Pid) -> usize {
    ctx.game
        .battle(player)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .count()
}

/// `[All Turns][OPT]` `When::WhenPlayed`: opponent Digimon OR your [Seven Great Demon Lords] Digimon
/// (incl. self, Q3803) is played → by trashing 1 hand card, return the bottom 3 dv cards of 1
/// opponent Digimon to the deck bottom; then if they have ≤ your total Digimon+Tamers, delete 1
/// opponent Digimon with no digivolution cards.
fn on_qualifying_play_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        let me = ctx.controller;
        let opp = 1 - me;
        // Trigger scope: an OPPONENT's Digimon, OR one of YOUR [Seven Great Demon Lords] Digimon (the
        // played instance's effective name/traits — instance-aware; Q3803 includes THIS card's own play).
        let qualifies = if *player == opp {
            true
        } else if *player == me {
            top_card_def(ctx.game, ctx.registry, iid.clone())
                .is_some_and(|d| crate::card_query::catalog::ex6_061::TRAIT_EXACT_1.matches(&d))
        } else {
            false
        };
        if !qualifies {
            return false;
        }
        true
    })
}

const ON_QUALIFYING_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_HAND_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let me = ctx.controller;
            let opp = 1 - me;

            // Return the BOTTOM 3 digivolution cards of 1 opponent Digimon to the deck bottom.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RETURN_TARGET_PICK)?
            else {
                // No target chosen → the "then" still resolves (there is no opponent Digimon, so
                // its pick is empty either way).
                return then_delete_bare(ctx, me, opp);
            };
            // The bottom-3 under-card indices: digivolution cards are stack[0..top]; the BOTTOM is
            // index 0.
            let bottom3: Vec<usize> = crate::find_instance(ctx.game, &target)
                .and_then(|(pl, ix)| ctx.game.battle(pl).nth(ix))
                .map(|inst| (0..inst.digivolution_len().min(3)).collect())
                .unwrap_or_default();
            if bottom3.is_empty() {
                return then_delete_bare(ctx, me, opp);
            }
            // "Then, if they have as many or fewer total Digimon and Tamers as you, delete 1 of
            // their Digimon with no digivolution cards." — the count gate and the "no digivolution
            // cards" read both look at the board AFTER the return (a Digimon this effect just
            // stripped to 0 is a candidate).
            Ok(Outcome::then_sequence(
                vec![Op::ReturnDigivolutionCardsToDeckBottom {
                    order: PlacementOrder::Choose,
                    host: target,
                    cards: UnderCardSet::Bottom(3),
                }],
                move |ctx, _applied| then_delete_bare(ctx, me, opp),
            ))
        }),
    }),
};

/// Step 2 of `on_qualifying_play`: if the opponent has as many or fewer total Digimon + Tamers as
/// you, delete 1 of their Digimon with no digivolution cards — both read on the current board.
fn then_delete_bare(ctx: &Ctx, me: Pid, opp: Pid) -> RunResult {
    if total_digimon_and_tamers(ctx, opp) > total_digimon_and_tamers(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_digivolution_cards(0),
            false,
            &DELETE_PICK,
        )? {
            Some(victim) => Outcome::Sequence(vec![Op::Delete { iid: victim }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX6-061",
    name: "リヴァイアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    // Printed "Purple/Blue Lv.5 cost 5" = §4-24 colour OR → two single-colour lines (a source that is
    // purple OR blue qualifies). `DigivolveReq.colors` is AND-all, so `&[Purple,Blue]` would wrongly
    // require BOTH colours.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an opponent's Digimon or one of your [Seven Great Demon Lords] trait Digimon is played, by trashing 1 card in your hand, return the bottom 3 digivolution cards of 1 of your opponent's Digimon to the bottom of the deck. Then, if they have as many or fewer total Digimon and Tamers as you, delete 1 of their Digimon with no digivolution cards.",
                "【お互いのターン】[ターンに1回]相手のデジモンか特徴に「七大魔王」を持つ自分のデジモンが登場したとき、自分の手札を1枚破棄することで、相手のデジモン1体の進化元を下から3枚デッキの下に戻す。その後、相手のデジモンとテイマーの合計体数が自分のデジモンとテイマーの合計体数以下なら、進化元を持たない相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］對方數碼寶貝或我方擁有「七大魔王」特徵的數碼寶貝登場時，廢除我方手牌1張，並將3張對方1隻數碼寶貝進化元下面的卡片放回卡組下面。之後，若對方場上數碼寶貝和馴獸師合計的數量少於等於我方場上數碼寶貝和馴獸師合計的數量，消滅對方1隻未持有進化元的數碼寶貝。",
                "【双方的回合】[每回合1次]当对方数码宝贝或我方拥有“七大魔王”特征的数码宝贝登场时，可丢弃我方的1张手牌，并将对方1只数码宝贝最下方的3张进化源放回到其卡组最下方。此后，若对方数码宝贝和驯兽师的合计数量不多于我方数码宝贝和驯兽师的合计数量，则消灭对方1只没有进化源的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by battle, place 1 [Seven Great Demon Lords] trait card from your trash as the bottom digivolution card of your [Gate of Deadly Sins] in the breeding area.",
                "【お互いのターン】このデジモンがバトル以外でバトルエリアを離れるとき、自分のトラッシュから、特徴に「七大魔王」を持つカード1枚を育成エリアの自分の「大罪の門」の進化元の下に置く。",
                "【雙方回合】此數碼寶貝因對戰以外的原因離開戰鬥區時，從我方廢卡區中，將1張擁有「七大魔王」特徵的卡片放置在我方育成區「大罪之門」的進化元下面。",
                "【双方的回合】当此数码宝贝因战斗以外的方式将要离开战斗区时，从我方的废弃区中，将1张拥有“七大魔王”特征的卡牌置于我方养成区中“大罪之门”的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_qualifying_play_trigger)),
                stages: &ON_QUALIFYING_PLAY_STAGES,
            },
        ),
        // [All Turns] would-leave (not by battle) → place SGDL under [Gate of Deadly Sins] (shared).
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    demon_lord_leave_to_gate(
                        ctx,
                        &crate::card_query::catalog::ex6_061::NAME_EXACT_1,
                        &crate::card_query::catalog::ex6_061::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // Another of YOUR [Seven Great Demon Lords] Digimon (a play trigger source).
    static SGDL: CardDef = CardDef {
        number: "T-SGDL",
        name: "Demonlordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GATE: CardDef = CardDef {
        number: "T-GATE",
        name: "大罪の門",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 13;
        g.next_iid = 60;
        g
    }

    #[test]
    fn leviamon_returns_legal_evolution_line_to_both_decks_before_then() {
        let reg = Registry::new(vec![
            &CARD,
            &JUNK,
            &SGDL,
            crate::cards::card("ST1-01").unwrap(),
            crate::cards::card("ST1-02").unwrap(),
            crate::cards::card("ST1-07").unwrap(),
            crate::cards::card("ST1-09").unwrap(),
        ]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &[CARD.number]));
        g.players[0].hand = vec![SGDL.number.into(), JUNK.number.into()];
        g.players[0].deck = vec![JUNK.number.into(); 5];
        g.players[1].deck = vec![JUNK.number.into(); 5];
        // A legal red egg -> level 3 -> level 4 -> level 5 chain.
        let line = ["ST1-01", "ST1-02", "ST1-07", "ST1-09"];
        g.players[1].battle.push(inst(10, &line));
        g.players[1].battle.push(inst(11, &["ST1-02"]));
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut ordered = false;
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![if ordered && options.contains(&11) {
                        11
                    } else {
                        10
                    }]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::OrderCards { options, .. } => {
                    assert_eq!(options, vec!["ST1-02", "ST1-07"]);
                    assert_eq!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .stack(),
                        line
                    );
                    assert!(
                        e.game().players[1].egg_deck.is_empty(),
                        "egg stays until the normal-card order is decided"
                    );
                    ordered = true;
                    e.answer_choice(Answer::Indices(vec![1, 0]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(ordered);
        assert_ne!(result, StepResult::AwaitDecision);
        let side = &e.game().players[1];
        assert_eq!(side.egg_deck, ["ST1-01"]);
        assert_eq!(side.deck[..2], ["ST1-02", "ST1-07"]);
        assert!(!side.deck.iter().any(|c| c == "ST1-01"));
        assert_eq!(
            side.battle.iter().find(|i| i.iid == 10).unwrap().stack(),
            vec!["ST1-09"]
        );
    }

    // [All Turns][OPT]: playing YOUR [Seven Great Demon Lords] Digimon triggers Leviamon → trash 1
    // hand card, return the bottom 3 dv cards of an opponent Digimon, then (opp ≤ you) delete an
    // opponent Digimon with no dv cards.
    #[test]
    fn play_sgdl_triggers_return_and_delete() {
        let reg = Registry::new(vec![&CARD, &BASE, &SGDL, &JUNK, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-061"])); // Leviamon watching
        g.players[0].hand = vec!["T-SGDL".into(), "T-JUNK".into()]; // play the SGDL; trash the junk
        g.players[0].deck = vec!["T-JUNK".into(); 5];
        // An opponent Digimon with 4 under-cards (bottom 3 returned → 1 under-card left) and a
        // second opponent Digimon with NO under-cards (the delete target). opp total 2 ≤ you 2.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP", "T-OPP", "T-OPP", "T-OPP", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"])); // no dv cards → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    // First pick: the return target (iid 10). Second pick: the no-dv delete (iid 11).
                    if options.contains(&10) && options.contains(&11) {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![10]),
                        )
                    } else {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![11]),
                        )
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "the SGDL was played and the junk trashed (cost)"
        );
        let stripped = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 alive");
        assert_eq!(
            stripped.stack().len(),
            2,
            "the bottom 3 dv cards were returned (5 → 2)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the no-dv Digimon was deleted"
        );
    }

    // §15-7-5: an empty opponent board does not hide the gate — the hand-trash cost is payable, so
    // the offer stands, and accepting really trashes the card with nothing to strip or delete.
    #[test]
    fn the_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE, &SGDL, &JUNK, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-061"])); // Leviamon watching
        g.players[0].hand = vec!["T-SGDL".into(), "T-JUNK".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 5];
        // The opponent controls nothing.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate is offered with no opponent Digimon");
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-JUNK".to_string()),
            "the cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the benefit had no target"
        );
    }

    // §B-3a: the opponent's ONLY Digimon has exactly 3 digivolution cards. Returning its
    // bottom 3 leaves it with none — and the continuation reads "no digivolution cards" on the
    // POST-return board, so that very Digimon is the delete candidate (and is deleted). Full engine.
    #[test]
    fn digimon_stripped_bare_by_this_effect_is_deleted() {
        let reg = Registry::new(vec![&CARD, &SGDL, &JUNK, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-061"]));
        g.players[0].hand = vec!["T-SGDL".into(), "T-JUNK".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 5];
        // Exactly 3 under-cards: the return empties it. opp total 1 ≤ you 2 (Leviamon + the SGDL).
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP", "T-OPP", "T-OPP", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut picks = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    picks.push(options.clone());
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            picks,
            vec![vec![10], vec![10]],
            "the return target pick, THEN the delete pick offering the just-stripped Digimon"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "stripped to 0 digivolution cards by this effect ⇒ deleted by its \"then\""
        );
        assert_eq!(
            c.players[1].deck.len(),
            3,
            "the 3 returned digivolution cards sit at the deck bottom"
        );
    }

    // Q3803: playing LEVIAMON ITSELF (a [Seven Great Demon Lords] Digimon of yours) triggers its own
    // box. Here the opponent has more field presence than you, so the conditional delete does NOT run.
    #[test]
    fn self_play_triggers_but_delete_gated_on_count() {
        let reg = Registry::new(vec![&CARD, &JUNK, &OPP]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX6-061".into(), "T-JUNK".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 5];
        // Opponent has 2 Digimon (one with dv cards to strip) vs your 1 (Leviamon) → opp > you.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP", "T-OPP", "T-OPP", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // The self-play fired: the junk was trashed and iid 10 stripped (5 → ... 4 under → return 3 → 1 under).
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "self-play triggered — the cost was paid"
        );
        let stripped = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 alive");
        assert_eq!(
            stripped.stack().len(),
            1,
            "the bottom 3 dv cards were returned (4 → 1)"
        );
        // opp (2) > you (1 Leviamon) → the conditional delete did NOT run.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the no-dv Digimon survives (count gate closed)"
        );
    }

    // A [Main] helper that deletes iid 1 — a leave "other than by battle".
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [All Turns] would-leave (effect index 1) END-TO-END: an effect deletion (not a battle) places
    // an SGDL from the trash under the [Gate of Deadly Sins] in the breeding area.
    #[test]
    fn effect_deletion_places_sgdl_under_the_gate() {
        let reg = Registry::new(vec![&CARD, &SGDL, &GATE, &DELETER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-061"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[0].breeding.push(inst(2, &["T-GATE"]));
        g.players[0].trash = vec!["T-SGDL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 9 },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Leviamon left the battle area"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-SGDL".to_string(), "T-GATE".to_string()]),
            "the trash SGDL became the Gate's BOTTOM digivolution card"
        );
    }

    // [All Turns] would-leave (not by battle): an effect bounce places an SGDL under the Gate.
    #[test]
    fn would_leave_places_sgdl_under_gate() {
        let reg = Registry::new(vec![&CARD, &SGDL, &GATE]);
        let answers = [Answer::Indices(vec![0])];
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-061"]));
        g.players[0].breeding.push(inst(2, &["T-GATE"]));
        g.players[0].trash = vec!["T-SGDL".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1), // self_iid = the leaving Leviamon
            Some("EX6-061".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::default(),
            },
            When::WouldLeaveSelf,
            None,
            None,
            None,
            &answers,
            0,
        );
        match demon_lord_leave_to_gate(
            &ctx,
            &crate::card_query::catalog::ex6_061::NAME_EXACT_1,
            &crate::card_query::catalog::ex6_061::TRAIT_EXACT_1,
        )
        .expect("no pause")
        {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|op| matches!(&(op), crate::OpData::PlaceTrashCardsUnder {
                        host: expected_instance_0,
                        below_top: false,
                        ..
                    } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
                "places the SGDL as the bottom digivolution card of the Gate, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Regression (§4-19-1): a returned bottom digivolution card can be an ACE — its
    // ＜Overflow (-4)＞ (charged to the stack's owner, here the opponent) must fire exactly
    // once as it moves from under a card to the deck bottom
    // (`return_digivolution_cards_to_deck_bottom` used to skip the choke entirely).
    // p0-signed: pay 5 (5→0), then the opponent loses 4 → +4; all far from the ±10 clamp.
    #[test]
    fn returned_ace_bottom_dv_card_fires_overflow() {
        let ace = crate::cards::card("BT21-051").expect("BT21-051 registered");
        let reg = Registry::new(vec![&CARD, &BASE, &SGDL, &JUNK, &OPP, ace]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX6-061"])); // Leviamon watching
        g.players[0].hand = vec!["T-SGDL".into(), "T-JUNK".into()]; // play the SGDL; trash the junk
        g.players[0].deck = vec!["T-JUNK".into(); 5];
        // The opponent Digimon's BOTTOM dv card is the ACE (among the bottom 3 returned).
        g.players[1]
            .battle
            .push(inst(10, &["BT21-051", "T-OPP", "T-OPP", "T-OPP", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"])); // no dv cards → the delete target
        g.players[1].deck = vec!["T-JUNK".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    // First pick: the return target (iid 10). Second pick: the no-dv delete (iid 11).
                    if options.contains(&10) && options.contains(&11) {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![10]),
                        )
                    } else {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![11]),
                        )
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(2),
            "the bottom 3 dv cards were returned"
        );
        assert_eq!(
            c.players[1].deck.len(),
            5,
            "3 cards reached the opponent's deck bottom"
        );
        assert_eq!(
            c.memory, 4,
            "pay 5 (5→0) then the opponent's ＜Overflow (-4)＞ once (0→+4)"
        );
        let mem: Vec<i32> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::MemoryChanged { to } => Some(*to),
                _ => None,
            })
            .collect();
        assert_eq!(
            mem,
            vec![0, 4],
            "one pay + exactly ONE Overflow MemoryChanged"
        );
    }
}
