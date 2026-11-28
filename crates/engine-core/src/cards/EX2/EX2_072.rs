//! EX2-072 Blue Card（ブルーカード） — Option / White / play cost 3.
//! Effect: While you have a Tamer in play, you may use this card without meeting its color
//!         requirements.
//!         [Main] Reveal the top 5 cards of your deck. You may digivolve 1 of your Digimon into 1
//!         non-white Digimon card among them without paying its memory cost. If you don't, add 1
//!         Digimon card among them to your hand. Place the remaining cards at the bottom of your
//!         deck in any order.
//! Inherited: (none)
//! Security: [Security] You may play 1 Tamer card from your hand without paying its memory cost.
//! Q&A:
//!   Q3362: you may decline to digivolve; then you add 1 Digimon card among the revealed cards to
//!          your hand, then return the rest to the deck bottom.
//!   Q3363: the digivolution's §8-1-3 bonus draw is drawn from the UNREVEALED cards (handled by
//!          the owned reveal batch).
//!   Q3364: you can't activate the digivolved card's [When Digivolving] effect before returning the
//!          rest (the standard digivolve chain applies; no special early window).
//!   Q3365: activatable with ≤4 cards in deck — reveal as many as possible.
//!
//! Whole-card ownership. Boxes:
//!
//! References: §4-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_072::ADD_PICK;
use crate::decision::prompt::catalog::ex2_072::SEC_PLAY_GATE;
use crate::decision::prompt::catalog::ex2_072::SOURCE_PICK;
use crate::decision::prompt::catalog::ex2_072::TARGET_PICK;

fn is_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card()
}

/// A revealed card that is a NON-WHITE Digimon (printed colours, since it is in the deck).
fn non_white_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card() && !r.has_color(Color::White)
}

fn main_reveal_five(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        resolve_revealed_main,
    ))
}

fn resolve_revealed_main(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let revealed = ctx.revealed(&batch.clone());

    // Sources = your field Digimon that some revealed NON-WHITE Digimon's printed line accepts.
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| {
            revealed
                .iter()
                .any(|r| non_white_digimon(r) && ctx.revealed_digivolution_available(s, r))
        })
        .collect();

    let into_offset = pick_cards_from_revealed_where(
        ctx,
        &revealed,
        |r| {
            non_white_digimon(r)
                && sources
                    .iter()
                    .any(|source| ctx.revealed_digivolution_available(source, r))
        },
        0,
        1,
        &TARGET_PICK,
    )?
    .first()
    .copied();
    if let Some(into_offset) = into_offset {
        let sources = sources
            .into_iter()
            .filter(|source| {
                revealed_at(&revealed, into_offset)
                    .is_some_and(|card| ctx.revealed_digivolution_available(source, card))
            })
            .collect();
        if let Some(source) = ctx
            .with_revealed(
                &revealed,
                ctx.pick_from_iids_prompt(sources, 1, 1, &SOURCE_PICK),
            )?
            .first()
            .cloned()
        {
            return Ok(Outcome::then_sequence(
                vec![Op::DigivolveRevealed {
                    batch: batch.clone(),
                    target: source,
                    offset: into_offset,
                }],
                move |ctx, applied| {
                    if applied.took_effect(0) {
                        return return_revealed_bottom(batch);
                    }
                    add_revealed_digimon_then_return(ctx, batch)
                },
            ));
        }
    }

    // "If you don't, add 1 Digimon card among them to your hand." (Mandatory when one exists, Q3362.)
    add_revealed_digimon_then_return(ctx, batch)
}

fn add_revealed_digimon_then_return(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let revealed = ctx.revealed(&batch.clone());
    let chosen = pick_one_revealed_where(ctx, &revealed, |r| r.is_digimon_card(), &ADD_PICK)?;
    let mut ops = chosen
        .into_iter()
        .map(|offset| Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: vec![offset],
        })
        .collect::<Vec<_>>();
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: Vec::new(),
    });
    Ok(Outcome::Sequence(ops))
}

