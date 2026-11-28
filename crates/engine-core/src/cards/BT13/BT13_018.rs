//! BT13-018 ShineGreymon（シャイングレイモン） — Digimon / Red,Yellow / Lv.6 / DP 12000 / play 12 /
//!   digivolve Red,Yellow 4 from Lv.5
//! Traits: Light Dragon · Form Mega · Attribute Vaccine
//! [Special Digivolution Condition] [Digivolve] 3 from Lv.5 w/[RizeGreymon] in name
//! [Effect]
//!   [Start of Your Main Phase][When Digivolving] Until the end of your opponent's turn, 1 of your
//!     [Marcus Damon]s is also treated as a 3000 DP Digimon, can't digivolve, and gains ＜Blocker＞.
//!   [All Turns][Once Per Turn] When one of your red or yellow Tamers becomes suspended, 1 of your
//!     opponent's Digimon gets -6000 DP for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2276/Q5986-5991 — a treated-as-Digimon Tamer is BOTH a Digimon and a Tamer; if played
//!   this turn it still can't attack this turn. The treat-DP +
//!   ＜Blocker＞ rider share the SAME duration (until end of opponent's turn).

use crate::card_query::catalog::bt13_018 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_018::MINUS_PICK;
use crate::decision::prompt::catalog::bt13_018::TREAT_PICK;

/// [Start of Your Main Phase]/[When Digivolving]: treat 1 of your [Marcus Damon] Tamers as a
/// 3000 DP Digimon (can't digivolve) + ＜Blocker＞, until the end of the opponent's turn.
fn treat_marcus(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    // Candidate [Marcus Damon] Tamers on your field.
    let cands: Vec<Iid> = ctx
        .game
        .battle(me)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|inst| inst.iid())
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TREAT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::TreatTamerAsDigimon {
            iid: iid.clone(),
            dp: 3000,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Blocker,
            duration: dur,
        },
    ]))
}

/// [All Turns][Once Per Turn]: when one of your red OR yellow Tamers becomes suspended, give 1
/// opponent Digimon -6000 DP for the turn.
fn red_yellow_tamer_suspended(ctx: &Ctx) -> RunResult {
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
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &MINUS_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -6000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-018",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Digivolve 3 from Lv.5 w/[RizeGreymon] in name.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ライズグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase][When Digivolving]",
                "【自分のメインフェイズ開始時】【進化時】",
                "【我方主要階段開始時】【進化時】",
                "【我方的主要阶段开始时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase][When Digivolving] Until the end of your opponent's turn, 1 of your [Marcus Damon]s is also treated as a 3000 DP Digimon, can't digivolve, and gains ＜Blocker＞.",
                "【自分のメインフェイズ開始時】【進化時】次の相手のターン終了まで、自分の「大門大」1体はデジモン・DP3000としても扱い、進化できず、≪ブロッカー≫を得る。",
                "【我方主要階段開始時】【進化時】在下一個對方回合結束前，我方1隻「大門大」可視為數碼寶貝・DP3000，無法進化，獲得《格擋》。",
                "【我方的主要阶段开始时】【进化时】直到下个对方的回合结束为止，我方场上的1张“大门大”也视为数码宝贝·DP3000，无法进化，并获得《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your red or yellow Tamers becomes suspended, 1 of your opponent's Digimon gets -6000 DP for the turn.",
                "【お互いのターン】[ターンに1回]赤か黄の自分のテイマーがレストしたとき、このターンの間、相手のデジモン1体をDP-6000。",
                "【雙方回合】［每回合1次］我方紅色或黃色馴獸師休息時，在這個回合，對方1隻數碼寶貝的DP值-6000。",
                "【双方的回合】[每回合1次]当我方的红色或黄色驯兽师转换为休息状态时，本回合中，对方1只数码宝贝的DP-6000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| treat_marcus(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| treat_marcus(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| red_yellow_tamer_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MARCUS: CardDef = CardDef {
        number: "T-MAR",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RIZE: CardDef = CardDef {
        number: "T-RIZE",
        name: "ライズグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] suspends the Tamer at iid 1.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [When Digivolving]: digivolve ShineGreymon onto RizeGreymon (the special line) → treat Marcus
    // as a 3000-DP Blocker that can't digivolve.
    #[test]
    fn digivolving_treats_marcus_as_blocker_digimon() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &RIZE]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-018".into()];
        g.players[0].battle.push(inst(1, &["T-MAR"])); // the Marcus Tamer (iid 1)
        g.players[0].battle.push(inst(2, &["T-RIZE"])); // a RizeGreymon source (special line, cost 3)
        g.players[0].deck = vec!["T-RIZE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // the Marcus
                // RIZE (Red Lv.5) now satisfies both the split Red colour line (cost 4)
                // and the named [RizeGreymon] line (cost 3) — pick the cheaper (index 0 of [3, 4])
                // to keep this test's "special line, cost 3" framing.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            3000,
            "Marcus treated as a 3000-DP Digimon"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "Marcus gains ＜Blocker＞"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
            "can't digivolve"
        );
    }

    // [Start of Your Main Phase] (box #0, not [When Digivolving]'s #1): p1 passes, opening p0's
    // Main phase — the box fires there instead of from a digivolve.
    #[test]
    fn start_of_main_treats_marcus_as_blocker_digimon() {
        let reg = Registry::new(vec![&CARD, &MARCUS]);
        let mut g = game();
        g.turn = 1; // p1's turn — passing opens p0's turn
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["BT13-018"]));
        g.players[0].battle.push(inst(2, &["T-MAR"])); // the Marcus Tamer
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[0].deck = vec!["T-MAR".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[Answer::Iids(vec![2])]);
        let c = e.committed();
        assert_eq!(c.turn, 0, "the turn handed over to p0");
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000,
            "Marcus treated as a 3000-DP Digimon"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "Marcus gains ＜Blocker＞"
        );
    }

    // [All Turns][Once Per Turn]: a red/yellow Tamer becomes suspended → 1 opp Digimon -6000.
    #[test]
    fn red_yellow_tamer_suspend_minus_6000() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &OPP, &SUSPENDER, &RIZE]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-MAR"])); // red/yellow Tamer (the suspend target)
        g.players[0].battle.push(inst(2, &["T-RIZE", "BT13-018"])); // ShineGreymon on top, carrying the reactor
        g.players[0].battle.push(inst(3, &["T-SUS"])); // the suspender
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            10000 - 6000,
            "opp Digimon -6000"
        );
    }
}
