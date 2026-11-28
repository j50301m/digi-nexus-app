//! BT17-034 Bulkmon（バルクモン） — Digimon / Yellow,Green / Lv.4 / DP 5000 / play 5 / digivolve Yellow,Green 3
//!   from Lv.3 / Champion / Vaccine / [Dragonkin]/[Abadin Electronics].
//! Effect: [Special Digivolution Condition] [Digivolve] [Pulsemon]: Cost 2
//!         [When Digivolving] If you have 3 or more security cards, 1 of your opponent's Digimon
//!           gets -3000 DP for the turn. If you have 3 or fewer, suspend 1 of your opponent's
//!           Digimon.
//!         [All Turns] [Once Per Turn] When your security stack is trashed from, if [Leon
//!           Alexander] is in this Digimon's digivolution cards, ＜Recovery +1 (Deck)＞.
//! Inherited: [All Turns] While this Digimon has [Pulsemon] in its text, it gets +1000 DP.
//! Security: (none)
//! Q&A: Q2784 — with EXACTLY 3 security, BOTH [When Digivolving] branches fire (≥3 AND ≤3).

use crate::card_query::catalog::bt17_034 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_034::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt17_034::SUSPEND_PICK;

// [When Digivolving]: TWO independent sec-count branches (Q2784 — at exactly 3 BOTH run).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let mut ops = Vec::new();
    // 3+ security → 1 opponent Digimon -3000 DP this turn.
    if sec >= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -3000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        suspend_with_three_or_fewer(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            suspend_with_three_or_fewer(ctx)
        }))
    }
}

fn suspend_with_three_or_fewer(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) <= 3
        && let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(false),
            false,
            &SUSPEND_PICK,
        )?
    {
        ops.push(Op::Suspend { iid: target });
    }
    Ok(Outcome::Sequence(ops))
}

