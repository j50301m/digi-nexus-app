//! BT13-008 Agumon（アグモン） — digimon / red·yellow / Lv.3 / DP 2000 / play 3 / Rookie / Vaccine / [Dinosaur].
//! Digivolve: colors red·yellow; cost 1; level 2.
//! Effect: [特殊進化] 〔進化〕「コロモン」から0
//! 【メイン】[ターンに1回]このターンの間、自分の「大門大」1体はデジモン・DP3000としても扱い、進化できない。
//! Inherited: 【自分のターン】[ターンに1回]赤か黄の自分のテイマーがレストしたとき、DP3000以下の相手のデジモン1体を消滅できる。
//! Security: (none)

use crate::card_query::catalog::bt13_008 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_008::DELETE_GATE;
use crate::decision::prompt::catalog::bt13_008::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_008::TREAT_PICK;

// [Main][OPT]: 1 of your [Marcus Damon]s is also treated as a 3000 DP Digimon that can't digivolve.
fn main_treat_marcus(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // [Marcus Damon] Tamers on YOUR field. `Filter` is Digimon-only (excludes Tamers), so scan the
    // controller's battle area directly for a Tamer top named [Marcus Damon].
    let marcus: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|i| i.iid())
        .collect();
    if marcus.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(tamer) = ctx
        .pick_from_iids_prompt(marcus, 1, 1, &TREAT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TreatTamerAsDigimon {
        iid: tamer,
        dp: 3000,
        duration: Duration::ThisTurn,
    }]))
}

// Inherited [Your Turn][OPT]: when one of your red/yellow Tamers becomes suspended, you may delete
// 1 opponent Digimon with 3000 DP or less.
fn inherited_on_tamer_suspended(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_tamer
            && (m.facts.colors.contains(&Color::Red) || m.facts.colors.contains(&Color::Yellow))
    }) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-008",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Koromon] (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("コロモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main][Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main][Once Per Turn] For the turn, 1 of your [Marcus Damon]s is also treated as a 3000 DP Digimon and can't digivolve.",
                "【メイン】[ターンに1回]このターンの間、自分の「大門大」1体はデジモン・DP3000としても扱い、進化できない。",
                "【主要】［每回合1次］此回合內，我方1隻「大門大」可視為數碼寶貝・DP3000，無法進化。",
                "【主要】[每回合1次]本回合中，我方场上的1张“大门大”也视为数码宝贝·DP3000，无法进化。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your red or yellow Tamers becomes suspended, you may delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【自分のターン】[ターンに1回]赤か黄の自分のテイマーがレストしたとき、DP3000以下の相手のデジモン1体を消滅できる。",
                "【我方回合】［每回合1次］我方紅色或黃色馴獸師休息時，可以消滅對方1隻DP值3000以下的數碼寶貝。",
                "【我方的回合】[每回合1次]当我方的红色或黄色驯兽师转换为休息状态时，可以消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| main_treat_marcus(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_tamer_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MARCUS: CardDef = CardDef {
        number: "T-MARC",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static KOROMON: CardDef = CardDef {
        number: "T-KORO",
        name: "コロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        form: Form::InTraining,
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main][OPT]: treat a [Marcus Damon] as a 3000 DP Digimon (it gains DP + can't digivolve).
    #[test]
    fn main_treats_marcus_as_digimon() {
        let reg = Registry::new(vec![&CARD, &MARCUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-008"])); // Agumon (the activating Digimon)
        g.players[0].battle.push(inst(2, &["T-MARC"])); // a Marcus Damon Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Marcus is now treated as a 3000 DP Digimon — surfaced as effective DP (a Tamer has no
        // printed DP, so a non-zero effective DP proves the treat-as marker applied).
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000,
            "Marcus treated as a 3000 DP Digimon"
        );
    }

    // Special digivolve [Digivolve] 0 from [Koromon]: a Koromon source can digivolve for cost 0.
    #[test]
    fn special_digivolve_from_koromon_costs_zero() {
        let reg = Registry::new(vec![&CARD, &KOROMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // cost 0 line: a 0-memory player can still do it
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-KORO"])); // a Koromon source
        g.players[0].hand = vec!["BT13-008".into()];
        g.players[0].deck = vec!["T-KORO".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // KOROMON (Red Lv.2) now also satisfies the split Red colour line (cost 1), so
        // the FIRST decision is a cost `ChooseMode` — pick index 0 (cost 0, the sorted-distinct
        // costs are [0, 1]), keeping this test's "the digivolve was free" framing (memory stays 0).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let agu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source instance");
        assert_eq!(
            agu.stack_top().map(String::as_str),
            Some("BT13-008"),
            "digivolved into Agumon"
        );
        assert_eq!(c.memory, 0, "the [Koromon] line cost 0");
    }

    // Inherited [Your Turn][OPT]: a red/yellow Tamer becoming suspended deletes an opp ≤3000.
    #[test]
    fn inherited_deletes_on_tamer_suspended() {
        // A test-only Tamer with an [On Play] that suspends itself (to trigger WhenSuspended).
        fn suspend_self(ctx: &Ctx) -> RunResult {
            match ctx.self_iid.clone() {
                Some(me) => Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: me,
                }])),
                None => Ok(crate::OutcomeData::Nothing),
            }
        }
        static SUSP_TAMER: CardDef = CardDef {
            number: "T-ST",
            name: "Suspendmon",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| suspend_self(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SUSP_TAMER, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Agumon buried under a host → its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT13-008", "T-MARC"]));
        g.players[0].hand = vec!["T-ST".into()];
        g.players[1].battle.push(inst(10, &["T-OS"])); // a ≤3000 opp to delete
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the self-suspending Tamer
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 opp deleted on Tamer suspend"
        );
    }
}
