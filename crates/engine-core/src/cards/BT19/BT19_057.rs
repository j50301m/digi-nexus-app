//! BT19-057 Sparrowmon（スパロウモン） — Black/Purple Digimon / Lv.3 / DP 2000 / play cost 4 / Rookie / Data /
//!   [Avian]/[Twilight]/[Xros Heart].
//! Digivolve: Black/Purple Lv.2: Cost 1.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[Twilight]/[Xros Heart] trait: Cost 0
//!         [When Attacking] This Digimon may digivolve into [RaptorSparrowmon] under your Tamers
//!           without paying the cost.
//!         [On Deletion] ＜Save＞
//! Inherited: [Your Turn] This Digimon with the [Xros Heart] trait gains ＜Collision＞.
//! Security: (none)
//! Q&A:
//!   Q3117: when the [When Attacking] digivolves this into a [RaptorSparrowmon] WITH the [Xros Heart]
//!          trait, the inherited ＜Collision＞ activates — it is already active while the carrier is
//!          attacking. (Confirms the inherited grant reads the carrier's live top traits.)

use crate::card_query::catalog::bt19_057 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_057::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt19_057::DIGIVOLVE_PICK;

/// `[When Attacking]`: optionally digivolve this Sparrowmon INTO a [RaptorSparrowmon] stored under a
/// Tamer for cost 0 (the printed digivolution line must accept this Sparrowmon's top). BT19-008 idiom.
fn when_attacking_digivolve_into_raptor(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let locations = ctx.under_tamer_digivolution_candidates(&me, |d| {
        query::NAME_EXACT_RAPTORSPARROWMON.matches(&d)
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

/// inherited `[Your Turn]` ＜Collision＞ while the carrier has the [Xros Heart] trait (Q3117).
fn collision_while_xros_heart_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt19_057::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-057",
    name: "スパロウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed Black/Purple Lv.2 cost-1 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Twilight] OR [Xros Heart] trait: Cost 0 = TWO lines.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["トワイライト"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AVIAN,
        crate::TypeTrait::TWILIGHT,
        crate::TypeTrait::XROS_HEART,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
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
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon may digivolve into [RaptorSparrowmon] under your Tamers without paying the cost.",
                "【アタック時】このデジモンを自分のテイマーの下の「ラプタースパロウモン」にコストを支払わずに進化できる。",
                "【攻擊時】此數碼寶貝不需耗費消耗值即可進化成我方馴獸師下面的「猛禽麻雀獸」。",
                "【攻击时】可以不支付费用将此数码宝贝进化成我方驯兽师下方的“猛禽麻雀兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_digivolve_into_raptor(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: collision_while_xros_heart_condition,
            grants: &[Modifier::Keyword(Property::Collision)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [RaptorSparrowmon] whose digivolve line accepts a Lv.3 [Xros Heart] Sparrowmon (trait line, cost 2).
    static RAPTOR: CardDef = CardDef {
        number: "T-RAP",
        name: "ラプタースパロウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::XROS_HEART],
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "天野ネネ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_are_or_split_plus_two_special_trait_lines() {
        // Every colour-bearing line is single-colour (no AND `&[Black,Purple]`).
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
        // Two cost-0 trait lines: one [Twilight], one [Xros Heart] (separate OR lines, not one ANDed line).
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.cost == 0 && r.traits.len() == 1 && r.traits.contains(&"トワイライト"))
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.cost == 0 && r.traits.len() == 1 && r.traits.contains(&"クロスハート"))
        );
    }

    // [When Attacking]: an attacking Sparrowmon digivolves into a [RaptorSparrowmon] stored under a
    // Tamer for cost 0.
    #[test]
    fn when_attacking_digivolves_into_under_tamer_raptor() {
        let reg = Registry::new(vec![&CARD, &RAPTOR, &TAMER, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        // A Sparrowmon ([Xros Heart]) ready to attack.
        g.players[0].battle.push(inst(1, &["BT19-057"]));
        // A Tamer with a [RaptorSparrowmon] stored under it.
        g.players[0].battle.push(inst(2, &["T-RAP", "T-TAM"]));
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw for the digivolve
        let mut opp = inst(10, &["T-OPP"]);
        opp.suspended = true; // a legal Digimon attack target (§11-2-7-1)
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The attacking Sparrowmon became the source under RaptorSparrowmon.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RAP")
                    && i.stack().iter().any(|x| x == "BT19-057")),
            "Sparrowmon digivolved into the under-Tamer RaptorSparrowmon"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            1,
            "the RaptorSparrowmon left the Tamer's stack"
        );
    }

    // [On Deletion] ＜Save＞: a deleted Sparrowmon may be placed under a pre-existing Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's Sparrowmon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        let mut spar = inst(1, &["BT19-057"]);
        spar.suspended = true; // the attack target
        g.players[0].battle.push(spar);
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a pre-existing Tamer to ＜Save＞ under
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 3000 DP > 2000 → deletes Sparrowmon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(vec![
                    *options.first().expect("Tamer destination"),
                ])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT19-057"),
            "Sparrowmon ＜Save＞d under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-057"),
            "saved card not left in trash"
        );
    }

    // Inherited [Your Turn] ＜Collision＞: a buried Sparrowmon grants the [Xros Heart] carrier
    // ＜Collision＞ on your turn (Q3117), not on the opponent's, and not without [Xros Heart].
    #[test]
    fn inherited_collision_while_xros_heart() {
        let reg = Registry::new(vec![&CARD, &RAPTOR, &FILLER]);
        let mut g = Game::new();
        g.next_iid = 30;
        // top = RaptorSparrowmon ([Xros Heart]), under = Sparrowmon → ＜Collision＞ on your turn.
        g.players[0].battle.push(inst(1, &["BT19-057", "T-RAP"]));
        g.turn = 0;
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "[Xros Heart] top → ＜Collision＞"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Collision),
            "[Your Turn] only — not on the opponent's turn"
        );
        // top = a NON-[Xros Heart] Digimon → no grant even on your turn.
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(2, &["BT19-057", "T-FILL"]));
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Collision),
            "carrier lacking [Xros Heart] → no ＜Collision＞"
        );
    }
}
