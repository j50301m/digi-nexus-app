//! BT14-072 Fangmon（ファングモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 / digivolve Purple 2 from Lv.3.
//! Traits: Dark Animal · Form Champion · Attribute Data
//! [Effect] [On Play][When Attacking] Return 1 purple Digimon card with the [Dark Animal] trait from
//!   your trash to the hand. Then, trash 1 card in your hand.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2442 — if you have no purple [Dark Animal] Digimon in your trash, you can't return one, but
//!   you MUST still perform "trash 1 card in your hand" (the "Then, trash" is unconditional).
//!
//! Two effects (`[On Play]` + `[When Attacking]`) share one body. Step 1 = a MANDATORY return of 1
//! purple [Dark Animal] Digimon from trash (labeled pick; skipped only when none match). Step 2 =
//! the unconditional "Then, trash 1 card in your hand" (always performed if the hand is non-empty),
//! ordered AFTER the return so the just-returned card is a valid trash candidate.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_072::RETURN_PICK;
use crate::decision::prompt::catalog::bt14_072::TRASH_PICK;

fn return_then_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Step 1: "Return 1 purple [Dark Animal] Digimon from your trash to the hand" (mandatory; a
    // labeled pick over the matching trash cards, skipped only when none match).
    let return_idx = ctx.pick_zone_cards_prompt(
        p,
        CardZone::Trash,
        CardFilter::any()
            .card_type(CardType::Digimon)
            .color(Color::Purple)
            .with_trait(&crate::card_query::catalog::bt14_072::TRAIT_EXACT_1),
        1,
        1,
        &RETURN_PICK,
    )?;
    if return_idx.is_empty() {
        return trash_hand(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: return_idx,
        }],
        |ctx, _| trash_hand(ctx),
    ))
}

fn trash_hand(ctx: &Ctx) -> RunResult {
    let indices = ctx.pick_cards_prompt(ctx.controller, CardZone::Hand, 1, 1, &TRASH_PICK)?;
    Ok(if indices.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::TrashFromHand {
            player: ctx.controller,
            indices,
        }])
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT14-072",
    name: "ファングモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Attacking]",
            "【登場時】【アタック時】",
            "【登場時】【攻擊時】",
            "【登场时】【攻击时】",
        )),
        text: PromptText::new(
            "[On Play][When Attacking] Return 1 purple Digimon card with the [Dark Animal] trait from your trash to the hand. Then, trash 1 card in your hand.",
            "【登場時】【アタック時】自分のトラッシュから、特徴に「魔獣型」を持つ紫のデジモンカード1枚を手札に戻す。その後、自分の手札を1枚破棄する。",
            "【登場時】【攻擊時】從我方廢卡區中，將1張擁有「魔獸型」特徵紫色的數碼寶貝卡放回手牌。之後，廢除我方手牌1張。",
            "【登场时】【攻击时】从我方的废弃区中，将1张拥有“魔兽型”特征的紫色数码宝贝卡牌放回到手牌中。此后，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_then_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_then_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DARK_ANIMAL: CardDef = CardDef {
        number: "T-DA",
        name: "ルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [On Play]: return a purple [Dark Animal] Digimon from trash, then trash 1 hand card.
    #[test]
    fn on_play_returns_dark_animal_then_trashes_hand() {
        let reg = Registry::new(vec![&CARD, &DARK_ANIMAL, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT14-072".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-DA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    // First pick = the trash return (only T-DA); second = the hand trash (pick filler).
                    if options.iter().any(|c| c == "T-DA") && options.len() == 1 {
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        assert_eq!(e.game().players[0].hand, vec!["T-FILL", "T-DA"]);
                        assert!(e.game().players[0].trash.is_empty());
                        let before = e.decision().unwrap().clone();
                        e = Engine::restore(e.snapshot(), &reg);
                        assert_eq!(e.decision(), Some(&before));
                        assert_eq!(
                            e.answer_choice(Answer::Indices(vec![999])),
                            StepResult::AwaitDecision
                        );
                        assert_eq!(e.decision(), Some(&before));
                        assert_eq!(e.game().players[0].hand, vec!["T-FILL", "T-DA"]);
                        let i = options.iter().position(|c| c == "T-FILL").unwrap_or(0);
                        e.answer_choice(Answer::Indices(vec![i]))
                    }
                }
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
                .any(|card| card.number() == &"T-DA".to_string()),
            "the [Dark Animal] returned to hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "1 hand card was trashed"
        );
    }

    // Q2442: no trash candidate → can't return, but MUST still trash 1 hand card.
    #[test]
    fn no_return_candidate_still_trashes_hand() {
        let reg = Registry::new(vec![&CARD, &DARK_ANIMAL, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT14-072".into(), "T-FILL".into()];
        // No purple [Dark Animal] in trash.
        g.players[0].trash = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The hand had only T-FILL after playing Fangmon → it gets trashed (Q2442).
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count() >= 2,
            "hand card trashed even with no return"
        );
    }

    // [When Attacking]: same return-then-trash effect, fired by declaring an attack.
    #[test]
    fn when_attacking_returns_dark_animal_then_trashes_hand() {
        let reg = Registry::new(vec![&CARD, &DARK_ANIMAL, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT14-072"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].trash = vec!["T-DA".into()];
        g.players[1].security = vec![FILLER.number.into()];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    if options.iter().any(|c| c == "T-DA") && options.len() == 1 {
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        let i = options.iter().position(|c| c == "T-FILL").unwrap_or(0);
                        e.answer_choice(Answer::Indices(vec![i]))
                    }
                }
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
                .any(|card| card.number() == &"T-DA".to_string()),
            "the [Dark Animal] returned to hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "1 hand card was trashed"
        );
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
}
