//! BT16-059 Shootmon（シュートモン） — Digimon / Black / Lv.5 / DP 6000 / play 6 / digivolve Black·Yellow 3 from Lv.4
//!   / Ultimate / Vaccine / [Machine].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Pulsemon] in text: Cost 3
//!         [On Play] [When Digivolving] If you have 3 or more security cards, ＜De-Digivolve 1＞ 1 of
//!           your opponent's Digimon. If you have 3 or fewer, delete 1 of their Digimon with a play
//!           cost of 6 or less.
//! Inherited: [End of Attack] [Once Per Turn] If this Digimon has [Pulsemon] in its text, by trashing
//!           the top card of your security stack, unsuspend this Digimon.
//! Security: (none)
//! Q&A: Q2646 — with EXACTLY 3 security, BOTH branches fire.
//!
//! - digivolve: printed Black·Yellow Lv.4 cost-3 line as TWO single-colour OR lines + the named
//!   special "Lv.4 w/[Pulsemon] in text: Cost 3" (`in_text`).
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]`: TWO INDEPENDENT sec-count branches (Q2646 — at
//!   exactly 3 BOTH run): if 3+ sec → ＜De-Digivolve 1＞ 1 opponent Digimon (`Op::DeDigivolve{1}`);
//!   if ≤3 sec → delete 1 opponent Digimon with a PLAY COST of 6 or less (`Filter::max_play_cost(6)`
//!   reads the printed top-card cost). The two branches are independent picks.
//! - inherited `[End of Attack]`: the shared Pulsemon-line box (`card_bt16_023::pulsemon_eoa_unsuspend`).

use crate::cards::card_bt16_023::PULSEMON_EOA_UNSUSPEND_STAGES;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_059::DEDIGIVOLVE_OPP;
use crate::decision::prompt::catalog::bt16_059::DELETE_COST6;

fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let mut ops = Vec::new();
    // 3+ security → ＜De-Digivolve 1＞ 1 opponent Digimon.
    if sec >= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_OPP)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    // 3 or fewer security → delete 1 opponent Digimon with a play cost of 6 or less (printed cost).
    if ops.is_empty() {
        return after_security_step(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        after_security_step(ctx)
    }))
}

fn after_security_step(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) <= 3
        && let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(6),
            false,
            &DELETE_COST6,
        )?
    {
        ops.push(Op::Delete { iid: target });
    }
    Ok(ops_or_nothing(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-059",
    name: "シュートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Lv.4 w/[Pulsemon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Pulsemon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] If this Digimon has [Pulsemon] in its text, by trashing the top card of your security stack, unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]このデジモンに「パルスモン」の記述があるなら、自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］若此數碼寶貝有記載「脈衝獸」，從我方安全區最上面廢除1張卡片，並將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]若此数码宝贝记述有“脉冲兽”，则可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If you have 3 or more security cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. If you have 3 or fewer, delete 1 of their Digimon with a play cost of 6 or less.",
                "【登場時】【進化時】自分のセキュリティが3枚以上なら、相手のデジモン1体を≪退化1≫。自分のセキュリティが3枚以下なら、登場コスト6以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】若我方安全區卡片有3張以上，將對方1隻數碼寶貝《退化1》。若我方安全區卡片在3張以下，消滅對方1隻登場消耗值6以下的數碼寶貝。",
                "【登场时】【进化时】若我方持有3张或更多的安防卡牌，则将对方的1只数码宝贝《退化1》。若我方持有的安防卡牌不多于3张，则消灭对方1只登场费用不高于6的数码宝贝。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PULSEMON_EOA_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC_LV4: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// A top that HAS [Pulsemon] in its text — §4-23-2: a Digimon's text is its top card's, so
    /// this is what makes the buried inherited box's own condition true.
    static PULSE_TOP: CardDef = CardDef {
        number: "BT16-047", // Achillesmon — on the [Pulsemon] text list, not named for it
        name: "アキレウスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
    // A cost-8 top becomes eligible for the cost-6 branch only after de-digivolving.
    static OPP_LV3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] at EXACTLY 3 security → BOTH: De-Digivolve one opp AND delete a ≤cost6 opp.
    #[test]
    fn exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &OPP_LV3, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].hand = vec!["BT16-059".into()];
        // iid 7: cost 8 over cost 3; iid 9 stays cost 8 and cannot be selected by the second step.
        g.players[1].battle.push(inst(7, &["T-OPP3", "T-OPP4"]));
        g.players[1].battle.push(inst(9, &["T-OPP4"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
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
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&DEDIGIVOLVE_OPP) =>
                {
                    e.answer_choice(Answer::Iids(vec![7]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 7)
                            .unwrap()
                            .stack()
                            .len(),
                        1
                    );
                    assert!(
                        options.contains(&7),
                        "the newly cheap post-de-digivolve card must be offered"
                    );
                    e.answer_choice(Answer::Iids(vec![7]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // iid 7 De-Digivolved: its top Lv.4 card trashed, leaving the Lv.3.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 7),
            "the actual cost-3 survivor was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the unchanged cost-8 Digimon is ineligible"
        );
    }

    // 4 security → only the De-Digivolve branch (no delete).
    #[test]
    fn four_security_only_dedigivolve_branch() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &OPP_LV3, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].hand = vec!["BT16-059".into()];
        g.players[1].battle.push(inst(7, &["T-OPP3", "T-OPP4"]));
        g.players[1].battle.push(inst(9, &["T-OPP4"]));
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
            r = e.answer_choice(Answer::Iids(vec![7]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "opp 9 NOT deleted (4 security)"
        );
    }

    // box0 [On Play] at exactly 3 security → BOTH: De-Digivolve one opp AND delete a ≤cost6 opp.
    #[test]
    fn on_play_exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &OPP_LV3, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-059".into()];
        g.players[1].battle.push(inst(7, &["T-OPP3", "T-OPP4"]));
        g.players[1].battle.push(inst(9, &["T-OPP4"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&DEDIGIVOLVE_OPP) =>
                {
                    e.answer_choice(Answer::Iids(vec![7]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 7)
                            .unwrap()
                            .stack()
                            .len(),
                        1
                    );
                    assert!(
                        options.contains(&7),
                        "the newly cheap post-de-digivolve card must be offered"
                    );
                    e.answer_choice(Answer::Iids(vec![7]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 7),
            "the actual cost-3 survivor was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the unchanged cost-8 Digimon is ineligible"
        );
    }

    // box2 [Inherited][End of Attack]: a suspended Pulsemon-carrier pays (trash sec) and unsuspends.
    #[test]
    fn inherited_eoa_unsuspends_by_trashing_security() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-059", "BT16-047"]));
        let mut victim = inst(9, &["T-FILL"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("attacker")
                .suspended,
            "the attacker unsuspended itself via the inherited EoA box"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "paid: trashed 1 security top"
        );
    }

    /// §4-23-2: the [Pulsemon] text sits on the BURIED card, so it is that card's text and not
    /// the Digimon's — the inherited box's own condition is not met and the attack ends quietly.
    #[test]
    fn a_buried_pulsemon_text_card_does_not_open_the_inherited_box() {
        let reg = Registry::new(vec![&CARD, &SRC_LV4, &FILLER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-059", "T-SRC"]));
        let mut victim = inst(9, &["T-FILL"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(
            me.suspended,
            "the inherited box never opened, so nothing unsuspended it"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "and nothing was paid for it"
        );
    }
}
