//! BT21-090 The Strongest of Brothers（最強の兄弟） — Option / Red / play cost 3.
//! [Effect]
//!   While you have a Digimon or Tamer with [Gammamon] in its text on the field, you can ignore this
//!     card's color requirements.
//!   [Main] Reveal the top 3 cards of your deck. Add 1 card with [Gammamon] in its text among them to
//!     the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.
//!   [All Turns] When effects place digivolution cards under your Digimon, ＜Delay＞.
//!     ・1 of your Digimon may digivolve into a Digimon card with [Gammamon] in its text in the hand
//!       without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 card with [Gammamon] in its text and a play cost of 4 or less
//!   from your hand or trash without paying the cost. Then, place this card in the battle area.
//! Q&A: Q4604, Q4733.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_090::ADD_PICK;
use crate::decision::prompt::catalog::bt21_090::DELAY_GATE;
use crate::decision::prompt::catalog::bt21_090::SEC_GATE;
use crate::decision::prompt::catalog::bt21_090::SOURCE_PICK;
use crate::decision::prompt::catalog::bt21_090::TARGET_PICK;

fn gammamon_digimon_or_tamer(d: &FieldCard<'_>) -> bool {
    (d.is_digimon() || d.is_tamer())
        && crate::card_query::catalog::bt21_090::TEXT_GAMMAMON.matches(d)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    gammamon_digimon_or_tamer(card)
}

/// "1 card with [Gammamon] in its text and a play cost of 4 or less" — the [Security] play target
/// (eggs have no play cost → excluded by the existence half of `is_play_cost_at_most`, Q843).
fn gammamon_text_le4(d: &impl CardFacts) -> bool {
    crate::card_query::catalog::bt21_090::TEXT_GAMMAMON.matches(d) && d.is_play_cost_at_most(4)
}

/// "a Digimon card with [Gammamon] in its text in the hand" — the ＜Delay＞ digivolve target.
fn gammamon_text_hand_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && crate::card_query::catalog::bt21_090::TEXT_GAMMAMON.matches(d)
}

/// The distinct hand [Gammamon]-text Digimon cards `source` could digivolve into.
fn hand_gammamon_targets(ctx: &Ctx, source: Iid) -> Vec<usize> {
    let slots = ctx
        .blast_digivolve_candidates(&source, CardZone::Hand, &|d| gammamon_text_hand_digimon(&d));
    let mut v: Vec<usize> = Vec::new();
    for (i, _) in ctx.game.own_hand().iter().enumerate() {
        if slots.contains(&i) {
            v.push(i);
        }
    }
    v
}

/// Your field Digimon with at least one such hand target.
fn delay_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| !hand_gammamon_targets(ctx, iid.clone()).is_empty())
        .collect()
}

fn main_reveal_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |candidate| crate::card_query::catalog::bt21_090::TEXT_GAMMAMON.matches(candidate),
                &ADD_PICK,
            )?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

/// `[All Turns]` ＜Delay＞ on `When::AnyUnderPlaced`: when an effect places digivolution cards under
/// one of YOUR Digimon, trash this Option and free-digivolve into a hand [Gammamon]-text Digimon.
const DELAY_FREE_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // "When EFFECTS place digivolution cards under your Digimon" — UNQUALIFIED (not "your effects"), so
        // NO `by`-gate: the N3 sweep only reaches this Option when the placed-under host is on the
        // controller's OWN side (it scans the host owner's board), so an opponent's effect placing under
        // your Digimon triggers this ＜Delay＞ too. [All Turns] → fires on either player's turn.
        if !matches!(ctx.event.clone(), Event::UnderPlaced { .. }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞: can't activate the turn this Option entered the battle area.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // ＜Delay＞ optional (the "may"); §16-17's trash cost is always payable, and §15-7-5 leaves the
        // source/target pool to the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: source and target are chosen on the board the cost left behind (the
            // Option is already in the trash, so no branch below may re-emit that trash op).
            let Some(source) = ctx
                .pick_from_iids_prompt(delay_sources(ctx), 1, 1, &SOURCE_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            let cands: Vec<usize> = hand_gammamon_targets(ctx, source.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(&pos) = ctx
                .pick_from_cards_prompt(
                    cands
                        .iter()
                        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                        .collect(),
                    1,
                    1,
                    &TARGET_PICK,
                )?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(into) = cands.get(pos).cloned() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
                target: source,
                hand_index: into,
                payment: Payment::WithoutPaying,
            }]))
        }),
    }),
};

