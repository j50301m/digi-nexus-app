//! BT15-066 Machinedramon（ムゲンドラモン） — Digimon / Black / Lv.6 / DP 11000 / play 11 / digivolve Black 3 from Lv.5 /
//!   Mega / Virus / [Machine]/[Dark Masters].
//! [Effect]
//!   [On Play] [When Attacking] ＜De-Digivolve 2＞ 1 of your opponent's Digimon.
//!   [Your Turn] This Digimon can only digivolve into white Digimon.
//!   [End of Opponent's Turn] Delete this Digimon. Then, you may play 1 Digimon card with the
//!     [Dark Masters] trait, other than [Machinedramon], from your hand without paying the cost.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! [Security] (none)
//! Q&A: Q2514 (set-wide) — a Dark Masters PLAYED BY this `[End of Opponent's Turn]` does NOT re-fire
//!   its OWN `[End of Opponent's Turn]` this turn (it entered after the EOT triggers were collected);
//!   so the self-replace doesn't loop. Q2553 — "only digivolve into white Digimon" ALLOWS a 2-colour
//!   Digimon that includes white.

use crate::card_query::catalog::bt15_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_066::DEDIGIV_PICK;

/// "a white Digimon card" — its colours INCLUDE white (Q2553: a 2-colour card with white qualifies).
fn into_white(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::White)
}

/// "a Digimon card with the [Dark Masters] trait, other than [Machinedramon]".
fn dark_masters_not_machinedramon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt15_066::TRAIT_EXACT_1.matches(&d)
        && !query::NAME_EXACT_MACHINEDRAMON.matches(&d)
}
fn dedigivolve2(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 2,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

fn end_of_opponent_turn(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: me }],
        |ctx, _| play_one_card_from_zones_step(ctx, &[Zone::Hand], dark_masters_not_machinedramon),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-066",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::DARK_MASTERS],
    // [Your Turn] this Digimon can only digivolve into white Digimon (Q2553).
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
                "[On Play] [When Attacking] ＜De-Digivolve 2＞ 1 of your opponent's Digimon.",
                "【登場時】【アタック時】相手のデジモン1体を≪退化2≫。",
                "【登場時】【攻擊時】將對方1隻數碼寶貝《退化2》。",
                "【登场时】【攻击时】将对方的1只数码宝贝《退化2》。",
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
                "[End of Opponent’s Turn] Delete this Digimon. Then, you may play 1 Digimon card with the [Dark Masters] trait, other than [Machinedramon], from your hand without paying the cost.",
                "【相手のターン終了時】このデジモンを消滅させる。その後、自分の手札から、「ムゲンドラモン」以外の特徴に「ダークマスターズ」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【對方回合結束時】消滅此數碼寶貝。之後，從我方手牌中，1張「機械邪龍獸」以外擁有「黑暗四天王」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合结束时】消灭此数码宝贝。此后，可以从我方的手牌中，不支付费用登场1张“无限龙兽”以外的拥有“黑暗四天王”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::DigivolveInto(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon can only digivolve into white Digimon.",
                "【自分のターン】このデジモンは白のデジモンにしか進化できない。",
                "【我方回合】此數碼寶貝只能進化成白色的數碼寶貝。",
                "【我方的回合】此数码宝贝只能进化成白色数码宝贝。",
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
                run: |ctx| dedigivolve2(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve2(ctx),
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-OM",
        name: "OppMid",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER_DM: CardDef = CardDef {
        number: "T-DM",
        name: "ピエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: ＜De-Digivolve 2＞ peels the top 2 of the opponent's Lv.5 (3-card stack → Lv.3).
    #[test]
    fn on_play_dedigivolves_two() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_MID, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-066".into()];
        // opponent Lv.5 over Lv.4 over Lv.3 (3 cards) → De-Digivolve 2 → Lv.3 top.
        g.players[1]
            .battle
            .push(inst(10, &["T-OB", "T-OM", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OB"),
            "now a Lv.3 top"
        );
        assert_eq!(opp.stack().len(), 1, "the top 2 were peeled");
    }

    // [When Attacking]: same ＜De-Digivolve 2＞ effect, fired by declaring an attack.
    #[test]
    fn when_attacking_dedigivolves_two() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_MID, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-066"]));
        g.players[1]
            .battle
            .push(inst(10, &["T-OB", "T-OM", "T-OT"]));
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-OB".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(
            opp.stack().len(),
            1,
            "the top 2 were peeled by [When Attacking]"
        );
    }

    // [End of Opponent's Turn]: delete self, then play another [Dark Masters] from hand free.
    #[test]
    fn eot_deletes_self_and_plays_other_dark_masters() {
        let reg = Registry::new(vec![&CARD, &OTHER_DM]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn; Machinedramon is p0's
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-066"]));
        g.players[0].hand = vec!["T-DM".into()];
        let mut e = Engine::new(g, &reg);
        // End p1's turn (handover) → [End of Opponent's Turn] fires for p0.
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
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Machinedramon deleted itself"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
            "another [Dark Masters] was played from hand for free"
        );
    }

    // digivolve_into: only white targets are legal digivolve targets (Q2553).
    #[test]
    fn digivolve_into_white_only() {
        static WHITE_TARGET: CardDef = CardDef {
            number: "T-WT",
            name: "Whitemon",
            card_type: CardType::Digimon,
            colors: &[Color::White, Color::Black],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            ..CardDef::EMPTY
        };
        static BLACK_TARGET: CardDef = CardDef {
            number: "T-BT",
            name: "Blackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            ..CardDef::EMPTY
        };
        assert!(
            into_white(LiveCard::loose(&WHITE_TARGET)),
            "a white (incl. 2-colour with white) Digimon is a legal target"
        );
        assert!(
            !into_white(LiveCard::loose(&BLACK_TARGET)),
            "a mono-black Digimon is not a legal target"
        );
        assert!(
            CARD.digivolve_into.is_some(),
            "the white-only restriction is wired"
        );
    }

    // inherited ＜Reboot＞ on the carrier.
    #[test]
    fn inherited_grants_reboot() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-066", "T-TOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "carrier gains inherited ＜Reboot＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