fn return_revealed_bottom(batch: RevealBatch) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
        batch,
        to_top_offsets: Vec::new(),
    }]))
}

fn security_play_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], |card| (is_tamer)(&card), &SEC_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX2-072",
    name: "ブルーカード",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    color_waiver: Some(tamer_color_waiver),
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
                "[Main] Reveal the top 5 cards of your deck. You may digivolve 1 of your Digimon into 1 non-white Digimon card among them without paying its memory cost. If you don't, add 1 Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【メイン】自分のデッキの上から5枚オープンする。自分のデジモン1体はその中の白以外のデジモンカード1枚に、コストを支払わずに進化できる。そうしなかったとき、その中のデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【主要】從我方卡組最上面翻開5張卡片。我方1隻數碼寶貝不需耗費消耗值即可進化成其中1張白色以外的數碼寶貝卡。若沒有進行進化，則將其中1張數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【主要】翻开我方卡组最上方的5张卡牌。我方的1只数码宝贝可以不支付费用进化成其中1张白色以外的数码宝贝卡牌。不那样做时，将其中1张数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Tamer card from your hand without paying its memory cost.",
                "【セキュリティ】自分の手札から、テイマーカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張馴獸師卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_five(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_tamer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red Lv.3 field source.
    static ROOKIE: CardDef = CardDef {
        number: "T-RKE",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FAILED_ROOKIE: CardDef = CardDef {
        number: "T-FAIL",
        name: "Failmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A red Lv.4 (non-white) that digivolves from the Lv.3 — the free digivolve target.
    static CHAMP: CardDef = CardDef {
        number: "T-CHMP",
        name: "Champmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // box0 [Main]: reveal 5, digivolve the field Lv.3 into a revealed non-white Lv.4 for free.
    #[test]
    fn main_digivolves_into_revealed_nonwhite() {
        let reg = Registry::new(vec![&CARD, &TAMER, &ROOKIE, &CHAMP, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-TAM"])); // Tamer (colour waiver)
        g.players[0].battle.push(inst(2, &["T-RKE"])); // the digivolve source
        g.players[0].hand = vec!["EX2-072".into()];
        // Deck top (tail) offset 0 = CHAMP (the target), then fillers below + reserve for the draw.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-CHMP".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // digivolve
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // source
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the CHAMP
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-CHMP"),
            "the source digivolved into the revealed non-white Lv.4"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "the bonus draw comes from the two unrevealed cards, never the held reveal"
        );
    }

    // box0 [Main]: decline to digivolve → add 1 revealed Digimon to hand, rest to deck bottom.
    #[test]
    fn main_declines_and_adds_digimon_to_hand() {
        let reg = Registry::new(vec![&CARD, &TAMER, &ROOKIE, &CHAMP, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].battle.push(inst(2, &["T-RKE"]));
        g.players[0].hand = vec!["EX2-072".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-CHMP".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the digivolve
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline digivolving
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // add CHAMP
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CHMP"),
            "a revealed Digimon was added to hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack(),
            vec!["T-RKE".to_string()],
            "the source did not digivolve"
        );
    }

    #[test]
    fn failed_digivolve_adds_from_the_same_reveal_before_returning_rest() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FAILED_ROOKIE, &CHAMP, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].battle.push(inst(2, &["T-FAIL"]));
        g.players[0].hand = vec!["EX2-072".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-CHMP".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().any(|card| card == "T-CHMP"),
                        "the failed digivolution target remains in the same public pool for the add"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|card| card == "T-CHMP"),
            "the held target was added after the digivolve failed"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 2),
            "the failed source's would effect ran"
        );
    }

    // box1 [Security]: play a Tamer from hand for free when this Option is flipped in security.
    #[test]
    fn security_plays_tamer_free() {
        static ATK: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &ATK]);
        let mut g = game();
        g.players[1].security = vec!["EX2-072".into()];
        g.players[1].hand = vec!["T-TAM".into()];
        let mut a = inst(2, &["T-ATK"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the Tamer
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAM")),
            "the defender played a Tamer from hand for free"
        );
    }
}
