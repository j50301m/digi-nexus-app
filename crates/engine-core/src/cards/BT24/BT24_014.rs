//! BT24-014 Aegiochusmon（アイギオテュースモン） — digimon / red·yellow / Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine / [Shaman]·[Iliad]·[TS].
//! Digivolve: colors red·yellow; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕「アイギオモン」:コスト3
//! ≪Sアタック+1≫≪デコード《「アイギオモン」》≫【進化時】ターン終了まで、相手のデジモン1体をDP-5000。その後、自分のセキュリティが3枚以下なら、DP7000以下の相手のデジモン1体を消滅させる。 〈ルール〉特徴:タイプ「竜人型」を持つ。
//! Inherited: ≪デコード《「アイギオモン」》≫（このデジモンがバトル以外でバトルエリアを離れるとき、このデジモンの進化元から、「アイギオモン」1枚をコストを支払わずに登場できる）
//! Security: (none)

use crate::cards::prelude::*;

static DEC_AEGIOMON: DecodeSpec = DecodeSpec {
    name: Some("アイギオモン"),
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt24_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_014::DP_PICK;

/// `[When Digivolving]`: 1 opponent Digimon gets -5000 DP for the turn; then, if you have 3 or
/// fewer security cards, delete 1 opponent Digimon with 7000 DP or less.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? else {
        // No target for the -5000: the "then" is judged on the board as it stands.
        return then_delete_if_low_security(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: target,
            delta: -5000,
            duration: Duration::ThisTurn,
        }],
        // §15-1-6: the "then" reads the POST-debuff board, so the ≤7000 filter sees the -5000 and a
        // Digimon it dropped to 7000 or less becomes a legal delete target. Q5584 only defers the
        // §17 0-DP deletion to after the whole effect; the DP change itself is live here.
        |ctx, _applied| then_delete_if_low_security(ctx),
    ))
}

