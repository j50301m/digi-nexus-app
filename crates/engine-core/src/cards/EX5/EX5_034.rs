//! EX5-034 BanchoLeomon（バンチョーレオモン） — Digimon / Yellow·Green / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Beastkin]·[Boss].
//! Digivolve: Yellow·Green Lv.5: Cost 4 (§4-24 dump row `["yellow","green"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] Lv.5 w/[Leomon] in name: Cost 3.
//! [Effect]
//!   When this card would be played from the hand, if there're 6 or fewer total cards in both
//!     players' security stacks, reduce the play cost by 5.
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.
//!   [All Turns] [Once Per Turn] When a Digimon becomes suspended, you may have 1 of your opponent's
//!     Digimon get -4000 DP and gain ＜Security A. -1＞ until the end of their turn.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3600, §7-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_034::DEBUFF_GATE;
use crate::decision::prompt::catalog::ex5_034::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex5_034::SUSPEND_PICK;

/// `When::WouldBePlayed` (self-card hand window): if ≤6 total security, reduce the play cost by 5.
fn would_be_played_discount(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != CARD.number {
        return Ok(Outcome::Nothing);
    }
    let total_security: usize = (0..2usize)
        .map(|__seat| ctx.game.security_len(__seat))
        .sum();
    if total_security > 6 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play]`/`[When Digivolving]`: suspend 1 of your opponent's Digimon.
fn suspend_one_opponent(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Suspend { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[All Turns][Once Per Turn]` (`When::WhenSuspended`, either side): you may have 1 opponent Digimon
/// get -4000 DP and ＜Security A. -1＞ until the end of their turn.
fn any_suspended_debuff(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Skip the whole "you may" clause when there is no candidate.
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DEBUFF_GATE, |ctx| {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        let dur = until_their_turn_end(ctx);
        Ok(Outcome::Sequence(vec![
            Op::ModifyDp {
                iid: target.clone(),
                delta: -4000,
                duration: dur.clone(),
            },
            Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::SecurityAttack(-1),
                duration: dur,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-034",
    name: "バンチョーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed "Yellow·Green Lv.5 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Leomon] in name: Cost 3 (name-CONTAINS, §2-3-1-3).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("レオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::BOSS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Suspend 1 of your opponent’s Digimon.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a Digimon becomes suspended, you may have 1 of your opponent's Digimon get -4000 DP and gain ＜Security A. -1＞ until the end of their turn.",
                "【お互いのターン】［ターンに1回］デジモンがレストしたとき、相手のターン終了まで、相手のデジモン1体をDP-4000し、≪Sアタック-1≫を与えることができる。",
                "【雙方回合】［每回合1次］數碼寶貝休息時，在對方回合結束前，對方1隻數碼寶貝的DP值-4000，並可造成《S攻擊-1》。",
                "【双方的回合】[每回合1次]当数码宝贝转换为休息状态时，直到对方的回合结束为止，可以将对方1只数码宝贝的DP-4000，并给与其《安防攻击-1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played from the hand, if there're 6 or fewer total cards in both players' security stacks, reduce the play cost by 5.",
                "手札のこのカードを登場させるとき、お互いのセキュリティ合計が6枚以下なら、支払う登場コスト-5。",
                "使手牌中這張卡片登場時，若雙方安全區卡片合計6張以下，耗費登場消耗值-5。",
                "当将要从手牌中登场此卡牌时，若双方的安防卡牌合计不多于6张，则需支付的登场费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| any_suspended_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE2: CardDef = CardDef {
        number: "T-FOE2",
        name: "Foemon2",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon that suspends the opponent's iid 10 — a real suspend transition.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspender",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("レオモン") && r.cost == 3)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"バンチョー")
        );
    }

    // WouldBePlayed: with ≤6 total security, play cost 12 is reduced by 5 (→ 7); the [On Play]
    // suspends 1 opponent. Revert-proof: without the discount the cost would be the full 12 (memory 0).
    #[test]
    fn discounted_play_when_low_security_and_suspends() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-034".into()];
        g.players[0].security = vec![sec("T-FOE"), sec("T-FOE"), sec("T-FOE")];
        g.players[1].security = vec![sec("T-FOE"), sec("T-FOE"), sec("T-FOE")]; // 3 + 3 = 6 ≤ 6
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the WhenSuspended clause
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 12 - 7, "cost 12 reduced by 5 → 7 paid");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("opp")
                .suspended,
            "[On Play] suspended the opponent Digimon"
        );
    }

    // A Yellow Lv.5 body with no [Leomon] in its name: it matches ONLY the printed Yellow Lv.5
    // line, so the digivolve asks no line-choice question of its own.
    static SRC_LV5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // effect[2] [When Digivolving]: the same suspend body off a real digivolution (the hand-play
    // discount of effect[0] never applies to a digivolution, so the cost stays the printed 4).
    #[test]
    fn when_digivolving_suspends_one_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE, &SRC_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y5"]));
        g.players[0].hand = vec!["EX5-034".into()];
        g.players[0].deck = vec!["T-Y5".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]), // the [When Digivolving] suspend target
                Answer::Bool(false),    // decline effect[3]'s "you may" debuff on that suspension
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.suspended),
            Some(true),
            "[When Digivolving] suspended the opponent Digimon"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000,
            "the declined effect[3] left its DP alone"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 4,
            "the Yellow Lv.5 line cost 4"
        );
    }

    // WouldBePlayed: with 7 total security the discount does NOT apply — the full 12 is paid.
    #[test]
    fn no_discount_when_security_over_six() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 15;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-034".into()];
        g.players[0].security = vec![sec("T-FOE"); 4];
        g.players[1].security = vec![sec("T-FOE"); 3]; // 4 + 3 = 7 > 6
        // No opponent Digimon → [On Play] suspend is a no-op (keeps the drain simple).
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            15 - 12,
            "full cost 12 paid (no discount)"
        );
    }

    // [All Turns][OPT] WhenSuspended: when a Digimon becomes suspended (a driver suspends the
    // opponent's iid 10), BanchoLeomon may give a DIFFERENT opponent Digimon -4000 DP and ＜Sec A. -1＞.
    // Revert-proof: without the box3 ops iid 11 keeps 8000 DP and no ＜Security A.＞.
    #[test]
    fn when_suspended_debuffs_one_opponent() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FOE, &FOE2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-034"])); // BanchoLeomon (top → box3 live)
        g.players[0].battle.push(inst(2, &["T-SUSP"])); // the suspend driver
        g.players[1].battle.push(inst(10, &["T-FOE"])); // gets suspended by the driver
        g.players[1].battle.push(inst(11, &["T-FOE2"])); // the debuff target (8000 DP)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the box3 clause
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            8000 - 4000,
            "target got -4000 DP"
        );
        assert!(
            crate::has_keyword(c, &reg, 11, Property::SecurityAttack(-1)),
            "target gained ＜Security A. -1＞"
        );
    }
}
