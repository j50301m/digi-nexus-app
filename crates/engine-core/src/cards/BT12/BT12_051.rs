//! BT12-051 Yasyamon（ヤシャモン） — Green Digimon, Lv.4, DP 4000, play cost 5, Armor Form, Free, [Wizard].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect] [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/＜Save＞ in text
//!          [On Play][When Digivolving] You may play 1 [Airu Suzaki], [Ren Tobari], or [Ryoma Mogami]
//!            from your hand without paying the cost.
//!          [On Deletion] ＜Save＞. Then, place 1 Digimon card with ＜Save＞ in its text from your trash
//!            under 1 of your Tamers.
//! [Special Play Condition] DigiXros -2: 1 Digimon card w/＜Save＞ in text
//! [Inherited] [Your Turn] While this Digimon has ＜Save＞ in its text, it gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt12_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_051::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt12_051::SAVE_TRASH_PICK;
use crate::decision::prompt::catalog::bt12_051::SAVE_TRASH_TAMER_PICK;

/// "[Airu Suzaki], [Ren Tobari], or [Ryoma Mogami]" — the play-from-hand candidates.
fn one_of_three_tamers(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
        || query::NAME_EXACT_2.matches(&d)
        || query::NAME_EXACT_3.matches(&d)
}

fn play_one_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], one_of_three_tamers, &PLAY_TAMER_GATE)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    match save_on_deletion_step(ctx)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            place_save_text_under_tamer(
                ctx,
                &SAVE_TRASH_PICK,
                &SAVE_TRASH_TAMER_PICK,
                &crate::card_query::catalog::bt12_051::SAVE_TEXT,
            )
        })),
        None => place_save_text_under_tamer(
            ctx,
            &SAVE_TRASH_PICK,
            &SAVE_TRASH_TAMER_PICK,
            &crate::card_query::catalog::bt12_051::SAVE_TEXT,
        ),
    }
}

fn inherited_dp_while_save_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| crate::card_query::catalog::bt12_051::SAVE_TEXT.matches(&card))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-051",
    prints_save: true,
    name: "ヤシャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::WIZARD],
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
                "[On Play][When Digivolving] You may play 1 [Airu Suzaki], [Ren Tobari], or [Ryoma Mogami] from your hand without paying the cost.",
                "【登場時】【進化時】自分の手札から、「洲崎アイル」か「戸張レン」か「最上リョウマ」1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方手牌中，1張「州崎愛琉」或「戶張蓮」或「最上龍馬」不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张“洲崎爱瑠”或“户张莲”或“最上龙马”。",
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
                run: |ctx| play_one_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_one_tamer(ctx),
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
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_dp_while_save_condition,
            grants: &[Modifier::Dp(2000)],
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

    static AIRU: CardDef = CardDef {
        number: "T-AIRU",
        name: "洲崎アイル",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE_DGM: CardDef = CardDef {
        number: "T-SD",
        name: "Savedgm",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn prints_save_lines_and_digixros() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(CARD.digivolve[1].prints_save);
        assert!(CARD.digixros[0].materials[0].prints_save);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
    }

    // [On Play]: play an [Airu Suzaki] from hand for free.
    #[test]
    fn on_play_plays_named_tamer_from_hand() {
        let reg = Registry::new(vec![&CARD, &AIRU, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-051".into(), "T-AIRU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The gated play's mandatory card pick (after the yes/no) is a ChooseCards.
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
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AIRU")),
            "Airu played free"
        );
    }

    // effect[1] [When Digivolving]: same body, driven via digivolve instead of a direct play.
    #[test]
    fn when_digivolving_plays_named_tamer_from_hand() {
        let reg = Registry::new(vec![&CARD, &AIRU, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G3"]));
        g.players[0].hand = vec!["BT12-051".into(), "T-AIRU".into()];
        g.players[0].deck = vec!["T-G3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AIRU")),
            "Airu played free from the [When Digivolving] box"
        );
    }

    // inherited [Your Turn]: a ＜Save＞-text carrier gets +2000 DP (off on the opponent's turn).
    #[test]
    fn inherited_plus_2000_while_save_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        // A ＜Save＞-printing top (Yasyamon itself) over a buried Yasyamon (inherited box live).
        g.players[0].battle.push(inst(1, &["BT12-051", "BT12-051"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "4000 base + 2000 inherited on your turn"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "off on the opponent's turn"
        );
    }

    // [On Deletion]: ＜Save＞ Yasyamon + place a ＜Save＞-text Digimon from trash under a Tamer.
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
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-051"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].trash = vec!["T-SD".into()];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            tamer.stack().iter().any(|x| x == "BT12-051"),
            "Yasyamon Saved under the Tamer"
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
            g.turn = 0;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-051".to_string(),
                    top.to_string(),
                ],
            ));
            let base = reg
                .get("T-NOSAVE")
                .map_or(CardNumber::ABSENT, |d| d.dp)
                .test_value();
            let _ = base;
            crate::effective_dp(&g, &reg, 1) > base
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
