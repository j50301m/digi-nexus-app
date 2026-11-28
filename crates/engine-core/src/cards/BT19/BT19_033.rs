//! BT19-033 Dorulumon（ドルルモン） — Digimon / Yellow·Green / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Beast]·[Xros Heart].
//! Digivolve: Yellow Lv.3: Cost 3 / Green Lv.3: Cost 3 (the two single-colour OR lines of the printed
//!   "Yellow/Green" cost-area requirement, §4-24 — NEVER one `&[Yellow,Green]` AND line).
//! [Effect]
//!   [On Play] This Digimon may digivolve into [JaegerDorulumon] under your Tamers without paying the
//!     cost.
//!   [On Deletion] ＜Save＞
//! [Inherited] [Your Turn] This Digimon with the [Xros Heart] trait gains ＜Piercing＞.
//! [Security] (none)

use crate::card_query::catalog::bt19_033 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_033::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt19_033::DIGIVOLVE_PICK;

// Inherited [Your Turn] ＜Piercing＞ while the carrier's top has the [Xros Heart] trait.
fn xros_heart_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt19_033::TRAIT_EXACT_1.matches(&d))
}

// [On Play]: this Digimon may digivolve into a [JaegerDorulumon] under one of your Tamers for free.
fn on_play_digivolve_into_jaeger(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [JaegerDorulumon] stored under a face-up Tamer whose digivolution line accepts THIS Digimon.
    let locations = ctx.under_tamer_digivolution_candidates(&me, |d| {
        query::NAME_EXACT_JAEGERDORULUMON.matches(&d)
    });
    if locations.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(card) = ctx
            .choose_under_locations_prompt(&locations, (1, 1), &DIGIVOLVE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DigivolveFromUnderTamer {
            target: me,
            card,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-033",
    name: "ドルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::XROS_HEART],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: xros_heart_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞",
                "【消滅時】≪セーブ≫",
                "【消滅時】《儲存》",
                "【消灭时】《保存》",
            ),
        },
        EffectText {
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
                "[On Play] This Digimon may digivolve into [JaegerDorulumon] under your Tamers without paying the cost.",
                "【登場時】このデジモンを自分のテイマーの下の「イェーガードルルモン」にコストを支払わずに進化できる。",
                "【登場時】此數碼寶貝不需耗費消耗值即可進化成我方馴獸師下面的「獵兵多魯路獸」。",
                "【登场时】可以不支付费用将此数码宝贝进化成我方驯兽师下方的“猎兵多鲁路兽”。",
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
                run: |ctx| on_play_digivolve_into_jaeger(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| common::save_on_deletion(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // JaegerDorulumon: special-digivolve from a Lv.4 [Xros Heart] (treat-as-[Dorulumon]); the test
    // only needs a line that accepts Dorulumon's Lv.4 [Xros Heart] top.
    static JAEGER: CardDef = CardDef {
        number: "T-JAE",
        name: "イェーガードルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_digivolve_lines_are_single_colour() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
    }

    #[test]
    fn inherited_piercing_only_with_xros_heart_carrier() {
        let reg = Registry::new(vec![&CARD, &JAEGER, &SRC]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 30;
        // Carrier top = JaegerDorulumon ([Xros Heart]) → ＜Piercing＞ live; Dorulumon buried.
        g.players[0].battle.push(inst(1, &["BT19-033", "T-JAE"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "carrier with [Xros Heart] gains inherited ＜Piercing＞ on your turn"
        );
        // Carrier top = SRC (no [Xros Heart]) → no ＜Piercing＞.
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(2, &["BT19-033", "T-SRC"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "no [Xros Heart] on the carrier → no ＜Piercing＞"
        );
    }

    // [On Play] (fires on a hard play from hand): digivolve the just-played Dorulumon into a
    // JaegerDorulumon stored under the Tamer, for free.
    #[test]
    fn on_play_digivolves_into_jaeger_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &JAEGER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5; // covers Dorulumon's play cost 4
        g.next_iid = 30; // the played Dorulumon takes iid 30
        g.players[0].battle.push(inst(2, &["T-JAE", "T-TAM"])); // JaegerDorulumon UNDER the Tamer
        g.players[0].hand = vec!["BT19-033".into()];
        g.players[0].deck = vec!["T-SRC".into(), "T-SRC".into()]; // §8-1-3 draw on the follow-up digivolve
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        let c = e.committed();
        // The played Dorivolumon (iid 30) digivolved into JaegerDorulumon, free, from under the Tamer.
        let stack = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .expect("the played stack");
        assert_eq!(
            stack.stack_top().map(String::as_str),
            Some("T-JAE"),
            "Dorulumon digivolved into JaegerDorulumon (free, from under the Tamer)"
        );
        // The Tamer no longer carries JaegerDorulumon.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(tamer.stack().len(), 1);
    }

    // [On Deletion] ＜Save＞: an opponent effect deletes Dorulumon → may place it under a Tamer.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        static OPP_DELETE: CardDef = CardDef {
            number: "T-OD",
            name: "OppDelmon",
            card_type: CardType::Option,
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP_DELETE, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-033"])); // Dorulumon, the deletion target
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer to save under
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // accept ＜Save＞
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT19-033"),
            "Dorulumon saved under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-033"),
            "left the trash (saved)"
        );
    }
}
