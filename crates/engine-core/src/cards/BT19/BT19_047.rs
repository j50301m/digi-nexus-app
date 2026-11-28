//! BT19-047 Ballistamon（バリスタモン） — Digimon / Green·Black / Lv.4 / DP 4000 / play 4 / Champion / Vaccine /
//!   [Machine]·[Xros Heart].
//! Digivolve: Green Lv.3: Cost 3 / Black Lv.3: Cost 3 (the two single-colour OR lines of the printed
//!   "Green/Black" cost-area requirement, §4-24 — NEVER one `&[Green,Black]` AND line).
//! [Effect]
//!   [On Play] This Digimon may digivolve into [AtlurBallistamon] under your Tamers without paying the
//!     cost.
//!   [On Deletion] ＜Save＞
//! [Inherited] [Opponent's Turn] This Digimon with the [Xros Heart] trait gains ＜Blocker＞.
//! [Security] (none)

use crate::card_query::catalog::bt19_047 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_047::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt19_047::DIGIVOLVE_PICK;

// Inherited [Opponent's Turn] ＜Blocker＞ while the carrier's top has the [Xros Heart] trait.
fn xros_heart_blocker_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt19_047::TRAIT_EXACT_1.matches(&d))
}

// [On Play]: this Digimon may digivolve into an [AtlurBallistamon] under one of your Tamers for free.
fn on_play_digivolve_into_atlur(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [AtlurBallistamon] stored under a face-up Tamer whose digivolution line accepts THIS Digimon.
    let locations = ctx.under_tamer_digivolution_candidates(&me, |d| {
        query::NAME_EXACT_ATLURBALLISTAMON.matches(&d)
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
    number: "BT19-047",
    name: "バリスタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::XROS_HEART],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: xros_heart_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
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
                "[On Play] This Digimon may digivolve into [AtlurBallistamon] under your Tamers without paying the cost.",
                "【登場時】このデジモンを自分のテイマーの下の「アトラーバリスタモン」にコストを支払わずに進化できる。",
                "【登場時】此數碼寶貝不需耗費消耗值即可進化成我方馴獸師下面的「超弩炮獸」。",
                "【登场时】可以不支付费用将此数码宝贝进化成我方驯兽师下方的“阿特拉弩炮兽”。",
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
                run: |ctx| on_play_digivolve_into_atlur(ctx),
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
    // AtlurBallistamon: special-digivolve from a Lv.4 [Xros Heart] (treat-as-[Ballistamon]); the test
    // only needs a line that accepts Ballistamon's Lv.4 [Xros Heart] top.
    static ATLUR: CardDef = CardDef {
        number: "T-ATL",
        name: "アトラーバリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::XROS_HEART],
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
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
    }

    // Inherited ＜Blocker＞ is live only on the opponent's turn AND only with an [Xros Heart] carrier.
    #[test]
    fn inherited_blocker_opp_turn_with_xros_heart() {
        let reg = Registry::new(vec![&CARD, &ATLUR, &SRC]);
        let mut g = Game::new();
        g.next_iid = 30;
        // Carrier top = AtlurBallistamon ([Xros Heart]); Ballistamon buried.
        g.players[0].battle.push(inst(1, &["BT19-047", "T-ATL"]));
        g.turn = 1; // [Opponent's Turn] relative to p0
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "carrier with [Xros Heart] gains inherited ＜Blocker＞ on the opponent's turn"
        );
        g.turn = 0; // own turn → off
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Opponent's Turn] only"
        );
        // Carrier top = SRC (no [Xros Heart]) → no ＜Blocker＞ even on the opponent's turn.
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(2, &["BT19-047", "T-SRC"]));
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "no [Xros Heart] on the carrier → no ＜Blocker＞"
        );
    }

    // [On Play]: digivolve the just-played Ballistamon into an AtlurBallistamon under the Tamer, free.
    #[test]
    fn on_play_digivolves_into_atlur_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &ATLUR, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5; // covers Ballistamon's play cost 4
        g.next_iid = 30; // the played Ballistamon takes iid 30
        g.players[0].battle.push(inst(2, &["T-ATL", "T-TAM"])); // AtlurBallistamon UNDER the Tamer
        g.players[0].hand = vec!["BT19-047".into()];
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
        let stack = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .expect("the played stack");
        assert_eq!(
            stack.stack_top().map(String::as_str),
            Some("T-ATL"),
            "Ballistamon digivolved into AtlurBallistamon (free, from under the Tamer)"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            1,
            "the Tamer no longer carries AtlurBallistamon"
        );
    }

    // [On Deletion] ＜Save＞: an opponent effect deletes Ballistamon → may place it under a Tamer.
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
        g.players[0].battle.push(inst(1, &["BT19-047"])); // Ballistamon, the deletion target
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
            tamer.stack().iter().any(|x| x == "BT19-047"),
            "Ballistamon saved under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-047"),
            "left the trash (saved)"
        );
    }
}
