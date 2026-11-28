//! BT10-107 Buzzing Fist（ブンブン拳） — Purple/Black Option, play cost 2.
//! Effect: [Main] Reveal the top 3 cards of your deck. Add 1 card with [Bagra Army] in its traits
//!         among them to your hand. Trash the rest. Then, you may place 1 Digimon card with [Bagra
//!         Army] in its traits from your trash under one of your Tamers.
//! Inherited: (none)
//! Security: [Security] You may play 1 [Yuu Amano] from your hand or trash without paying its play
//!           cost. Then, add this card to its owner's hand.
//!
//! Whole-card ownership. Boxes:
//!
//! - `[Security]`: optional free play of Yuu from hand/trash, followed by the independent return.

use crate::card_query::catalog::bt10_107 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_107::ADD_PROMPT;
use crate::decision::prompt::catalog::bt10_107::TAMER_PICK;
use crate::decision::prompt::catalog::bt10_107::UNDER_PICK;

/// "a card with [Bagra Army] in its traits" (rule-trait view, A7-aware). Asked of BOTH a revealed
/// card (the add) and a trash card (the place-under), so it takes the shared [`CardFacts`] view.
fn bagra_army(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::TRAIT_EXACT_BAGRA_ARMY)
}

/// "Digimon card with [Bagra Army] in its traits" — the place-under-Tamer predicate.
fn bagra_army_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && bagra_army(d)
}

/// "1 [Yuu Amano]" — the [Security] free-play candidate (alias-aware name).
fn yuu_amano(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_2)
}

fn main_buzzing(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let offset = pick_one_revealed_where(ctx, &reveal, bagra_army, &ADD_PROMPT)?;
            let mut ops = Vec::new();
            if let Some(offset) = offset {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::then_sequence(ops, |ctx, _| place_after_trash(ctx)))
        },
    ))
}

fn place_after_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let under_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| bagra_army_digimon(&d)))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // The player's own battle-area Tamers (the destination candidates).
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    // Optional "you may": labeled gate, then mandatory picks — only when BOTH a candidate Digimon and
    // a Tamer exist (else nothing to do).
    if !under_cands.is_empty() && !tamers.is_empty() {
        let opts: Vec<CardId> = under_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &UNDER_PICK)?.first()
            && let Some(&(trash_index, _)) = under_cands.get(pos)
        {
            // Pick the destination Tamer (auto if exactly one).
            let tamer = if tamers.len() == 1 {
                tamers.first().cloned()
            } else {
                ctx.pick_from_iids_prompt(tamers, 1, 1, &TAMER_PICK)?
                    .first()
                    .cloned()
            };
            if let Some(tamer) = tamer {
                ops.push(Op::PlaceTrashCardUnderTamer {
                    player: p,
                    trash_index,
                    tamer,
                });
            }
        }
    }
    Ok(Outcome::Sequence(ops))
}

