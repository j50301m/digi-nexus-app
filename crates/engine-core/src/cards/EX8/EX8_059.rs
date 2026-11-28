//! EX8-059 Devimon（デビモン） — Digimon / Purple / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Fallen Angel]/[NSo].
//! Digivolve: Purple Lv.3: Cost 2.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSo] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, give 1 of your opponent's Digimon
//!     "[On Deletion] Trash 1 card in your hand." until the end of their turn.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! [Security] (none)
//!
//! - digivolve: printed Purple Lv.3 cost-2 line PLUS the trait line "Lv.3 w/[NSo] trait: Cost 2"
//!   (trait-scoped, no colour gate — the SDC `traits` slot).
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (one body): §15-7 "By trashing 1 card in your
//!   hand" is the COST — a labeled gate (§15-7-4) offered whenever the hand is non-empty; §15-7-5
//!   leaves the recipient to the continuation → grant 1 OPPONENT Digimon the `ActiveAt::Granted` "[On Deletion] Trash 1 card
//!   in your hand" body (effect_idx 2) until the end of the opponent's turn
//!   (`until_their_turn_end`, EX6-048 idiom). A labeled hand-trash pick then a labeled target pick.
//! - effect[2] the GRANTED body (`ActiveAt::Granted`, `When::OnDeletion`): when the host (the opponent
//!   Digimon carrying the grant) is deleted, ITS OWNER trashes 1 card in their hand. A granted
//!   `[On Deletion]` fires with `controller = the recipient's owner` (triggers.rs M7), so
//!   `ctx.controller` IS that owner and "your hand" reads their hand — the owner CHOOSES which card
//!   (§4-16). Empty hand ⇒ no-op. `ActiveAt::Granted` keeps it out of the printed sweeps.
//! - inherited `[When Attacking][Once Per Turn]`: ＜Draw 1＞ and trash 1 card in your hand
//!   (`common::draw_one_then_trash_one`, which carries its own prompt).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_059::GRANT_GATE;
use crate::decision::prompt::catalog::ex8_059::GRANT_TARGET_PICK;
use crate::decision::prompt::catalog::ex8_059::GRANTED_TRASH_PICK;
use crate::decision::prompt::catalog::ex8_059::TRASH_COST_PICK;

