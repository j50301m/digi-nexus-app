//! BT15-079 Piedmon（ピエモン） — Digimon / Purple / Lv.6 / DP 11000 / play 11 / digivolve Purple 3 from Lv.5
//!   / Mega / Virus / [Wizard]/[Dark Masters].
//! Effect: [On Play] [When Attacking] Delete 1 of your opponent's unsuspended Digimon.
//!         [Your Turn] This Digimon can only digivolve into white Digimon.
//!         [End of Opponent's Turn] Delete this Digimon. Then, you may play 1 Digimon card with the
//!           [Dark Masters] trait, other than [Piedmon], from your hand without paying the cost.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!           battled.)
//! Security: (none)
//! Q&A: Q2514 (set-wide) — a [Dark Masters] PLAYED BY this `[End of Opponent's Turn]` does NOT re-fire
//!   its OWN `[End of Opponent's Turn]` this turn (it entered after the EOT triggers were collected), so
//!   the self-replace doesn't loop. Q2574 — "only digivolve into white Digimon" ALLOWS a 2-colour
//!   Digimon that includes white.

use crate::card_query::catalog::bt15_079 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_079::DELETE_PICK;

/// "a white Digimon card" — its colours INCLUDE white (Q2574: a 2-colour card with white qualifies).
fn into_white(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::White)
}

/// "a Digimon card with the [Dark Masters] trait, other than [Piedmon]".
fn dark_masters_not_piedmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt15_079::TRAIT_EXACT_1.matches(&d)
        && !query::NAME_EXACT_1.matches(&d)
}

fn delete_unsuspended(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &DELETE_PICK,
    )? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Delete { iid: target }])),
        None => Ok(Outcome::Nothing),
    }
}

fn end_of_opponent_turn(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: me }],
        |ctx, _| play_one_card_from_zones_step(ctx, &[Zone::Hand], dark_masters_not_piedmon),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-079",
    name: "ピエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::DARK_MASTERS],
    // [Your Turn] this Digimon can only digivolve into white Digimon (Q2574).
    digivolve_into: Some(DigivolveIntoRestriction {
        turn: TurnScope::YourTurn,
        accept: into_white,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] Delete 1 of your opponent's unsuspended Digimon.",
                "【登場時】【アタック時】アクティブ状態の相手のデジモン1体を消滅させる。",
                "【登場時】【攻擊時】消滅對方1隻活動狀態的數碼寶貝。",
                "【登场时】【攻击时】消灭对方1只处于活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] Delete this Digimon. Then, you may play 1 Digimon card with the [Dark Masters] trait, other than [Piedmon], from your hand without paying the cost.",
                "【相手のターン終了時】このデジモンを消滅させる。その後、自分の手札から、「ピエモン」以外の特徴に「ダークマスターズ」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【對方回合結束時】消滅此數碼寶貝。之後，從我方手牌中，1張「小丑皇」以外擁有「黑暗四天王」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合结束时】消灭此数码宝贝。此后，可以从我方的手牌中，不支付费用登场1张“小丑皇”以外的拥有“黑暗四天王”特征的数码宝贝卡牌。",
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
                run: |ctx| delete_unsuspended(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_unsuspended(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_opponent_turn(ctx),
            },
        ),
    ],
    // inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_UP: CardDef = CardDef {
        number: "T-OUP",
        name: "OppUnsuspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_SUS: CardDef = CardDef {
        number: "T-OSUS",
        name: "OppSuspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER_DM: CardDef = CardDef {
        number: "T-DM",
        name: "メタルシードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: delete an UNSUSPENDED opponent Digimon (the suspended one is not a target).
    #[test]
    fn on_play_deletes_unsuspended_only() {
        let reg = Registry::new(vec![&CARD, &OPP_UP, &OPP_SUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-079".into()];
        g.players[1].battle.push(inst(10, &["T-OUP"], false)); // unsuspended → targetable
        g.players[1].battle.push(inst(11, &["T-OSUS"], true)); // suspended → not targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "only the unsuspended opponent is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "unsuspended opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "suspended opponent survives"
        );
    }

    // [When Attacking]: delete an UNSUSPENDED opponent Digimon, driven via an actual attack (separate
    // effect slot from [On Play]'s identical body).
    #[test]
    fn when_attacking_deletes_unsuspended_only() {
        let reg = Registry::new(vec![&CARD, &OPP_UP, &OPP_SUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-079"], false));
        g.players[1].battle.push(inst(10, &["T-OUP"], false)); // unsuspended → targetable
        g.players[1].battle.push(inst(11, &["T-OSUS"], true)); // suspended → not targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "only the unsuspended opponent is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "unsuspended opponent deleted on attack"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "suspended opponent survives"
        );
    }

    // [End of Opponent's Turn]: delete self, then play another [Dark Masters] from hand free.
    #[test]
    fn eot_deletes_self_and_plays_other_dark_masters() {
        let reg = Registry::new(vec![&CARD, &OTHER_DM]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn; Piedmon is p0's
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-079"], false));
        g.players[0].hand = vec!["T-DM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Piedmon deleted itself"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
            "another [Dark Masters] was played from hand for free"
        );
    }

    // digivolve_into: only white targets are legal digivolve targets (Q2574).
    #[test]
    fn digivolve_into_white_only() {
        static WHITE_TARGET: CardDef = CardDef {
            number: "T-WT",
            name: "Whitemon",
            card_type: CardType::Digimon,
            colors: &[Color::White, Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            ..CardDef::EMPTY
        };
        static PURPLE_TARGET: CardDef = CardDef {
            number: "T-PT",
            name: "Purplemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            ..CardDef::EMPTY
        };
        assert!(
            into_white(LiveCard::loose(&WHITE_TARGET)),
            "a white (incl. 2-colour with white) Digimon is legal (Q2574)"
        );
        assert!(
            !into_white(LiveCard::loose(&PURPLE_TARGET)),
            "a mono-purple Digimon is not legal"
        );
        assert!(
            CARD.digivolve_into.is_some(),
            "the white-only restriction is wired"
        );
    }

    // inherited ＜Retaliation＞ on the carrier.
    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT15-079", "T-CAR"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "carrier gains inherited ＜Retaliation＞"
        );
    }
}
