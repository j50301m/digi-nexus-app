//! EX4-009 RizeGreymon（ライズグレイモン） — Digimon / Red·Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Cyborg].
//! Digivolve: Red/Yellow Lv.4: Cost 4 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 3 from [GeoGreymon]
//!   [When Digivolving] 1 of your opponent's Digimon and all of your opponent's Security Digimon get
//!     -4000 DP for the turn.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When one of your red or yellow Tamers becomes suspended, 1 of your
//!     opponent's Digimon and all of your opponent's Security Digimon get -4000 DP for the turn.
//! [Security] (none)
//! Q&A:
//!   Q3445 — the Security-Digimon -4000 applies even when the opponent has NO Digimon in the battle
//!     area (the two clauses are independent; the security part is unconditional).
//!
//! - digivolve: printed Red/Yellow Lv.4 → two single-colour OR lines; PLUS `[Digivolve] 3 from
//!   [GeoGreymon]` = a bare-bracket `name_exact: Some("ジオグレイモン")`, cost 3.
//! - the shared debuff: pick 1 opponent Digimon (mandatory when any exist) → `Op::ModifyDp -4000`
//!   for the turn, PLUS `Op::ModifySecurityDp -4000` on the opponent for the turn (unconditional).
//! - inherited `[Your Turn][Once Per Turn]`: fires on a red/yellow Tamer suspend, same debuff.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_009::DEBUFF_PICK;

/// The shared debuff: -4000 DP to 1 chosen opponent Digimon (if any) + -4000 DP to all of the
/// opponent's Security Digimon, for the turn.
fn debuff(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let mut ops = vec![Op::ModifySecurityDp {
        player: opp,
        delta: -4000,
        duration: Duration::ThisTurn,
    }];
    // "1 of your opponent's Digimon" — mandatory when any exist (auto-resolves to None otherwise).
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid,
            delta: -4000,
            duration: Duration::ThisTurn,
        });
    }
    Ok(Outcome::Sequence(ops))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    debuff(ctx)
}

fn inherited_tamer_suspended(ctx: &Ctx) -> RunResult {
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
    debuff(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX4-009",
    name: "ライズグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ジオグレイモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] 1 of your opponent's Digimon and all of your opponent's Security Digimon get -4000 DP for the turn.",
                "【進化時】このターンの間、相手のデジモン1体と相手のセキュリティデジモン全てをDP-4000。",
                "【進化時】此回合內，對方1隻數碼寶貝和對方安全區數碼寶貝全體的DP值-4000。",
                "【进化时】本回合中，对方1只数码宝贝和对方所有安防数码宝贝的DP-4000。",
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
                "[Your Turn][Once Per Turn] When one of your red or yellow Tamers becomes suspended, 1 of your opponent's Digimon and all of your opponent's Security Digimon get -4000 DP for the turn.",
                "【自分のターン】[ターンに1回]赤か黄の自分のテイマーがレストしたとき、このターンの間、相手のデジモン1体と相手のセキュリティデジモン全てをDP-4000。",
                "【我方回合】［每回合1次］我方紅色或黃色馴獸師休息時，在這個回合，對方1隻數碼寶貝和對方安全區數碼寶貝全體的DP值-4000。",
                "【我方的回合】[每回合1次]当我方的红色或黄色驯兽师转换为休息状态时，本回合中，对方1只数码宝贝和对方所有安防数码宝贝的DP-4000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_tamer_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GEO: CardDef = CardDef {
        number: "T-GEO",
        name: "ジオグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A red Tamer, a Lv.6 body to wear the buried card, and a Tamer whose [Main] suspends instance 2.
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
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
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Inherited [Your Turn][OPT] (effect index 1): your red Tamer becoming suspended fires the same
    // -4000 DP debuff.
    #[test]
    fn inherited_red_tamer_suspend_debuffs() {
        let reg = Registry::new(vec![&CARD, &GEO, &FOE, &RED_TAMER, &TOP6, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-009", "T-TOP6"])); // the carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-RT"])); // the red Tamer that gets suspended
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 6000 DP
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the red Tamer really suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000 - 4000,
            "the opponent Digimon took -4000 DP for the turn"
        );
        assert!(
            !c.players[1].security_buffs.is_empty(),
            "the opponent's Security Digimon took the -4000 too"
        );
    }

    // Regression: "one of your red or yellow Tamers" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the
    // -4000 fires. (The printed read answered "blue" and did nothing.)
    #[test]
    fn inherited_fires_for_a_tamer_that_is_red_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GEO, &FOE, &BLUE_TAMER, &TOP6, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-009", "T-TOP6"]));
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            6000 - 4000,
            "the Tamer is red NOW ⇒ the -4000 landed"
        );
    }

    #[test]
    fn digivolving_debuffs_opponent_digimon_and_security() {
        let reg = Registry::new(vec![&CARD, &GEO, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 5;
        // Digivolve RizeGreymon over a GeoGreymon (special line, cost 3).
        g.players[0].battle.push(inst(1, &["T-GEO"]));
        g.players[0].hand = vec!["EX4-009".into()];
        g.players[0].deck = vec!["T-FOE".into(), "T-FOE".into()];
        // An opponent Digimon (DP 6000 → after -4000 = 2000, still alive) + security stack.
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The digivolve offers cost lines "3" (GeoGreymon special) / "4" (colour) — pick the first.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "opponent Digimon got -4000 DP"
        );
    }
}