/// "Then, if you have 3 or fewer security cards, delete 1 of your opponent's Digimon with 7000 DP
/// or less." — "if" is a §15-6 processing condition, not a "may": once it holds the delete is
/// mandatory (§15-1-5), so the pick is forced.
fn then_delete_if_low_security(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(7000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(del) => Outcome::Sequence(vec![Op::Delete { iid: del }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT24-014",
    name: "アイギオテュースモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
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
        // [Special Digivolution Condition] [Digivolve] [Aegiomon]: Cost 3 (bare-bracket exact name).
        DigivolveReq {
            name_exact: Some("アイギオモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["竜人型"],
    properties: &[
        Property::SecurityAttack(1),
        Property::Decode {
            spec: &DEC_AEGIOMON,
        },
    ],
    inherited_decode: &[&DEC_AEGIOMON],
    effect_texts: &[EffectText {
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
            "[When Digivolving] 1 of your opponent's Digimon gets -5000 DP for the turn. Then, if you have 3 or fewer security cards, delete 1 of your opponent's Digimon with 7000 DP or less.",
            "【進化時】ターン終了まで、相手のデジモン1体をDP-5000。その後、自分のセキュリティが3枚以下なら、DP7000以下の相手のデジモン1体を消滅させる。",
            "【進化時】在回合結束前，對方1隻數碼寶貝的DP值-5000。之後，若我方安全區卡片在3張以下，消滅對方1隻DP值7000以下的數碼寶貝。",
            "【进化时】直到回合结束为止，对方1只数码宝贝的DP-5000。此后，若我方持有的安防卡牌不多于3张，则消灭对方1只DP不高于7000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AEGIOMON: CardDef = CardDef {
        number: "T-AEGIO",
        name: "アイギオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // -5000 → 7000, then a legal ≤7000 delete target
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: -5000 to the big opponent (12000 → 7000), then (security 3 ≤ 3) delete a
    // ≤7000 opponent Digimon.
    #[test]
    fn digivolving_debuffs_then_deletes_when_low_security() {
        let reg = Registry::new(vec![&CARD, &AEGIOMON, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // The controller has exactly 3 security → the "3 or fewer" gate is satisfied.
        g.players[0].security = vec![
            SecCard::down("T-SMALL".into()),
            SecCard::down("T-SMALL".into()),
            SecCard::down("T-SMALL".into()),
        ];
        g.players[0].battle.push(inst(1, &["T-AEGIO"])); // Aegiomon source (cost-3 name line)
        g.players[0].hand = vec!["BT24-014".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        g.players[1].battle.push(inst(11, &["T-SMALL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The source Aegiomon (Red Lv4) matches both the Red colour line and the [Aegiomon]
                // name line → the engine asks which line to use (§8-1-2-1). Either is fine here.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Both picks offer opponent Digimon; -5000 the big one, then delete the small one.
                DecisionKind::ChooseDigimon { options, .. } => {
                    let d = e.decision().expect("d");
                    if d.prompt.label.as_ref() == Some(&DP_PICK) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        let pick = options.into_iter().find(|&x| x == 11).unwrap_or(0);
                        e.answer_choice(Answer::Iids(vec![pick]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Big Digimon debuffed to 7000 (12000 - 5000), still on the field.
        let big = c.players[1].battle.iter().find(|i| i.iid == 10);
        assert!(big.is_some(), "the debuffed Digimon is still on the field");
        assert_eq!(crate::effective_dp(c, &reg, 10), 7000, "-5000 applied");
        // Small Digimon deleted (security ≤ 3, ≤7000 target).
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 11),
            "the ≤7000 opponent Digimon was deleted (security was 3)"
        );
    }

    // With more than 3 security, the delete half is skipped (only the -5000 happens).
    #[test]
    fn high_security_skips_the_delete() {
        let reg = Registry::new(vec![&CARD, &AEGIOMON, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::down("T-SMALL".into()); 4]; // 4 > 3 → gate fails
        g.players[0].battle.push(inst(1, &["T-AEGIO"]));
        g.players[0].hand = vec!["BT24-014".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        g.players[1].battle.push(inst(11, &["T-SMALL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].battle.len(),
            2,
            "both opponents survive: the delete half was skipped (security 4 > 3)"
        );
    }

    // "Then, if you have 3 or fewer security cards, delete 1 …" — "if" is a §15-6 processing
    // condition, not a "may": once it holds the delete window is forced (§15-1-5).
    #[test]
    fn the_conditional_delete_window_is_forced_not_optional() {
        let reg = Registry::new(vec![&CARD, &AEGIOMON, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::down("T-SMALL".into())];
        g.players[0].battle.push(inst(1, &["T-AEGIO"]));
        g.players[0].hand = vec!["BT24-014".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL"]));
        g.players[1].battle.push(inst(11, &["T-SMALL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut window = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    if e.decision().expect("d").prompt.label.as_ref() == Some(&DELETE_PICK) {
                        window = Some((min, max));
                        assert_eq!(
                            e.answer_choice(Answer::Iids(vec![])),
                            StepResult::AwaitDecision,
                            "refusing the mandatory delete must re-ask, not resolve"
                        );
                    }
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(window, Some((1, 1)), "min 1: the delete can't be declined");
    }

    // §15-1-6: the "Then" reads the POST-debuff board, so the -5000 counts towards the delete's
    // "7000 DP or less" — a 12000 DP Digimon dropped to 7000 is a legal target.
    #[test]
    fn the_debuffed_digimon_becomes_a_legal_delete_target() {
        let reg = Registry::new(vec![&CARD, &AEGIOMON, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::down("T-SMALL".into())];
        g.players[0].battle.push(inst(1, &["T-AEGIO"]));
        g.players[0].hand = vec!["BT24-014".into()];
        // The ONLY opponent Digimon starts at 12000 DP: nothing is ≤7000 until the -5000 lands.
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[1].battle.is_empty(),
            "the Digimon the -5000 dropped to 7000 was deleted by the 'then'"
        );
    }
}