// [All Turns][Once Per Turn]: when YOUR security is removed from, if [Leon Alexander] is in this
// Digimon's digivolution cards, ＜Recovery +1 (Deck)＞.
fn on_your_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved {
        ref players,
        cause: SecurityRemovalCause::EffectTrash,
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "when YOUR security stack is trashed from"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if [Leon Alexander] is in this Digimon's digivolution cards" — scan the carrier's stack
    // BELOW the top (the digivolution cards).
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let has_leon = inst
        .under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_1.matches(&d));
    if !has_leon {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-034",
    name: "バルクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed "Yellow/Green Lv.3" = OR (§4-24) → two single-colour lines (a one-line
        // `&[Yellow, Green]` ANDs them, wrongly demanding a source that is BOTH colours).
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
        // [Special Digivolution Condition] [Digivolve] [Pulsemon]: Cost 2. A BARE bracket is the
        // EXACT name (§2-3-1-2), so `name_exact` — NOT the N4 `name:` in-text proxy, which the
        // sibling BT16/BT17/BT20 cards use only because they print "Lv.N w/[Pulsemon] in text".
        // This line has no level, colour or card-type gate, so the proxy let any text-family
        // member (including battle-area ＜Delay＞ Options) be a source. BT20-032 prints the same
        // line and already got this right.
        DigivolveReq {
            cost: 2,
            name_exact: Some("パルスモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
    ],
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
                "[When Digivolving] If you have 3 or more security cards, 1 of your opponent's Digimon gets -3000 DP for the turn. If you have 3 or fewer, suspend 1 of your opponent's Digimon.",
                "【進化時】自分のセキュリティが3枚以上なら、ターン終了まで、相手のデジモン1体をDP-3000。自分のセキュリティが3枚以下なら、相手のデジモン1体をレストさせる。",
                "【進化時】若我方安全區卡片有3張以上，在回合結束前，對方1隻數碼寶貝的DP值-3000。若我方安全區卡片在3張以下，使對方1隻數碼寶貝休息。",
                "【进化时】若我方持有3张或更多安防卡牌，则直到回合结束为止，对方1只数码宝贝的DP-3000。若我方持有的安防卡牌不多于3张，则将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is trashed from, if [Leon Alexander] is in this Digimon's digivolution cards, ＜Recovery +1 (Deck)＞.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが破棄されたとき、このデジモンの進化元に「レオン アレクサンダー」があるなら、≪リカバリー+1《デッキ》≫。",
                "【雙方回合】［每回合1次］我方安全區卡片被廢除時，若此數碼寶貝的進化元中有「列昂・亞歷山大」，《復活+1《卡組》》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌被丢弃时，若此数码宝贝的进化源中存在“列昂·亚历山大”，则《恢复+1〈卡组〉》。",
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
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_your_security_removed(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                inherited_pulsemon_condition(
                    ctx,
                    &crate::card_query::catalog::bt17_034::TEXT_PULSEMON,
                )
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        // Printed "X/Y" digivolve = OR (§4-24): every printed colour line is single-colour so a
        // mono-colour source qualifies. A one-line `&[X, Y]` ANDs them (reverting this split fails).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    static PULSE_SRC: CardDef = CardDef {
        number: "T-PULSE",
        name: "パルスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LEON: CardDef = CardDef {
        number: "T-LEON",
        name: "レオン アレクサンダー",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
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
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A green Option whose [Main] trashes the OPPONENT's top security — lets us drive the
    // SecurityRemoved event on the controller's own security (when the OPP uses it on us). We
    // instead use a self-mill probe below.
    static SELF_MILL: CardDef = CardDef {
        number: "T-SMILL",
        name: "Selfmill",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashSecurityTop {
                        player: ctx.controller,
                        n: 1,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// The printed line is a BARE `[Digivolve] [Pulsemon]` — §2-3-1-2 makes a bare bracket the
    /// EXACT name, not the "[X] in its text" family. Modelling it with the N4 name-slot proxy
    /// (`name:`, which `digivolve_line_ok` widens to `has_pulsemon_in_text`) made every text-family
    /// member a legal source for a line that carries no level, colour or card-type gate — including
    /// the ＜Delay＞ Options that park themselves in the battle area as instances. BT20-032 prints
    /// the identical line and already used `name_exact`; this card did not. Found review.
    #[test]
    fn the_bare_bracket_line_wants_a_real_pulsemon_not_a_text_family_option() {
        let delay_option = crate::cards::card("BT10-100").expect("BT10-100 is registered");
        let reg = Registry::new(vec![&CARD, &PULSE_SRC, delay_option]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // BT10-100 places ITSELF in the battle area (the ＜Delay＞ carrier), so it really can be a
        // `Digivolve` target — this is not a contrived board.
        g.players[0].battle.push(inst(2, &["BT10-100"]));
        g.players[0].battle.push(inst(3, &["T-PULSE"]));
        g.players[0].hand = vec!["BT17-034".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            "an Option card that merely REFERENCES [Pulsemon] is not named [Pulsemon]"
        );
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 3
            }),
            "the real Pulsemon must still satisfy the line"
        );
    }

    // [When Digivolving] at EXACTLY 3 security → BOTH branches: -3000 to one opp + suspend another.
    #[test]
    fn exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &PULSE_SRC, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-PULSE"])); // a Pulsemon source (special cost-2 line)
        g.players[0].hand = vec!["BT17-034".into()];
        g.players[1].battle.push(inst(8, &["T-OPP"]));
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        g.players[0].security = vec!["T-FILL".into(); 3]; // exactly 3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                // The source Pulsemon meets BOTH digivolve lines (printed Yellow/Green Lv.3 cost 3 +
                // the [Pulsemon] cost-2 special line) → a digivolve-line ChooseMode; pick line 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&DEBUFF_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![8]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(SUSPEND_PICK.text()));
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 8),
                        2000,
                        "apply the DP branch before choosing the suspend target"
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 8),
            5000 - 3000,
            "-3000 (3+ branch)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .expect("opp")
                .suspended,
            "suspended (≤3 branch)"
        );
    }

    // 4 security → only the -3000 branch.
    #[test]
    fn four_security_only_debuff() {
        let reg = Registry::new(vec![&CARD, &PULSE_SRC, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-PULSE"]));
        g.players[0].hand = vec!["BT17-034".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        g.players[0].security = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The source Pulsemon meets BOTH digivolve lines → a digivolve-line ChooseMode.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 9), 5000 - 3000);
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .expect("opp")
                .suspended,
            "not suspended at 4 sec"
        );
    }

    // [All Turns][OPT]: with [Leon Alexander] in the digivolution cards, your security being
    // trashed triggers ＜Recovery +1 (Deck)＞ (net security ±0: lose top, gain from deck).
    #[test]
    fn security_removed_with_leon_recovers() {
        let reg = Registry::new(vec![&CARD, &LEON, &FILLER, &SELF_MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Top = BT17-034, under = Leon → "[Leon Alexander] in this Digimon's digivolution cards".
        g.players[0].battle.push(inst(1, &["T-LEON", "BT17-034"]));
        g.players[0].hand = vec!["T-SMILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // The mill trashed 1 (−1), the recovery added 1 (+1) → net unchanged.
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "Recovery offset the mill (net ±0)"
        );
    }

    // Without [Leon Alexander] in the digivolution cards: no recovery (security drops by 1).
    #[test]
    fn security_removed_without_leon_no_recovery() {
        let reg = Registry::new(vec![&CARD, &FILLER, &SELF_MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL", "BT17-034"])); // no Leon under
        g.players[0].hand = vec!["T-SMILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "no recovery without Leon"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        static HOST: CardDef = CardDef {
            number: "TEST-DP-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            name: "パルスモン",
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        let mut host = Instance::new(1, vec![CARD.number.into(), HOST.number.into()]);
        host.suspended = false;
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
    }
}
