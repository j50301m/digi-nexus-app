//! BT12-063 Damemon（ダメモン） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion, Virus, [Mutant]/[Xros Heart].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect] [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/＜Save＞ in text
//!          [On Play][When Digivolving] Reveal the top 3 cards of your deck. You may play 1 [Taiki Kudo],
//!            [Yuu Amano], or [Tagiru Akashi] among them without paying the cost. Place the rest at the
//!            bottom of your deck in any order.
//!          [On Deletion] ＜Save＞. Then, place 1 Digimon card with ＜Save＞ in its text from your trash
//!            under 1 of your Tamers.
//! [Special Play Condition] DigiXros -2: 1 Digimon card w/＜Save＞ in text
//! [Inherited] [Opponent's Turn] While this Digimon has ＜Save＞ in its text, it gains ＜Blocker＞.
//! [Security] (none)

use crate::card_query::catalog::bt12_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_063::PLAY_REVEALED_PICK;

use crate::decision::prompt::catalog::bt12_063::SAVE_TRASH_PICK;
use crate::decision::prompt::catalog::bt12_063::SAVE_TRASH_TAMER_PICK;

/// "[Taiki Kudo], [Yuu Amano], or [Tagiru Akashi]" — the play-from-revealed candidates.
fn one_of_three_tamers(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
        || d.matches_name(&query::NAME_EXACT_2)
        || d.matches_name(&query::NAME_EXACT_3)
}

fn reveal_play_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let chosen = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(
                    ctx,
                    &reveal,
                    one_of_three_tamers,
                    0,
                    1,
                    &PLAY_REVEALED_PICK,
                ),
            )?;
            let mut ops: Vec<Op> = chosen
                .into_iter()
                .map(|offset| Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                })
                .collect();
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: vec![],
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    match save_on_deletion_step(ctx)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            place_save_text_under_tamer(
                ctx,
                &SAVE_TRASH_PICK,
                &SAVE_TRASH_TAMER_PICK,
                &crate::card_query::catalog::bt12_063::SAVE_TEXT,
            )
        })),
        None => place_save_text_under_tamer(
            ctx,
            &SAVE_TRASH_PICK,
            &SAVE_TRASH_TAMER_PICK,
            &crate::card_query::catalog::bt12_063::SAVE_TEXT,
        ),
    }
}

fn inherited_blocker_while_save_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| crate::card_query::catalog::bt12_063::SAVE_TEXT.matches(&card))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-063",
    prints_save: true,
    name: "ダメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::XROS_HEART],
    // DigiXros -2: 1 Digimon card w/＜Save＞ in text.
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            prints_save: true,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞. Then, place 1 Digimon card with ＜Save＞ in its text from your trash under 1 of your Tamers.",
                "【消滅時】≪セーブ≫。その後、自分のトラッシュから、≪セーブ≫の記述があるデジモンカード1枚を自分のテイマーの下に置く。",
                "【消滅時】《儲存》。之後，從我方廢卡區中，將1張有記載《儲存》的數碼寶貝卡放置在我方馴獸師下面。",
                "【消灭时】《保存》。此后，从我方的废弃区中，将1张记述有《保存》的数码宝贝卡牌置于我方驯兽师的下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Reveal the top 3 cards of your deck. You may play 1 [Taiki Kudo], [Yuu Amano], or [Tagiru Akashi] among them without paying the cost. Place the rest at the bottom of your deck in any order.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の「工藤タイキ」か「天野ユウ」か「明石タギル」1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。1張「工藤大樹」或「天野悠」或「明石小進」不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张“工藤大器”或“天野悠”或“明石激”。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_play_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_play_one(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_blocker_while_save_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static TAIKI: CardDef = CardDef {
        number: "T-TK",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE_DGM: CardDef = CardDef {
        number: "T-SD",
        name: "Savedgm",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn prints_save_lines_and_digixros() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(CARD.digivolve[1].prints_save);
        assert_eq!(CARD.digixros.len(), 1);
        assert!(CARD.digixros[0].materials[0].prints_save);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
    }

    // [On Play]: reveal 3 with a [Taiki Kudo] on top → play it free; rest to deck bottom.
    #[test]
    fn on_play_reveals_and_plays_named_tamer() {
        let reg = Registry::new(vec![&CARD, &TAIKI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-063".into()];
        // Deck top (tail) = Taiki, then fillers.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-TK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "public cards already owned before selection"
                    );
                    assert!(e.game().players[0].hand.is_empty(), "no hand waypoint");
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TK")),
            "Taiki played free"
        );
    }

    // effect[1] [When Digivolving]: same reveal-and-play-one body, driven via digivolve.
    #[test]
    fn when_digivolving_reveals_and_plays_named_tamer() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAIKI, &FILLER, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT12-063".into()];
        // Deck top→down: FILLER (consumed by the §8-1-3 digivolve draw), then Taiki, filler, filler
        // (the [When Digivolving] reveal's top 3; offset 0 = top = last element).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TK".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TK")),
            "Taiki played free from the revealed cards"
        );
    }

    // [On Deletion]: ＜Save＞ Damemon under a Tamer, then place a ＜Save＞-text Digimon from trash too.
    #[test]
    fn on_deletion_saves_and_places_save_text_from_trash() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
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
        let reg = Registry::new(vec![&CARD, &SAVE_DGM, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-063"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].trash = vec!["T-SD".into()]; // a ＜Save＞-text Digimon in the trash
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // ＜Save＞ yes
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the selected Tamer destination");
                    e.answer_choice(Answer::Indices(vec![0, host]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        // Both the Saved Damemon AND the trash ＜Save＞-text Digimon are now under the Tamer.
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-063"),
            "Damemon Saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-SD"),
            "trash ＜Save＞-text Digimon placed under the Tamer"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let granted = |top: &str| {
            let reg = Registry::new(vec![&CARD, &SAVE_TOP, &SAVE_TOP_INHERITED, &NO_SAVE_TOP]);
            let mut g = Game::new();
            g.turn = 1;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-063".to_string(),
                    top.to_string(),
                ],
            ));
            crate::persistent_test_support::assert_keyword_outcome(
                &g,
                &reg,
                1,
                Property::Blocker,
                top != "T-NOSAVE",
            );
            crate::has_keyword(&g, &reg, 1, Property::Blocker)
        };
        assert!(
            !granted("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(
            granted("T-SAVETOP"),
            "the top prints ＜Save＞ in its own box"
        );
        assert!(
            granted("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
