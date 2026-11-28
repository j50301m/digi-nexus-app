//! EX5-071 Loyalty Deeper than the Sea（海より深い忠誠心） — White Option, play cost 1, [Deva].
//! [Effect]
//!   While you have a Digimon with the [Deva] or [Four Sovereigns] trait, you may ignore this card's
//!     color requirements.
//!   [Main] Reveal the top 3 cards of your deck. Place 1 card with the [Deva] or [Four Sovereigns]
//!     trait among them as the bottom digivolution card of 1 of your Digimon or add it to the hand.
//!     Return the rest to the top or bottom of the deck.
//! [Security] Activate this card's [Main] effect.
//! [Inherited] (none)
//! Q&A: Q3683 — with NO Digimon in play you can NOT declare "place as the bottom digivolution card"
//!   (only "add it to the hand" is available). Q3684 — a revealed OPTION card with the trait MAY be
//!   placed as the bottom digivolution card (the placeable predicate is trait-only, any card type).
//!
//! - `[Main]`: own the top 3. A [Deva]/[Four Sovereigns] card is mandatory; it goes directly under a
//!   chosen Digimon or to hand. The held rest returns together to the chosen deck end.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_071::CARD_PICK;
use crate::decision::prompt::catalog::ex5_071::DISPOSE_MODE;
// Dispose mode labels: "place as bottom digivolution card" vs "add to hand" (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex5_071::HOST_PICK;
use crate::decision::prompt::catalog::ex5_071::MODE_ADD_TO_HAND;
use crate::decision::prompt::catalog::ex5_071::MODE_PLACE_UNDER;
use crate::decision::prompt::catalog::ex5_071::REST_MODE;
// Rest-return mode labels: "bottom" vs "top" of deck (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex5_071::MODE_DECK_BOTTOM;
use crate::decision::prompt::catalog::ex5_071::MODE_DECK_TOP;

/// "While you have a Digimon with the [Deva] or [Four Sovereigns] trait" (own board only).
fn deva_or_foursov_waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        crate::card_query::catalog::ex5_071::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_071::TRAIT_EXACT_2.matches(&d)
    })
}

/// A card (any type — Q3684) with the [Deva] or [Four Sovereigns] trait.
fn deva_or_foursov(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex5_071::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex5_071::TRAIT_EXACT_2.matches(&d)
}

/// `[Main]` / `[Security]`: reveal the top 3, place 1 [Deva]/[Four Sovereigns] card under a chosen
/// Digimon OR add it to hand, and return the rest to the top or bottom of the deck.
fn main_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| match applied.reveal_batch(0) {
            Some(batch) => route_reveal(ctx, batch),
            None => Ok(Outcome::Nothing),
        },
    ))
}