/// `[On Play]`/`[When Digivolving]`: by trashing 1 hand card, grant 1 opponent Digimon the
/// "[On Deletion] Trash 1 card in your hand" body until the opponent's turn ends.
const ON_PLAY_WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GRANT_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: the recipient is chosen only once the hand card was really trashed (the
            // cost's own pick — which card pays — stays ahead of the payment).
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![target],
                source: "EX8-059".to_string(),
                effect_idx: 2, // the granted [On Deletion] Trash-1-hand body below
                expires: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// GRANTED body (`ActiveAt::Granted`, `When::OnDeletion`): when the host is deleted, its OWNER trashes
/// 1 card from their hand. `ctx.controller` is the recipient's owner (triggers.rs M7 grant fire).
fn granted_trash_one_hand(ctx: &Ctx) -> RunResult {
    let owner = ctx.controller;
    let hand_len = ctx.game.own_hand().len();
    if hand_len == 0 {
        return Ok(Outcome::Nothing);
    }
    // The owner chooses which of their own hand cards to trash (§4-16).
    let picked =
        ctx.pick_cards_for_prompt(owner, owner, CardZone::Hand, 1, 1, &GRANTED_TRASH_PICK)?;
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: owner,
        indices: picked,
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: ＜Draw 1＞ and trash 1 card in your hand.
fn inherited_draw_trash(ctx: &Ctx) -> RunResult {
    common::draw_one_then_trash_one(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX8-059",
    name: "デビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[NSo] trait: Cost 2 (trait-scoped, no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL, crate::TypeTrait::NSO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターンに1回]≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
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
                "[On Play] [When Digivolving] By trashing 1 card in your hand, give 1 of your opponent's Digimon \"[On Deletion] Trash 1 card in your hand.\" until the end of their turn.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、相手のターン終了まで、相手のデジモン1体に「【消滅時】自分の手札1枚を破棄する。」の効果を与える。",
                "【登場時】【進化時】廢除我方手牌1張，在對方回合結束前，造成對方1隻數碼寶貝「【消滅時】廢除我方手牌1張。」的效果。",
                "【登场时】【进化时】可丢弃我方的1张手牌，直到对方的回合结束为止，给与对方1只数码宝贝“【消灭时】丢弃我方的1张手牌。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Trash 1 card in your hand.",
                "【消滅時】自分の手札1枚を破棄する。",
                "【消滅時】廢除我方手牌1張。",
                "【消灭时】丢弃我方的1张手牌。",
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
                stages: &ON_PLAY_WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIGIVOLVING_STAGES,
            },
        ),
        // effect_idx 2 = the GRANTED [On Deletion] Trash-1-hand body (ActiveAt::Granted keeps it out of
        // the printed sweeps; it fires only once installed onto an opponent Digimon, for that owner).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_trash_one_hand(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_draw_trash(ctx),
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 [Main] deleter that deletes iid 20 (the granted opponent Digimon) — lets the whole
    // grant→delete→granted-body chain run within p0's single turn (no turn-pass action needed).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: by trashing a hand card, grant the opponent Digimon the [On Deletion] body — then
    // (same turn) p0 deletes that Digimon → the granted body fires → the OPPONENT (its owner) trashes
    // 1 of their hand cards. Driven through the real engine; revert-sensitive (grant + granted body).
    #[test]
    fn grants_on_deletion_trash_then_opponent_trashes_on_delete() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn throughout
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX8-059".into(), "T-FILL".into()]; // Devimon + a card to pay the cost
        g.players[0].battle.push(inst(30, &["T-DEL"])); // p0's deleter (will delete iid 20)
        g.players[1].battle.push(inst(20, &["T-OPP"])); // the grant target
        g.players[1].hand = vec!["T-FILL".into()]; // the opponent's hand — trashed by the granted body
        let mut e = Engine::new(g, &reg);
        // (1) p0 plays Devimon → pay the cost (trash T-FILL), pick the opponent target (iid 20).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().players[1].hand.len(),
            1,
            "opponent hand intact after the grant"
        );
        // (2) p0 deletes iid 20 → the granted [On Deletion] fires → the OPPONENT trashes 1 hand card.
        let mut r = e.act(Action::ActivateMain { iid: 30 });
        guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the granted opp Digimon was deleted"
        );
        assert_eq!(
            c.players[1].hand.len(),
            0,
            "the granted [On Deletion] made the opponent (owner) trash 1 hand card"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same grant body on the other
    // trigger. The base is a plain Purple Lv.3 (no [NSo]) so only the printed line matches.
    #[test]
    fn when_digivolving_grants_on_deletion_body() {
        static P3: CardDef = CardDef {
            number: "T-P3",
            name: "Purplethreemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER, &P3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["EX8-059".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the §15-7 hand-trash cost
                Answer::Iids(vec![20]), // the opponent Digimon to receive the grant
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i
                    .installed()
                    .iter()
                    .any(|g| g.source == "EX8-059" && g.effect_idx == 2)),
            "the granted [On Deletion] body was installed on the opponent's Digimon"
        );
        assert_eq!(c.memory, 5 - 2, "the printed Purple Lv.3 line cost 2");
    }

    // §15-7-5: an empty opponent board does not hide the gate — the hand-trash cost is payable, so
    // the offer stands and accepting it really trashes the hand card.
    #[test]
    fn the_gate_is_offered_with_no_grant_recipient() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX8-059".into(), "T-FILL".into()];
        // The opponent controls nothing — no Digimon to receive the grant.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&GRANT_GATE)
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
                        == Some(&GRANT_GATE)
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is offered with no grant recipient");
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the cost really was paid"
        );
    }

    // Box coverage: effect[3], the inherited `[When Attacking][OPT]` ＜Draw 1＞ + trash 1.
    #[test]
    fn inherited_when_attacking_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-059", "T-OPP"])); // buried → inherited box live
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0])], // which hand card to trash
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 1＞ took a deck card");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "drew 1 and trashed 1 — the hand size is unchanged"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the trashed card reached the trash"
        );
    }

    // Granted body directly: on the host's deletion, the host's OWNER trashes 1 hand card.
    #[test]
    fn granted_body_trashes_owner_hand() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[1].hand = vec!["T-FILL".into()];
        let answers = [Answer::Indices(vec![0])];
        // controller = p1 (the recipient's owner, as triggers.rs M7 sets for a granted [On Deletion]).
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX8-059".into()),
            1,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    owner: 1,
                    iid: 20,
                    top: "T-OPP".into(),
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        match granted_trash_one_hand(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::TrashFromHand { player: 1, indices } if indices == &vec![0]
                )),
                "the owner (p1) trashes 1 hand card, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }
}