fn security(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |card| (gammamon_text_le4)(&card),
        &SEC_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-090",
    name: "最強の兄弟",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    use_requirement: Some(use_requirement),
    effect_texts: &[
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with [Gammamon] in its text among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の「ガンマモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張有記載「伽馬獸」的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张记述有“伽马兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 card with [Gammamon] in its text and a play cost of 4 or less from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分の手札/トラッシュから、「ガンマモン」の記述がある登場コスト4以下のカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌/廢卡區中，1張有記載「伽馬獸」登場消耗值4以下的卡片不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张记述有“伽马兽”且登场费用不高于4的卡牌。此后，将此卡牌置于战斗区。",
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
                "[All Turns] When effects place digivolution cards under your Digimon, ＜Delay＞. ・1 of your Digimon may digivolve into a Digimon card with [Gammamon] in its text in the hand without paying the cost.",
                "【お互いのターン】自分のデジモンの進化元が効果で増えたとき、≪ディレイ≫。・自分のデジモン1体を手札の「ガンマモン」の記述があるデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】我方數碼寶貝的進化元因效果而增加時，《延遲》。・我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中有記載「伽馬獸」的數碼寶貝卡。",
                "【双方的回合】当我方数码宝贝的进化源因效果而增加时，《延迟》。\n·可以不支付费用将我方1只数码宝贝进化成手牌中记述有“伽马兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_then_place(ctx),
        }),
        Effect::staged(
            When::AnyUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_FREE_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Gammamon]-name Digimon (top-card gammamon-text → waiver + a source/target).
    static GAMMAMON: CardDef = CardDef {
        number: "T-GAMMA",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A hand [Gammamon]-text Champion whose printed line accepts a Lv.3 [Gammamon] source.
    static BETEL: CardDef = CardDef {
        number: "T-BETEL",
        name: "ベテルガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: waiver on (a [Gammamon] Digimon on field), reveal 3, add the [Gammamon]-text card, place
    // the Option in the battle area.
    #[test]
    fn main_reveals_adds_gammamon_and_places() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &BETEL, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GAMMA"])); // red top-gammamon → waiver + colour anyway
        g.players[0].hand = vec!["BT21-090".into()];
        // reveal top→bottom: BETEL (offset 0), PLAIN (1), PLAIN (2).
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-BETEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BETEL".to_string()),
            "the [Gammamon]-text card was added"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-090")),
            "the Option landed in the battle area"
        );
    }

    // ＜Delay＞: an effect places a digivolution card under your Digimon → trash the Option and free
    // digivolve the source into a hand [Gammamon]-text Digimon.
    #[test]
    fn delay_free_digivolves_on_under_placed() {
        // A card whose [Main] places a trash card under iid 1 (drives When::AnyUnderPlaced by effect).
        static PLACER: CardDef = CardDef {
            number: "T-PLACER",
            name: "Placermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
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
                                host: ctx.game.test_reference(1),
                                indices: vec![0],
                                below_top: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &BETEL, &PLAIN, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GAMMA"])); // the digivolve source (Lv.3 Gammamon)
        g.players[0].battle.push(inst(2, &["T-PLACER"])); // triggers the under-placement
        g.players[0]
            .battle
            .push(inst(3, &["BT21-090"]).with_effect_placement()); // the placed Option (entered a prior turn)
        g.players[0].hand = vec!["T-BETEL".into()]; // the digivolve target
        g.players[0].trash = vec!["T-PLAIN".into()]; // the card to place under
        g.players[0].deck = vec!["T-PLAIN".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the ＜Delay＞ Option was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-BETEL"),
            "the source free-digivolved into the hand [Gammamon]-text Digimon"
        );
    }

    // §15-7-5: with no hand [Gammamon]-text Digimon to digivolve into, the ＜Delay＞ gate is still
    // offered and saying yes really trashes the Option (the §16-17 cost).
    #[test]
    fn the_delay_gate_is_offered_with_no_hand_target() {
        static PLACER: CardDef = CardDef {
            number: "T-PLACER",
            name: "Placermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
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
                                host: ctx.game.test_reference(1),
                                indices: vec![0],
                                below_top: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &BETEL, &PLAIN, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GAMMA"]));
        g.players[0].battle.push(inst(2, &["T-PLACER"]));
        g.players[0]
            .battle
            .push(inst(3, &["BT21-090"]).with_effect_placement());
        g.players[0].hand = vec![]; // no [Gammamon]-text Digimon to digivolve into
        g.players[0].trash = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("decision").clone();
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the ＜Delay＞ cost was really paid (the Option was trashed)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-GAMMA"),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: play a [Gammamon]-text ≤4-cost card from hand free, then place this Option.
    #[test]
    fn security_plays_gammamon_text_card_and_places() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].hand = vec!["T-GAMMA".into()];
        g.players[0].security = vec!["BT21-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAMMA")),
            "the [Gammamon]-text card was played for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-090")),
            "the Option landed in the battle area"
        );
    }
}