fn security_yuu(ctx: &Ctx) -> RunResult {
    match pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |card| yuu_amano(&card))?
    {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })),
        None => Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT10-107",
    name: "ブンブン拳",
    card_type: CardType::Option,
    colors: &[Color::Purple, Color::Black],
    play_cost: CardNumber::new(2),
    effect_texts: &[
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
                "[Security] You may play 1 [Yuu Amano] from your hand or trash without paying its play cost. Then, add this card to its owner's hand.",
                "【セキュリティ】自分の手札かトラッシュから、「天野ユウ」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方的手牌或廢卡區中，1張「天野悠」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“天野悠”。此后，此卡牌加入手牌。",
            ),
        },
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with [Bagra Army] in its traits among them to your hand. Trash the rest. Then, you may place 1 Digimon card with [Bagra Army] in its traits from your trash under one of your Tamers.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「バグラ軍」を持つカード1枚を手札に加える。残りは破棄する。その後、自分のトラッシュから、特徴に「バグラ軍」を持つデジモンカード1枚を自分のテイマーの下に置ける。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「巴古拉軍」特徵的卡片加入手牌。廢除其餘卡片。之後，從我方廢卡區中，可將1張擁有「巴古拉軍」特徵的數碼寶貝卡放置在我方的馴獸師下面。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“巴格拉军”特征的卡牌加入手牌。剩余的卡牌丢弃。此后，可以从我方的废弃区中将1张拥有“巴格拉军”特征的数码宝贝卡牌置于我方驯兽师的下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buzzing(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_yuu(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // §4-22 colour source for the Purple/Black Option: must carry BOTH colours, since
    // `color_requirement_met` needs every Option colour matched by a field card.
    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Bagra Army]-trait card (the reveal-add target).
    static BAGRA: CardDef = CardDef {
        number: "T-BAGRA",
        name: "バグラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YUU: CardDef = CardDef {
        number: "T-YUU",
        name: "天野ユウ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: reveal 3, add the [Bagra Army] card, trash the other 2.
    #[test]
    fn main_adds_bagra_army_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &PUR, &BAGRA, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-107".into()];
        g.players[0].battle.push(inst(1, "T-PUR")); // §4-22 colour source
        // deck top (tail) → offset0 = BAGRA, offset1 = OTHER, offset2 = OTHER.
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into(), "T-BAGRA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-BAGRA").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BAGRA"),
            "added the [Bagra Army] card"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-OTH").count(),
            2,
            "the rest were trashed"
        );
    }

    // B2 (review): [Main] — after reveal-add-trash, optionally place 1 [Bagra Army] Digimon
    // from the trash FACE UP under one of your Tamers. Drives the gate + picks and asserts the trash
    // Digimon moved under the Tamer (as a face-up slot, not a face-down one).
    #[test]
    fn main_places_bagra_digimon_from_trash_under_tamer() {
        // A Tamer to host the material (BAGRA itself is Black; PUR supplies the §4-22 colours).
        static T_TAM: CardDef = CardDef {
            number: "T-TAM",
            name: "リリスモン's Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUR, &BAGRA, &OTHER, &T_TAM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-107".into()];
        g.players[0].battle.push(inst(1, "T-PUR")); // §4-22 colour source
        g.players[0].battle.push(inst(2, "T-TAM")); // the destination Tamer
        // A [Bagra Army] Digimon already in the trash (the place-under candidate).
        g.players[0].trash = vec!["T-BAGRA".into()];
        // deck reveals 3 non-Bagra fillers → the add-to-hand half finds nothing, trashes all 3.
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into(), "T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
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
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(e.game().players[0].deck.is_empty());
                    assert_eq!(
                        e.game().players[0]
                            .trash
                            .iter()
                            .filter(|c| c.as_str() == "T-OTH")
                            .count(),
                        3,
                        "trash the rest before asking whether to place a card"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    // The place-under pick: choose the [Bagra Army] Digimon.
                    let idx = options
                        .iter()
                        .position(|c| c == "T-BAGRA")
                        .expect("candidate");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // pick the Tamer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer alive");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BAGRA"),
            "the [Bagra Army] Digimon was placed FACE UP under the Tamer"
        );
        assert!(
            tamer.stored_facedown().is_empty(),
            "the placement is face up, not face down"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-BAGRA"),
            "the Digimon left the trash (no duplication)"
        );
    }

    // [Security]: play [Yuu Amano] from trash free, then add this card to the owner's hand.
    #[test]
    fn security_plays_yuu_and_returns_self() {
        let reg = Registry::new(vec![&CARD, &PUR, &YUU]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-PUR")); // p1 attacker
        g.players[0].security = vec!["BT10-107".into()];
        g.players[0].trash = vec!["T-YUU".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YUU")),
            "[Yuu Amano] played for free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT10-107"),
            "the Option was added to the owner's hand"
        );
    }
}
