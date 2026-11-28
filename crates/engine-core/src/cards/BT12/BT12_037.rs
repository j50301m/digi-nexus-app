//! BT12-037 Opossummon（オポッサモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 5
//! digivolve: Yellow Lv.3: cost 2 · [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/＜Save＞ in text
//! Form: Armor Form · Attribute: Free · Traits: [Beast]
//! [Effect] [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/＜Save＞ in text
//!          [On Play][When Digivolving] Reveal the top 3 cards of your deck. You may play 1
//!            [Airu Suzaki], [Ren Tobari], or [Ryoma Mogami] card among them without paying its cost.
//!            Place the remaining cards at the bottom of your deck in any order.
//!          [On Deletion] ＜Save＞. Then, place 1 Digimon card with ＜Save＞ in its text from your trash
//!            under 1 of your Tamers.
//! [Special Play Condition] DigiXros -2: 1 Digimon card w/＜Save＞ in text
//! [Inherited] [When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, 1 of your
//!             opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! - digivolve lines: printed Yellow Lv.3 cost-2 PLUS special `[Digivolve] 2 from a Lv.3 w/＜Save＞ text`.
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]` (one body, two `Effect` entries): reveal top 3,
//!   optionally play 1 of the three named Tamers from an owned public batch, with an optional card pick,
//!   rest → deck bottom.
//!
//! References: §4-23-1, §4-23-3.

use crate::card_query::catalog::bt12_037 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_037::PLAY_REVEALED_PICK;

use crate::decision::prompt::catalog::bt12_037::MINUS_PICK;
use crate::decision::prompt::catalog::bt12_037::SAVE_TRASH_PICK;
use crate::decision::prompt::catalog::bt12_037::SAVE_TRASH_TAMER_PICK;

/// "[Airu Suzaki], [Ren Tobari], or [Ryoma Mogami]" — the play-from-revealed candidates.
fn one_of_three_tamers(d: &impl CardFacts) -> bool {
    d.is_tamer_card()
        && (d.matches_name(&query::NAME_EXACT_1)
            || d.matches_name(&query::NAME_EXACT_2)
            || d.matches_name(&query::NAME_EXACT_3))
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
                &crate::card_query::catalog::bt12_037::SAVE_TEXT,
            )
        })),
        None => place_save_text_under_tamer(
            ctx,
            &SAVE_TRASH_PICK,
            &SAVE_TRASH_TAMER_PICK,
            &crate::card_query::catalog::bt12_037::SAVE_TEXT,
        ),
    }
}

/// "If this Digimon has ＜Save＞ in its text" — §4-23-2: its TOP card's own print.
fn carrier_prints_save(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        crate::card_query::catalog::bt12_037::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me)
    })
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !carrier_prints_save(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-037",
    prints_save: true,
    name: "オポッサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::BEAST],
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
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、このターンの間、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］此數碼寶貝有記載《儲存》時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]当此数码宝贝记述有《保存》时，本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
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
                "[On Deletion] ＜Save＞.Then, place 1 Digimon card with ＜Save＞ in its text from your trash under 1 of your Tamers.",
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
                "[On Play][When Digivolving] Reveal the top 3 cards of your deck. You may play 1 [Airu Suzaki], [Ren Tobari], or [Ryoma Mogami] card among them without paying its cost. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の「洲崎アイル」か「戸張レン」か「最上リョウマ」1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。其中1張「州崎愛琉」或「戶張蓮」或「最上龍馬」不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中的1张“洲崎爱瑠”或“户张莲”或“最上龙马”。剩余的卡牌可自选顺序放回到卡组最下方。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_IN_TEXT_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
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
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The opponent this attack has to have in front of it.
    static SAVE_FOE: CardDef = CardDef {
        number: "T-SAVEFOE",
        name: "Savefoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    use super::*;

    static AIRU: CardDef = CardDef {
        number: "T-AIRU",
        name: "洲崎アイル",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE_DGM: CardDef = CardDef {
        number: "T-SD",
        name: "Savedgm",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static SAVE_MAT: CardDef = CardDef {
        number: "T-SM",
        name: "SaveMatmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE_TOP: CardDef = CardDef {
        number: "T-STOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn prints_save_lines_and_digixros() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(CARD.digivolve[1].prints_save);
        assert!(CARD.digixros[0].materials[0].prints_save);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
    }

    // [On Play]: reveal top 3 (Airu among them) → play it free; the rest go to the deck bottom.
    #[test]
    fn on_play_plays_named_tamer_from_revealed() {
        let reg = Registry::new(vec![&CARD, &AIRU, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-037".into()];
        // Deck top→down: AIRU, FILLER, FILLER (offset 0 = top = last element).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-AIRU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AIRU")),
            "Airu played free from the revealed cards"
        );
    }

    // effect[1] [When Digivolving]: same reveal-and-play-one body, driven via digivolve.
    #[test]
    fn when_digivolving_plays_named_tamer_from_revealed() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AIRU, &FILLER, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT12-037".into()];
        // Deck top→down: FILLER (consumed by the §8-1-3 digivolve draw), then AIRU, FILLER, FILLER
        // (the [When Digivolving] reveal's top 3; offset 0 = top = last element).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-AIRU".into(),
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
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AIRU")),
            "Airu played free from the revealed cards"
        );
    }

    // [On Deletion]: ＜Save＞ Opossummon + place a ＜Save＞-text Digimon from trash under a Tamer.
    #[test]
    fn on_deletion_saves_and_places_from_trash() {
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
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-037"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].trash = vec!["T-SD".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-037"),
            "Opossummon Saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-SD"),
            "trash ＜Save＞-text Digimon placed under the Tamer"
        );
    }

    // inherited [When Attacking]: a ＜Save＞-text carrier → 1 opp -2000.
    #[test]
    fn inherited_minus_2000_when_carrier_prints_save() {
        let reg = Registry::new(vec![&CARD, &SAVE_TOP, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-037", "T-STOP"])); // Opossummon buried; Save top
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()]; // a security card so the player attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            3000,
            "5000 − 2000"
        );
    }

    // DigiXros -2: a ＜Save＞-text material reduces the cost by 2.
    #[test]
    fn digixros_save_material() {
        let reg = Registry::new(vec![&CARD, &SAVE_MAT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-037".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].battle.push(inst(1, &["T-SM"])); // a ＜Save＞-text Digimon material
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![crate::XrosMaterialData::Battle(1)],
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // [On Play] reveal: no named Tamer among FILLERs → no play pick (auto).
            r = resume_with_reveal_order(&mut e, Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            before - e.committed().memory,
            3,
            "DigiXros -2: cost 5 − 2 = 3 memory paid"
        );
    }
    #[test]
    fn declining_owned_tamer_play_returns_the_whole_public_batch() {
        let reg = Registry::new(vec![&CARD, &AIRU, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![
            FILLER.number.into(),
            FILLER.number.into(),
            AIRU.number.into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, max: 1, .. }
        ));
        assert!(e.game().players[0].deck.is_empty());
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![])),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert_eq!(e.committed().players[0].deck.len(), 3);
        assert_eq!(
            e.committed().players[0]
                .deck
                .iter()
                .filter(|id| *id == AIRU.number)
                .count(),
            1
        );
        assert!(e.committed().players[0].hand.is_empty());
        assert!(e.committed().players[0].trash.is_empty());
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let fired = |top: &str| {
            let reg = Registry::new(vec![
                &CARD,
                &SAVE_IN_TEXT_TOP,
                &SAVE_TOP_INHERITED,
                &NO_SAVE_TOP,
                &SAVE_FOE,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-037".to_string(),
                    top.to_string(),
                ],
            ));
            g.players[1]
                .battle
                .push(Instance::new(10, vec!["T-SAVEFOE".to_string()]));
            g.players[0].deck = vec!["T-NOSAVE".into(); 5];
            g.players[1].deck = vec!["T-SAVEFOE".into(); 5];
            g.players[1].security = vec!["T-SAVEFOE".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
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
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                let answer = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(options.first().copied().into_iter().collect())
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => Answer::Bool(true),
                };
                r = e.answer_choice(answer);
            }
            let c = e.committed();
            crate::effective_dp(c, &reg, 10) < 4000
        };
        assert!(
            !fired("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(fired("T-SAVETOP"), "the top prints ＜Save＞ in its own box");
        assert!(
            fired("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