fn route_reveal(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // "Place 1 card … or add it to the hand" — MANDATORY when one is revealed (no "may"): pick which.
    let chosen_off: Option<DeckOffset> =
        pick_cards_from_revealed_where(ctx, &reveal, deva_or_foursov, 1, 1, &CARD_PICK)?
            .first()
            .copied();
    // Disposition of the chosen card: place under a Digimon (only with a field Digimon — Q3683) or
    // add it to the hand.
    let host: Option<Iid> = if chosen_off.is_some() {
        let your = ctx.all_digimons(Filter::your_digimon());
        if your.is_empty() {
            None // Q3683: no Digimon ⇒ can only add to hand.
        } else if ctx.with_revealed(
            &reveal,
            ctx.pick_mode_prompt(&[&MODE_PLACE_UNDER, &MODE_ADD_TO_HAND], &DISPOSE_MODE),
        )? == 0
        {
            ctx.with_revealed(&reveal, ctx.pick_from_iids_prompt(your, 1, 1, &HOST_PICK))?
                .into_iter()
                .next()
        } else {
            None
        }
    } else {
        None
    };
    // "Return the rest to the top or bottom of the deck" — a labeled mode pick over the whole rest
    // (skipped when nothing remains).
    let rest_count = reveal.len() - usize::from(chosen_off.is_some());
    let to_top = rest_count > 0
        && ctx.with_revealed(
            &reveal,
            ctx.pick_mode_prompt(&[&MODE_DECK_BOTTOM, &MODE_DECK_TOP], &REST_MODE),
        )? == 1;
    let mut ops = Vec::new();
    if let (Some(off), Some(host)) = (chosen_off, host) {
        ops.push(Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: vec![off],
            host,
            below_top: false,
        });
    } else if let Some(off) = chosen_off {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: vec![off],
        });
    }
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: if to_top {
            reveal.iter().map(|r| r.offset).collect()
        } else {
            vec![]
        },
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-071",
    name: "海より深い忠誠心",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(1),
    traits: &[crate::TypeTrait::DEVA],
    color_waiver: Some(deva_or_foursov_waiver),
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
                "[Main] Reveal the top 3 cards of your deck. Place 1 card with the [Deva] or [Four Sovereigns] trait among them as the bottom digivolution card of 1 of your Digimon or add it to the hand. Return the rest to the top or bottom of the deck.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「デーヴァ」/「四聖獣」を持つカード1枚を自分のデジモン1体の進化元の下に置くか、手札に加える。残りはデッキの上か下だけに戻す。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「十二神將」/「四聖獸」特徵的卡片放置到我方1隻數碼寶貝的進化元下面、或加入手牌。其餘卡片只放回卡組上面或下面。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“十二神将”/“四圣兽”特征的卡牌置于我方1只数码宝贝的进化源最下方，或加入手牌。剩余的卡牌仅放回到卡组的最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_reveal(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DEVA_DIGI: CardDef = CardDef {
        number: "T-DEVA",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A revealed [Four Sovereigns] OPTION (Q3684: an Option may be placed as a dv-card).
    static FS_OPTION: CardDef = CardDef {
        number: "T-FSOPT",
        name: "Sovereign Option",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] with a field Digimon and a revealed [Four Sovereigns] OPTION (Q3684): place it under the
    // chosen host as its bottom digivolution card; the colour waiver lets the White use through with a
    // [Deva] Digimon (no white field card). Rest to the deck bottom.
    #[test]
    fn main_places_foursov_option_under_chosen_digimon() {
        let reg = Registry::new(vec![&CARD, &DEVA_DIGI, &HOST, &FILL, &FS_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-071".into()];
        g.players[0].battle.push(inst(1, &["T-DEVA"])); // enables the colour waiver
        g.players[0].battle.push(inst(2, &["T-HOST"])); // the place-under host
        // revealed top 3 (tail = top): FS_OPTION(o0), Fill(o1), Fill(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FSOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => resume_with_reveal_order(
                    &mut e,
                    Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    ),
                ),
                DecisionKind::ChooseCards { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                } // the FS option
                // Both modes take index 0: dispose = "Place under a Digimon", rest = "Bottom of deck".
                DecisionKind::ChooseMode { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Number(0))
                }
                DecisionKind::ChooseDigimon { options, .. } => resume_with_reveal_order(
                    &mut e,
                    Answer::Iids(vec![*options.iter().find(|&&x| x == 2).unwrap_or(&2)]),
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 4,
            "the White use cost 1 was paid via the colour waiver"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-FSOPT"),
            "the FS option is the host's bottom dv-card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FSOPT"),
            "it is not in the hand"
        );
    }

    // Q3683: with no field Digimon the chosen card is added to hand.
    #[test]
    fn no_digimon_forces_add_to_hand_q3683() {
        let reg = Registry::new(vec![&CARD, &FS_OPTION, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-FILL"]));
        g.players[1].security = vec!["EX5-071".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FSOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .hand
                .iter()
                .any(|card| card == "T-FSOPT")
        );
    }

    // [Security] activates the [Main]: on a security check the card runs the same reveal for its owner.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &DEVA_DIGI, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DEVA"])); // p0 attacks p1's security
        g.players[1].battle.push(inst(2, &["T-DEVA"])); // p1 owns a [Deva] Digimon
        g.players[1].security = vec!["EX5-071".into()]; // face-down; the check reveals it
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_reveal_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                DecisionKind::ChooseMode { .. } => {
                    saw_reveal_gate = true; // the [Main] reveal's rest-mode pick fired for the owner
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_reveal_gate,
            "the [Security] ran the [Main] reveal (no trait card revealed → only the rest-mode pick)"
        );
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "EX5-071"),
            "the security card was consumed"
        );
    }
}
