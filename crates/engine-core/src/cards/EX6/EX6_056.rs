//! EX6-056 Beelzemon（ベルゼブモン） — Purple/Black Digimon, Lv.6, DP 11000, play cost 11, Mega, Virus,
//!   [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Purple/Black Lv.5: Cost 3.
//! [Effect]
//!   ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//!   [On Play] [When Digivolving] Trash the top 4 cards of your deck. Then, if you have 10 or more
//!     cards in your trash, ＜De-Digivolve 2＞ 1 of your opponent's Digimon.
//!   [All Turns] When this Digimon would leave the battle area other than by battle, place 1
//!     [Seven Great Demon Lords] trait card from your trash as the bottom digivolution card of your
//!     [Gate of Deadly Sins] in the breeding area.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3791 ("other than by battle" = trash NOT via a battle, return to hand/deck, moved to
//!   security, moved to breeding, or placed under another card); Q3792 (can't place THIS Digimon
//!   itself under the Gate — it isn't in the trash yet when the would-leave fires).
//!
//! Boxes (whole-card ownership):
//! - `properties: &[Property::Rush]` — the printed ＜Rush＞ icon.
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]`: trash the top 4, then read the resulting trash;
//!   at ≥10, ＜De-Digivolve 2＞ 1 opponent Digimon.
//! - effect[2] `[All Turns]` would-leave-not-by-battle → the SHARED `demon_lord_leave_to_gate`
//!   helper (`When::WouldLeaveSelf`, runs ops but does NOT prevent — the Digimon still leaves,
//!   Q3792): place 1 [Seven Great Demon Lords] card from your trash as the bottom digivolution card
//!   of your [Gate of Deadly Sins] in breeding.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_056::DEDIGIVOLVE_PICK;

/// `[On Play]`/`[When Digivolving]`: mill first, then read the trash it produced.
fn on_play_when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck { player: p, n: 4 }],
        move |ctx, _applied| {
            if ctx.game.trash_len(p) >= 10
                && let Some(iid) =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
            {
                return Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 2 }]));
            }
            Ok(Outcome::Nothing)
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-056",
    name: "ベルゼブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    // Printed "Purple/Black Lv.5 cost 3" = §4-24 colour OR → two single-colour lines (a source that is
    // purple OR black qualifies). `DigivolveReq.colors` is AND-all, so `&[Purple,Black]` would wrongly
    // require BOTH colours.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    properties: &[Property::Rush],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the top 4 cards of your deck. Then, if you have 10 or more cards in your trash, ＜De-Digivolve 2＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】自分のデッキの上から4枚破棄する。その後、自分のトラッシュが10枚以上なら、相手のデジモン1体を≪退化2≫。",
                "【登場時】【進化時】從我方卡組最上面廢除4張卡片。之後，若我方廢卡區的卡片10張以上，將對方1隻數碼寶貝《退化2》。",
                "【登场时】【进化时】丢弃我方卡组最上方的4张卡牌。此后，若我方的废弃区中有10张或更多卡牌，则将对方的1只数码宝贝《退化2》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by battle, place 1 [Seven Great Demon Lords] trait card from your trash as the bottom digivolution card of your [Gate of Deadly Sins] in the breeding area.",
                "【お互いのターン】このデジモンがバトル以外でバトルエリアを離れるとき、自分のトラッシュから、特徴に「七大魔王」を持つカード1枚を育成エリアの自分の「大罪の門」の進化元の下に置く。",
                "【雙方回合】此數碼寶貝因對戰以外的原因離開戰鬥區時，從我方廢卡區中，將1張擁有「七大魔王」特徵的卡片放置在我方育成區「大罪之門」的進化元下面。",
                "【双方的回合】当此数码宝贝因战斗以外的方式将要离开战斗区时，从我方的废弃区中，将1张拥有“七大魔王”特征的卡牌置于我方养成区中“大罪之门”的进化源最下方。",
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
                run: |ctx| on_play_when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_digivolving(ctx),
            },
        ),
        // [All Turns] would-leave (not by battle) → place SGDL under [Gate of Deadly Sins] (shared).
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    demon_lord_leave_to_gate(
                        ctx,
                        &crate::card_query::catalog::ex6_056::NAME_EXACT_1,
                        &crate::card_query::catalog::ex6_056::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        // A single-PURPLE Lv.5 source: satisfies the §4-24 colour-OR digivolve line (purple OR black).
        // Kept single-colour so the digivolve test is revert-sensitive — an AND `&[Purple,Black]` line
        // would reject this purple-only source.
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static MILL: CardDef = CardDef {
        number: "T-MILL",
        name: "Millmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Seven Great Demon Lords] card in the trash (the Gate-placement candidate).
    static SGDL: CardDef = CardDef {
        number: "T-SGDL",
        name: "Demonlordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static GATE: CardDef = CardDef {
        number: "T-GATE",
        name: "大罪の門",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    // A [Main] helper that deletes iid 1 — a leave "other than by battle".
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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

    // [On Play] (effect index 0): the same mill-4-then-＜De-Digivolve 2＞ body off a from-hand play.
    #[test]
    fn on_play_mill4_then_dedigivolve_at_ten_trash() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL, &OPP]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX6-056".into()];
        g.players[0].deck = vec!["T-MILL".into(); 8];
        g.players[0].trash = vec!["T-MILL".into(); 6]; // 6 + 4 = 10 → the gate opens
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP", "T-OPP", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![10]),
                // §16-12: declare the full peel — what the engine used to do on its own.
                Answer::Number(2),
            ],
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 4, "the top 4 were milled");
        assert_eq!(c.players[0].trash.len(), 10, "…into the trash");
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "＜De-Digivolve 2＞ stripped both digivolution cards"
        );
        assert_eq!(c.memory, 10 - 11, "the printed play cost was paid");
    }

    // [All Turns] would-leave (effect index 2) END-TO-END: an effect deletion (not a battle) places
    // an SGDL from the trash under the [Gate of Deadly Sins] in the breeding area.
    #[test]
    fn effect_deletion_places_sgdl_under_the_gate() {
        let reg = Registry::new(vec![&CARD, &SGDL, &GATE, &DELETER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-056"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[0].breeding.push(inst(2, &["T-GATE"]));
        g.players[0].trash = vec!["T-SGDL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 9 },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Beelzemon left the battle area"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-SGDL".to_string(), "T-GATE".to_string()]),
            "the trash SGDL became the Gate's BOTTOM digivolution card"
        );
    }

    // [When Digivolving]: trash top 4; with 6 already in trash → 10 total ⇒ ＜De-Digivolve 2＞ fires.
    #[test]
    fn mill4_then_dedigivolve_at_ten_trash() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX6-056".into()];
        g.players[0].deck = vec!["T-MILL".into(); 8];
        g.players[0].trash = vec!["T-MILL".into(); 6]; // 6 + 4 = 10 → gate opens
        // An opponent Digimon with 2 digivolution cards to strip.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP", "T-OPP", "T-OPP"]));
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
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(e.game().players[0].trash.len(), 10, "mill resolved first");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.len() >= 10,
            "the top 4 were milled into the trash"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert_eq!(
            opp.stack().len(),
            1,
            "＜De-Digivolve 2＞ stripped both digivolution cards"
        );
    }

    // [When Digivolving]: below 10 trash after the mill → NO De-Digivolve offered.
    #[test]
    fn mill4_no_dedigivolve_below_ten_trash() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX6-056".into()];
        g.players[0].deck = vec!["T-MILL".into(); 8];
        g.players[0].trash = vec!["T-MILL".into(); 2]; // 2 + 4 = 6 → gate stays closed
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP", "T-OPP", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "no gate → no pick");
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert_eq!(
            opp.stack().len(),
            3,
            "the opponent Digimon keeps its digivolution cards"
        );
    }

    // [All Turns] would-leave (not by battle): an effect bounce places an SGDL under the Gate.
    #[test]
    fn would_leave_places_sgdl_under_gate() {
        let reg = Registry::new(vec![&CARD, &SGDL, &GATE]);
        let answers = [Answer::Indices(vec![0])];
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-056"]));
        g.players[0].breeding.push(inst(2, &["T-GATE"]));
        g.players[0].trash = vec!["T-SGDL".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1), // self_iid = the leaving Beelzemon
            Some("EX6-056".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false, // an effect bounce — NOT a battle
                kind: LeaveKind::default(),
            },
            When::WouldLeaveSelf,
            None,
            None,
            None,
            &answers,
            0,
        );
        match demon_lord_leave_to_gate(
            &ctx,
            &crate::card_query::catalog::ex6_056::NAME_EXACT_1,
            &crate::card_query::catalog::ex6_056::TRAIT_EXACT_1,
        )
        .expect("no pause")
        {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|op| matches!(&(op), crate::OpData::PlaceTrashCardsUnder {
                        host: expected_instance_0,
                        below_top: false,
                        ..
                    } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
                "places the SGDL as the bottom digivolution card of the Gate, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // The would-leave box does NOTHING on a battle deletion ("other than by battle").
    #[test]
    fn would_leave_skips_battle_deletion() {
        let reg = Registry::new(vec![&CARD, &SGDL, &GATE]);
        let no_answers: [Answer; 0] = [];
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-056"]));
        g.players[0].breeding.push(inst(2, &["T-GATE"]));
        g.players[0].trash = vec!["T-SGDL".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1), // self_iid = the leaving Beelzemon
            Some("EX6-056".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: None,
                battle: true, // a battle deletion → skipped
                kind: LeaveKind::default(),
            },
            When::WouldLeaveSelf,
            None,
            None,
            None,
            &no_answers,
            0,
        );
        assert!(
            matches!(
                demon_lord_leave_to_gate(
                    &ctx,
                    &crate::card_query::catalog::ex6_056::NAME_EXACT_1,
                    &crate::card_query::catalog::ex6_056::TRAIT_EXACT_1
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a battle deletion does not trigger the Gate placement"
        );
    }
}
