//! BT19-097 Bonds of True Love（真愛の絆） — Option / Purple / play cost 3.
//! [Effect]
//!   When this card is trashed from the deck, you may place it in the battle area.
//!   [Main] Trash the top 2 cards of your deck. Then, place this card in the battle area.
//!   [Start of Your Turn] If you don't have a Digimon, ＜Delay＞.
//!   ・You may play 1 [Impmon] from your trash without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q6244 — the "when this card is trashed from the deck" effect fires ONLY when this card is
//!   DIRECTLY trashed from the deck (mill), never when it is revealed / searched / looked at.

use crate::card_query::catalog::bt19_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_097::DELAY_GATE;
use crate::decision::prompt::catalog::bt19_097::IMPMON_PICK;
use crate::decision::prompt::catalog::bt19_097::PLACE_FROM_DECK_GATE;

/// `When::WhenTrashedFromDeck` self-in-deck: optionally place THIS just-milled copy from the trash
/// into the battle area.
fn on_deck_trashed(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&PLACE_FROM_DECK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    // Use the original source; another same-number copy cannot replace it.
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceOptionFromTrashInBattle {
        player: ctx.controller,
        index: idx,
    }]))
}

/// On-use `[Main]`: trash the top 2 deck cards, then keep this Option in the battle area.
/// The JA text is "デッキの上から2枚破棄する。その後、…置く" — no "〜することで", so the mill
/// is not a §15-7 cost: a deck too short to give 2 cards does not withhold the placement
/// (ruling 61 — a "その後" rider is processed even when the step before it fell short).
fn main_mill_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck {
            player: ctx.controller,
            n: 2,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// `(trash index, card)` for every [Impmon] card in the controller's trash.
fn impmon_trash_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_IMPMON.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Start of Your Turn]` on the placed Option: if you have no Digimon, the ＜Delay＞ may trash this
/// card to play 1 [Impmon] from your trash for free.
const START_OF_TURN_DELAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // "If you don't have a Digimon" — no battle-area Digimon of the controller (§3-4-7: breeding-area
        // eggs are not field Digimon and don't count).
        if controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |_| true) {
            return false;
        }
        // §16-17 ＜Delay＞: can't activate the turn the card entered the battle area (fail-closed if the
        // instance can't be found). A start-of-turn trigger can never fire the placing turn, so this is a
        // belt-and-braces guard.
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // ＜Delay＞ is optional. §15-7-5: the [Impmon] to play is the BENEFIT's candidate — an empty trash
        // does not withhold the gate; the §16-17 cost (trashing this card) is always payable.

        // §16-17: trash this card (the activation cost) first, then the free play.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the candidates are read, and chosen, on the trash the cost left.
            let cands = impmon_trash_slots(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &IMPMON_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: ctx.controller,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-097",
    name: "真愛の絆",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash the top 2 cards of your deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から2枚破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面廢除2張卡片。之後，將這張卡片放置在戰鬥區。",
                "【主要】丢弃我方卡组最上方的2张卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you don't have a Digimon, ＜Delay＞.・ You may play 1 [Impmon] from your trash without paying the cost.",
                "【自分のターン開始時】自分のデジモンがいないなら、≪ディレイ≫。・自分のトラッシュから、「インプモン」1枚をコストを支払わずに登場できる。",
                "【我方回合開始時】若場上不存在我方的數碼寶貝，《延遲》。・從我方廢卡區中，1張「小妖獸」不需耗費消耗值即可登場。",
                "【我方的回合开始时】若我方的场上不存在数码宝贝，则《延迟》。\n·可以从我方的废弃区中，不支付费用登场1张“小妖兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the deck, you may place it in the battle area.",
                "このカードがデッキから破棄されたとき、このカードをバトルエリアに置ける。",
                "這張卡片從卡組中被廢除時，可將這張卡片放置在戰鬥區。",
                "当此卡牌从卡组中被丢弃时，可以将此卡牌置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deck_trashed(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_mill_then_place(ctx),
        }),
        Effect::staged(
            When::StartOf(Phase::Unsuspend),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_TURN_DELAY_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static IMPMON: CardDef = CardDef {
        number: "T-IMP",
        name: "インプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DIGI: CardDef = CardDef {
        number: "T-DIGI",
        name: "Digimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A trash-miller for the [On Deck Trashed] path.
    fn mill_one(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashTopDeck {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static MILLER: CardDef = CardDef {
        number: "T-MILL",
        name: "Miller",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_use_mills_two_and_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &IMPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-IMP"])); // purple field for §4-22 colour req
        g.players[0].hand = vec!["BT19-097".into()];
        g.players[0].deck = vec!["T-IMP".into(), "T-IMP".into(), "T-IMP".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // 2 cards milled.
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-IMP").count(),
            2
        );
        // The Option is in the battle area, not the trash.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-097"))
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT19-097"));
    }

    // The mill is not a cost: a deck with fewer than 2 cards mills what it has and the Option is
    // STILL placed in the battle area (JA "その後" with no "〜することで"; ruling 61).
    #[test]
    fn a_short_deck_still_places_this_card_in_the_battle_area() {
        let reg = Registry::new(vec![&CARD, &IMPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-IMP"])); // purple field for §4-22 colour req
        g.players[0].hand = vec!["BT19-097".into()];
        g.players[0].deck = vec!["T-IMP".into()]; // only 1 card — the "trash 2" falls short
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].deck.is_empty(), "the deck gave what it had");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-097")),
            "the placement is not withheld by the short mill"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-097"),
            "so the Option never reaches the §9-1-5 trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "nothing here is a processing condition"
        );
    }

    #[test]
    fn milled_may_place_in_battle_from_trash() {
        let reg = Registry::new(vec![&CARD, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(2, &["T-MILL"]));
        g.players[0].deck = vec!["BT19-097".into()]; // top → milled
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-097"))
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "BT19-097"));
    }

    #[test]
    fn start_of_turn_delay_plays_impmon_when_no_digimon() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &IMPMON]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Unsuspend; // start-of-turn window
            g.turn_count = 3;
            g.memory = 0;
            // The Option sits in the battle area from a PRIOR turn (entered_turn 1 < 3).
            let mut opt = stack_of(1, &["BT19-097"]).with_effect_placement();
            opt.entered_turn = 1;
            g.players[0].battle.push(opt);
            g.players[0].trash = vec!["T-IMP".into()];
            g.next_iid = 50;
            let mut e = Engine::new(g, &reg);
            // [Start of Your Turn] fires at the start of Unsuspend → drive it via AdvancePhase
            // (Action::Pass only moves memory; it never emits the StartOf trigger).
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    // The single [Impmon] pick is NOT auto-forced (min == len == 1 still prompts).
                    DecisionKind::ChooseCards { min, .. } => {
                        assert_eq!(min, 0, "the paid benefit remains optional");
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    // Default picker: default queue order (ask each gate).
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)), // yes to the ＜Delay＞ gate
                };
            }
            let c = e.committed();
            // The Option was trashed (＜Delay＞ cost) and the Impmon played from the trash.
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "Option trashed for the ＜Delay＞"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-IMP")),
                accept,
                "[Impmon] played from the trash for free"
            );

            assert_eq!(c.players[0].trash.iter().any(|c| c == "T-IMP"), !accept);
        }
    }

    // §15-7-5: no [Impmon] in the trash is the benefit being empty — the ＜Delay＞ gate is still
    // offered, the Option is really trashed, and no "processing condition unmet" is reported.
    #[test]
    fn the_delay_gate_is_offered_with_no_impmon_in_the_trash() {
        let reg = Registry::new(vec![&CARD, &IMPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        let mut opt = stack_of(1, &["BT19-097"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        // An empty trash — nothing to play.
        g.next_iid = 50;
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
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate was still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid (the Option was trashed)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    #[test]
    fn start_of_turn_delay_skipped_when_you_have_a_digimon() {
        // REVERT-PROOF: the "if you don't have a Digimon" gate — a field Digimon blocks the ＜Delay＞.
        let reg = Registry::new(vec![&CARD, &IMPMON, &DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        let mut opt = stack_of(1, &["BT19-097"]).with_effect_placement();
        opt.entered_turn = 1;
        g.players[0].battle.push(opt);
        g.players[0].battle.push(stack_of(2, &["T-DIGI"])); // a Digimon on the field
        g.players[0].trash = vec!["T-IMP".into()];
        g.next_iid = 50;
        let mut e = Engine::new(g, &reg);
        // [Start of Your Turn] fires at the start of Unsuspend → drive it via AdvancePhase
        // (Action::Pass only moves memory; it never emits the StartOf trigger).
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // The ＜Delay＞ never offered: the Option stays, no Impmon played.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Option stays (no ＜Delay＞)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-IMP"),
            "Impmon still in the trash"
        );
    }

    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &IMPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-IMP"]));
        g.next_iid = 100;
        g.players[1].security = vec!["BT19-097".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-097"))
        );
        assert!(!c.players[1].trash.iter().any(|x| x == "BT19-097"));
    }
}
