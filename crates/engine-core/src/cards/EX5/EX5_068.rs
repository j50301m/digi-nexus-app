//! EX5-068 Flashy Boss Punch（フラッシュバンチョーパンチ） — Option / Yellow·Green / play cost 8 / [Boss].
//! [Effect]
//!   While you have a Digimon with [Leomon] or [Bancho] in its name, you may ignore this card's color
//!     requirements.
//!   [Main] Suspend 1 of your opponent's Digimon, and 1 of your opponent's Digimon gets -12000 DP for
//!     the turn. Then, 1 of your Digimon with [Leomon] or [Bancho] in its name may attack.
//! [Security] Suspend 1 of your opponent's Digimon, and 1 of your opponent's Digimon gets -12000 DP
//!     for the turn.

use crate::card_query::catalog::ex5_068 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_068::ATTACKER_PICK;
use crate::decision::prompt::catalog::ex5_068::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex5_068::SUSPEND_PICK;

/// "a Digimon with [Leomon] or [Bancho] in its name" (name-contains, alias-aware).
fn leomon_or_bancho_named(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_LEOMON) || d.matches_name(&query::NAME_CONTAINS_2)
}

/// `color_waiver`: while you control a [Leomon]/[Bancho]-named Digimon, the colour requirement is waived.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::NAME_CONTAINS_LEOMON) || d.matches_name(&query::NAME_CONTAINS_2)
    })
}

/// The shared Main/Security processing: suspend one opponent and apply −12000 DP.
fn suspend_and_debuff(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        ops.push(Op::Suspend { iid });
    }
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid,
            delta: -12000,
            duration: Duration::ThisTurn,
        });
    }
    Ok(ops)
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let ops = suspend_and_debuff(ctx)?;
    if ops.is_empty() {
        optional_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| optional_attack(ctx)))
    }
}

fn optional_attack(ctx: &Ctx) -> RunResult {
    let cands = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| leomon_or_bancho_named(&d))
                && ctx.can_effect_attack(iid, OptionalAttackScope::Any)
        })
        .collect();
    let ops = ctx
        .pick_from_iids_prompt(cands, 0, 1, &ATTACKER_PICK)?
        .first()
        .map(|attacker| Op::OptionalDigimonAttack {
            attacker: attacker.clone(),
            scope: OptionalAttackScope::Any,
            end_of_turn: false,
        })
        .into_iter()
        .collect();
    Ok(ops_or_nothing(ops))
}

/// Security has no attack clause.
fn security_effect(ctx: &Ctx) -> RunResult {
    let ops = suspend_and_debuff(ctx)?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX5-068",
    name: "フラッシュバンチョーパンチ",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Green],
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::BOSS],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Suspend 1 of your opponent's Digimon, and 1 of your opponent's Digimon gets -12000 DP for the turn. Then, 1 of your Digimon with [Leomon] or [Bancho] in its name may attack.",
                "【メイン】相手のデジモン1体をレストさせ、ターン終了まで、相手のデジモン1体をDP-12000。その後、名称に「レオモン」/「バンチョー」を含む自分のデジモン1体でアタックできる。",
                "【主要】使對方1隻數碼寶貝休息，在回合結束前，對方1隻數碼寶貝的DP值-12000。之後，我方1隻名稱包含「獅子獸」/「番長」的數碼寶貝可進行攻擊。",
                "【主要】将对方的1只数码宝贝转换为休息状态，直到回合结束为止，对方1只数码宝贝的DP-12000。此后，可以用我方1只名称中包含“狮子兽”/“番长”的数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon, and 1 of your opponent's Digimon gets -12000 DP for the turn.",
                "【セキュリティ】相手のデジモン1体をレストさせ、ターン終了まで、相手のデジモン1体をDP-12000。",
                "【安全區】使對方1隻數碼寶貝休息，在回合結束前，對方1隻數碼寶貝的DP值-12000。",
                "【安防】将对方的1只数码宝贝转换为休息状态，直到回合结束为止，对方1只数码宝贝的DP-12000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Bancho] Digimon: satisfies the waiver AND is a legal attacker.
    static BANCHO: CardDef = CardDef {
        number: "T-BAN",
        name: "バンチョーレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // non-yellow/green: only the waiver lets the Option be used
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BOSS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // color_waiver: a [Bancho]-named Digimon lets the Yellow·Green Option be used with no yellow/green card.
    #[test]
    fn color_waiver_with_bancho_name() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &BANCHO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-068".into()];
        g.players[0].battle.push(inst(1, &["T-BAN"])); // red, but [Bancho]/[Leomon] in name → waiver
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a [Bancho]/[Leomon]-named Digimon waives the colour requirement"
        );
    }

    // A high-DP opponent (survives -12000) so the suspend + debuff can be asserted on a live instance.
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "OppBig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    // [Main]: suspend the opponent, give it -12000 DP for the turn, then OFFER the [Bancho] attack
    // (declined here — the "may" is optional).
    #[test]
    fn main_suspends_debuffs_and_offers_attack() {
        let reg = Registry::new(vec![&CARD, &BANCHO, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-068".into()];
        let mut ban = inst(1, &["T-BAN"]); // the attacker candidate (unsuspended, prior turn)
        ban.entered_turn = 1;
        g.players[0].battle.push(ban);
        g.players[1].battle.push(inst(10, &["T-OB"])); // DP 13000 → survives -12000 (→ 1000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_attack_offer = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // suspend/debuff picks offer iid 10; the attacker pick offers iid 1.
                    if options.contains(&1) {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .unwrap()
                                .suspended
                        );
                        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 1000);
                    }
                    let pick = if options.contains(&1) { 1 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                // The only ChooseMode in this [Main] is the "may attack" target/decline offer.
                DecisionKind::ChooseMode { .. } => {
                    saw_attack_offer = true;
                    e.answer_choice(Answer::Number(0)) // decline the optional attack
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_attack_offer,
            "the [Bancho] Digimon's 'may attack' offer was made"
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "-12000 DP for the turn applied (13000 → 1000)"
        );
    }

    // [Security]: suspend + -12000 DP only — no attack clause (no ChooseMode attack offer).
    #[test]
    fn security_only_suspends_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &BANCHO, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        let mut atk = inst(9, &["T-OB"]); // p1 attacker, DP 13000 (survives -12000)
        atk.entered_turn = 1;
        g.players[1].battle.push(atk);
        // p0 (the defender) has a [Bancho] Digimon — but the [Security] box has NO attack clause.
        g.players[0].battle.push(inst(1, &["T-BAN"]));
        g.players[0].security = vec!["EX5-068".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_attack_offer = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if matches!(kind, DecisionKind::ChooseMode { .. }) {
                saw_attack_offer = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])), // suspend/debuff the p1 attacker
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!saw_attack_offer, "[Security] has no 'may attack' clause");
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            1000,
            "[Security] applied -12000 DP (13000 → 1000)"
        );
    }

    #[test]
    fn effect_attack_remains_available_after_paying_across_zero() {
        let reg = Registry::new(vec![&CARD, &BANCHO, &OPP_BIG, &OPP]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &[BANCHO.number]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.push(inst(10, &[OPP_BIG.number]));
        g.players[1].security = vec![OPP.number.into()];
        g.players[1].deck = vec![OPP.number.into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_attacker = false;
        for _ in 0..30 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    saw_attacker = true;
                    assert_eq!(e.game().memory, -8);
                    assert_eq!(crate::effective_dp(e.game(), &reg, 10), 1000);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert!(saw_attacker);
        assert_eq!(r, StepResult::Idle);
        assert!(e.committed().players[1].security.is_empty());
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
    }
}
