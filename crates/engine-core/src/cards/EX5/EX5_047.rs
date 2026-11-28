//! EX5-047 Leomon（レオモン） — Digimon / Black·Green / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Beastkin].
//! Digivolve: Black·Green Lv.3: Cost 3 (§4-24 dump row `["black","green"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] [Elecmon]/[Liollmon]: Cost 2.
//! [Effect]
//!   [When Attacking] This Digimon may digivolve into a Digimon card with [Leomon] in its name in
//!     your hand with the digivolution cost reduced by 1.
//! [Inherited]
//!   [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//!
//! References: Q3594, §16-12, §2-3-1-2.

use crate::card_query::catalog::ex5_047 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_047::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex5_047::DV_GATE;
use crate::decision::prompt::catalog::ex5_047::DV_TARGET_PICK;

/// "a Digimon card with [Leomon] in its name" — a name-substring match (alias-aware).
fn leomon_named(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_LEOMON.matches(&d)
}

/// `[When Attacking]`: this Digimon may digivolve into a [Leomon]-named hand card for its line cost
/// minus 1 (Q3594: requirements NOT ignored).
fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Q3594: reqs NOT ignored — the target must be a [Leomon]-named Digimon whose printed line
    // accepts THIS Digimon.
    let valid_targets: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 1 },
        leomon_named,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if valid_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = valid_targets
            .iter()
            .filter_map(|&hi| ctx.game.own_hand().get(hi).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DV_TARGET_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = valid_targets.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::ex5_047::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[On Deletion]`: ＜De-Digivolve 1＞ 1 chosen opponent Digimon.
fn inherited_on_deletion_dedigivolve(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-047",
    name: "レオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed "Black·Green Lv.3 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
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
        // [Special Digivolution Condition] [Elecmon]/[Liollmon]: Cost 2 (two bare-bracket names).
        DigivolveReq {
            name_exact: Some("エレキモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("レオルモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を≪退化1≫。",
                "【消滅時】將對方1隻數碼寶貝《退化1》。",
                "【消灭时】将对方的1只数码宝贝《退化1》。",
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
                "[When Attacking] This Digimon may digivolve into a Digimon card with [Leomon] in its name in your hand with the digivolution cost reduced by 1.",
                "【アタック時】このデジモンを自分の手札の名称に「レオモン」を含むデジモンカードに支払う進化コスト-1で進化できる。",
                "【攻擊時】此數碼寶貝可耗費進化消耗值-1進化成我方手牌中名稱包含「獅子獸」的數碼寶貝卡。",
                "【攻击时】可以将此数码宝贝以需支付的进化费用-1进化成我方手牌中的名称中包含“狮子兽”的数码宝贝卡牌。",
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
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Leomon]-named hand target whose printed line accepts a Lv.4 Black source (cost 4).
    static GRAPLEOMON: CardDef = CardDef {
        number: "T-GRAP",
        name: "グラップレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_shape() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("エレキモン") && d.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("レオルモン") && d.cost == 2)
        );
        assert!(
            CARD.digivolve.iter().all(|d| d.colors.len() <= 1),
            "no AND colour line"
        );
        assert!(
            test_name_contains(&CARD, "レオモン"),
            "Leomon's own name contains [Leomon]"
        );
    }

    // [When Attacking]: Leomon digivolves into a hand [Leomon]-named card for its line cost − 1
    // (4 − 1 = 3); this payment carries the reduction.
    #[test]
    fn attack_digivolves_into_leomon_hand_card_discounted() {
        let reg = Registry::new(vec![&CARD, &GRAPLEOMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        let mut atk = inst(1, &["EX5-047"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-GRAP".into()];
        g.players[0].deck = vec!["T-FOE".into(), "T-FOE".into()]; // §8-1-3 draw
        g.players[1].security = vec!["T-FOE".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            top.stack(),
            vec!["EX5-047", "T-GRAP"],
            "digivolved into the hand [Leomon]-named card"
        );
        assert_eq!(c.memory, before - 3, "cost 4 reduced by 1 → 3 paid");
    }

    // Inherited [On Deletion]: deleting the carrier ＜De-Digivolve 1＞s a chosen opponent Digimon.
    #[test]
    fn inherited_on_deletion_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &GRAPLEOMON, &DELETER, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        // iid 1: GrapLeomon over Leomon (Leomon buried → its inherited box live).
        g.players[0].battle.push(inst(1, &["EX5-047", "T-GRAP"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[1].battle.push(inst(10, &["T-OUND", "T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OUND"),
            "top dv-card trashed by ＜De-Digivolve＞"
        );
    }
}
