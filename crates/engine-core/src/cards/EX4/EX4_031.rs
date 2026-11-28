//! EX4-031 Cherubimon（ケルビモン） — Digimon / Yellow·Green / Lv.6 / DP 12000 / play cost 12 / Mega / Vaccine /
//!   [Cherub]/[Three Great Angels]. Digivolve: Yellow/Green 4 from Lv.5.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 3 from Lv.5 2-color w/green
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon
//!     adds the suspended Digimon's DP and gains ＜Security Attack +1＞ for the attack.)
//!   [When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -3000 DP for the turn for
//!     each of your suspended Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q1728: an added colour counts for the special two-colour evolution condition.
//! Q2226: two colours means exactly two.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_031::DEBUFF_PICK;

fn when_digivolving_or_attacking(ctx: &Ctx) -> RunResult {
    let suspended = ctx
        .all_digimons(Filter::your_digimon().suspended(true))
        .len();
    if suspended == 0 {
        return Ok(Outcome::Nothing);
    }
    let delta = -3000i32 * (suspended as i32);
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-031",
    name: "ケルビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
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
    ],
    // [Special Digivolution Condition] 3 from Lv.5 2-color w/green — the colour half asks the
    // source AS IT STANDS (printed ∪ AddColor), which a `DigivolveReq` cannot.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_pred: Some(|d| d.is_level(5) && source_is_two_colour_with_green(d)),
        cost: 3,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    traits: &[
        crate::TypeTrait::CHERUB,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving][When Attacking]",
            "【進化時】【アタック時】",
            "【進化時】【攻擊時】",
            "【进化时】【攻击时】",
        )),
        text: PromptText::new(
            "[When Digivolving][When Attacking] 1 of your opponent's Digimon gets -3000 DP for the turn for each of your suspended Digimon.",
            "【進化時】【アタック時】このターンの間、レスト状態の自分のデジモン1体ごとに、相手のデジモン1体をDP-3000。",
            "【進化時】【攻擊時】此回合內，我方每有1隻休息狀態的數碼寶貝，對方1隻數碼寶貝的DP值-3000。",
            "【进化时】【攻击时】本回合中，我方场上每存在1只处于休息状态的数码宝贝，对方1只数码宝贝的DP-3000。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_or_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "アンティラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Attacking] (effect index 1): the same per-suspended-Digimon debuff, off the attack
    // declaration. The ally is already suspended, and the attack declaration suspends Cherubimon
    // itself — so the effect resolves with 2 suspended Digimon → -6000.
    #[test]
    fn when_attacking_scales_debuff_by_suspended() {
        let reg = Registry::new(vec![&CARD, &SRC, &ALLY, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-031"], false));
        g.players[0].battle.push(inst(2, &["T-ALLY"], true)); // already suspended
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // 12000
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Number(0),      // resolve the debuff before Alliance
                Answer::Iids(vec![]),   // decline ＜Alliance＞ (it would suspend the ally again)
                Answer::Iids(vec![10]), // the debuff target
            ],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            12000 - 6000,
            "-3000 per suspended Digimon (the suspended ally + the attacking Cherubimon)"
        );
    }

    #[test]
    fn has_printed_alliance() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX4-031"], false));
        let e = Engine::new(g, &reg);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Alliance
        ));
    }

    // [When Digivolving]: with 2 of your Digimon suspended, an opponent gets -6000 DP.
    #[test]
    fn when_digivolving_scales_debuff_by_suspended() {
        let reg = Registry::new(vec![&CARD, &SRC, &ALLY, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"], false)); // source (→ Cherubimon)
        g.players[0].battle.push(inst(2, &["T-ALLY"], true)); // suspended #1
        g.players[0].battle.push(inst(3, &["T-ALLY"], true)); // suspended #2
        g.players[0].hand = vec!["EX4-031".into()];
        g.players[0].deck = vec!["T-ALLY".into()];
        g.players[1].battle.push(inst(4, &["T-OPP"], false)); // 12000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![4])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 4),
            6000,
            "2 suspended → -6000 DP (12000 → 6000)"
        );
    }

    // With 0 suspended Digimon, the box does nothing (no -0 target pick).
    #[test]
    fn when_digivolving_no_suspended_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].hand = vec!["EX4-031".into()];
        g.players[0].deck = vec!["T-ALLY".into()];
        g.players[1].battle.push(inst(4, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 4),
            12000,
            "no suspended Digimon → no debuff"
        );
    }

    // ── : "[Digivolve] 3 from Lv.5 2-color w/green" ──────────────────────────────────────

    static MONO_GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MONO_YELLOW5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellowfive",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED_BLUE5: CardDef = CardDef {
        number: "T-RB5",
        name: "Redbluefive",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_YELLOW_RED5: CardDef = CardDef {
        number: "T-GYR5",
        name: "Threecolourfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_YELLOW4: CardDef = CardDef {
        number: "T-GY4",
        name: "Greenyellowfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_YELLOW6: CardDef = CardDef {
        number: "T-GY6",
        name: "Greenyellowsix",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Q1728's shape: PRINTED mono-green, an effect treats it as yellow too.
    fn also_yellow(_pctx: &PersistentCtx) -> Vec<Modifier> {
        vec![Modifier::AddColor(Color::Yellow)]
    }
    static GREEN_ALSO_YELLOW5: CardDef = CardDef {
        number: "T-G5Y",
        name: "Greenalsoyellowfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(also_yellow),
        }],
        ..CardDef::EMPTY
    };

    /// A real `Action::Digivolve` of EX4-031 from hand onto a battle-area source whose top is
    /// `source`. Returns the memory the engine charged — the SDC line is the only cost-3 line and
    /// the printed lines cost 4, so the number says which line was taken — or `None` when no line
    /// accepts the source (the action is not even legal). With two distinct costs offered the
    /// script takes the cheapest, as a player would. No Digimon is suspended, so the
    /// `[When Digivolving]` box asks nothing.
    fn memory_paid_from(source: &'static CardDef) -> Option<i32> {
        let reg = Registry::new(vec![&CARD, source]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[source.number], false));
        g.players[0].hand = vec!["EX4-031".into()];
        g.players[0].deck = vec![source.number.into()]; // the §8-1-3 draw
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        if !crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&action)
        {
            return None;
        }
        let preview = crate::action_costs(&g, &reg, std::slice::from_ref(&action))
            .expect("board query settles")
            .first()
            .copied()
            .flatten()
            .expect("a digivolve previews a cost");
        let script: Vec<Answer> = if preview.min < preview.max {
            vec![Answer::Number(0)] // the cheapest of the offered lines
        } else {
            Vec::new()
        };
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, action, &script);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().is_some_and(|t| t == "EX4-031")),
            "the digivolve completed: EX4-031 is the source's new top"
        );
        Some(10 - c.memory)
    }

    // The bug this spec fixes: the line used to be a plain "green Lv.5", so a MONO-green source was
    // sold the cost-3 SDC. Revert to that line and this reads Some(3).
    #[test]
    fn sdc_refuses_a_mono_green_source() {
        assert_eq!(
            memory_paid_from(&MONO_GREEN5),
            Some(4),
            "mono-green Lv.5: only the printed green line (4) — the 2-color SDC is not offered"
        );
    }

    #[test]
    fn sdc_accepts_a_two_colour_source_with_green() {
        assert_eq!(
            memory_paid_from(&SRC),
            Some(3),
            "yellow+green Lv.5: the SDC (3) is offered beside the printed lines (4)"
        );
    }

    #[test]
    fn sdc_refuses_two_colours_without_green() {
        assert_eq!(
            memory_paid_from(&RED_BLUE5),
            None,
            "red+blue Lv.5: neither the SDC nor a printed line accepts it"
        );
    }

    // Q1728 (BT8-040): a colour an effect added makes the Digimon "treated as having two colors".
    #[test]
    fn sdc_counts_a_colour_an_effect_added() {
        assert_eq!(
            memory_paid_from(&GREEN_ALSO_YELLOW5),
            Some(3),
            "printed mono-green + AddColor(Yellow) Lv.5 is a 2-color source with green"
        );
    }

    // "2-color" is exactly two: BT12-090 Q2226 refuses a 3-color Digimon that contains the pair
    // ("No, you can't"), so Q1729's three-colour state is refused here.
    #[test]
    fn sdc_refuses_three_colours_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_YELLOW_RED5),
            Some(4),
            "green+yellow+red Lv.5: printed lines only (4), the SDC is not offered"
        );
    }

    #[test]
    fn sdc_refuses_the_wrong_level() {
        assert_eq!(memory_paid_from(&GREEN_YELLOW4), None, "Lv.4");
        assert_eq!(memory_paid_from(&GREEN_YELLOW6), None, "Lv.6");
    }

    // The printed requirement circles are untouched by the move.
    #[test]
    fn printed_yellow_line_unchanged() {
        assert_eq!(
            memory_paid_from(&MONO_YELLOW5),
            Some(4),
            "mono-yellow Lv.5: the printed yellow line (4)"
        );
    }
}
