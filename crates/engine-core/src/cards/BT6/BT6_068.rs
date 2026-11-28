//! BT6-068 Impmon（インプモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Evil], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Play] You may trash 1 card in your hand. If you do, return 1 Digimon card with
//!         [Seven Great Demon Lords] or [Three Musketeers] in its type from your trash to your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! effect[0] `[On Play]`: optional trash followed by a conditional return, not a By cost.
//! Then reads the actual trash result before selecting the return, including the just-trashed
//! card (Q3663). Declining skips the return; no existing matching trash card is required.

use crate::cards::prelude::*;

/// A Digimon card with [Seven Great Demon Lords] or [Three Musketeers] in its type (rule-trait view).
fn demon_lord_or_musketeer_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt6_068::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt6_068::TRAIT_EXACT_2.matches(&d))
}

use crate::decision::prompt::catalog::bt6_068::PLAY_GATE;
use crate::decision::prompt::catalog::bt6_068::RETURN_PICK;
use crate::decision::prompt::catalog::bt6_068::TRASH_PICK;

/// The [Demon Lord]/[Musketeer] Digimon cards in the controller's trash, as (index, card).
fn trash_cands(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(demon_lord_or_musketeer_digimon)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

fn on_play_trash_then_return(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // The optional trash is available even when no matching return card is present yet.
    if ctx.game.own_hand().is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let trash_idx = ctx.pick_cards_prompt(p, CardZone::Hand, 1, 1, &TRASH_PICK)?;
        Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: p,
                indices: trash_idx,
            }],
            move |ctx, applied| {
                if applied.count(0) == 0 {
                    return Ok(Outcome::Nothing);
                }
                // Q3663: the card actually trashed is itself a return candidate.
                let matching = trash_cands(ctx);
                let opts: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
                let Some(&picked) = ctx
                    .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
                    .first()
                else {
                    return Ok(Outcome::Nothing);
                };
                let Some((ret_idx, _)) = matching.get(picked).cloned() else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::MoveToHand {
                    player: p,
                    zone: CardZone::Trash,
                    indices: vec![ret_idx],
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-068",
    name: "インプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] You may trash 1 card in your hand. If you do, return 1 Digimon card with [Seven Great Demon Lords] or [Three Musketeers] in its type from your trash to your hand.",
            "【登場時】自分の手札を1枚破棄できる。そうしたとき、自分のトラッシュから、特徴に「七大魔王」か「三銃士」を持つデジモンカード1枚を手札に戻す。",
            "【登場時】可廢除我方手牌1張。同時，從我方廢卡區中，將1張擁有「七大魔王」或「三槍手」特徵的數碼寶貝卡放回手牌。",
            "【登场时】可以丢弃我方的1张手牌。那样做时，从我方的废弃区中，将1张拥有“七大魔王”或“三枪手”特征的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_trash_then_return(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Seven Great Demon Lords] Digimon in the trash — a legal return target.
    static DEMON_LORD: CardDef = CardDef {
        number: "T-DL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    // A non-matching Digimon in the trash — NOT a legal return target.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: opt in, trash 1 hand card → return the Demon-Lord-type Digimon from trash to hand.
    #[test]
    fn on_play_trash_then_return_matching() {
        let reg = Registry::new(vec![&CARD, &DEMON_LORD, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-068".into(), "T-F".into()];
        g.players[0].trash = vec!["T-PLAIN".into(), "T-DL".into()];
        let mut e = Engine::new(g, &reg);
        // Play Impmon → gate yes/no.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Both the trash pick and the return pick are ChooseCards; index 0 of each list:
                // the trash pick lists the hand (1 card), the return pick lists matching (1 card).
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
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
            c.players[0].hand.iter().any(|x| x == "T-DL"),
            "Demon-Lord returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DL"),
            "left the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the hand card was trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "the non-match stayed in trash"
        );
    }

    // Q3663: with NO matching Digimon in the trash yet, the optionally trashed hand card is itself one
    // — the gate must be offered, and that card is then the return candidate.
    #[test]
    fn actually_trashed_hand_card_is_itself_the_return_candidate() {
        let reg = Registry::new(vec![&CARD, &DEMON_LORD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-068".into(), "T-DL".into()];
        g.players[0].trash = vec!["T-PLAIN".into()]; // nothing matching in the trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_return = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_return = d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .is_some_and(|l| l.en == RETURN_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { options, .. } if is_return => {
                    saw_return = true;
                    assert_eq!(
                        options,
                        vec!["T-DL".to_string()],
                        "the card just trashed as the cost is the return candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_return,
            "the gate was offered and reached the return pick"
        );
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DL"),
            "the card trashed as the cost came back to hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN".to_string()],
            "only the non-matching card is left in the trash"
        );
    }

    // §15-7-5 (ruling 99): with a hand card to trash the gate is offered even when nothing matching
    // can ever be returned. Opting in really trashes the chosen hand card, the return half finds
    // nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_nothing_to_return() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-068".into(), "T-F".into()];
        g.players[0].trash = vec!["T-PLAIN".into()]; // no [Demon Lord]/[Musketeer] anywhere
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the gate is still offered");
        let d = e.decision().expect("decision").clone();
        assert!(
            matches!(d.kind, DecisionKind::YesNo | DecisionKind::Optional { .. })
                && d.prompt.intent == PickIntent::MayActivate,
            "it is the activation gate"
        );
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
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
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the optional trash resolved — the hand card is in the trash"
        );
        assert!(c.players[0].hand.is_empty(), "nothing came back to hand");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "a conditional result is not a By cost — no §15-7-2 line"
        );
    }
}
