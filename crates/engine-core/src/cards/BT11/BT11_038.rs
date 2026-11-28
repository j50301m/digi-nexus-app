//! BT11-038 Angemon（エンジェモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Champion, [Angel], Vaccine.
//! Digivolve: Yellow/Purple Lv.3: Cost 2.
//! Effect: [On Deletion] If you have a purple Digimon or Tamer in play, you may play 1 [Devimon] from
//!           your trash without paying the cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed Yellow/Purple Lv.3 cost 2 line authored as TWO single-colour OR lines
//!   (Yellow Lv.3 cost 2, Purple Lv.3 cost 2) per the BT8 2-colour convention.
//!
//! - effect[0] `[On Deletion]`: IF the controller has a purple Digimon OR Tamer in play (EFFECTIVE
//!   colours — a treated-as-purple card counts) → "you may play 1 [Devimon] from your trash without
//!   paying the cost". Q2072: if THIS card and all the controller's purple cards are deleted at the
//!   SAME TIME, the effect does NOT activate — the simultaneous rule-check sweep removes every
//!   deleted card BEFORE the `[On Deletion]` triggers resolve (§17-1-3), so the post-removal board
//!   read sees no purple → no fire. A labeled gate, then a labeled pick of a [Devimon] in trash. No
//!   purple in play OR no [Devimon] in trash → no play offered.

use crate::card_query::catalog::bt11_038 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_038::PLAY_DEVIMON_GATE;

/// "1 [Devimon]" — the play candidate (alias-aware name; a Digimon).
fn devimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

/// Whether the controller has any battle-area card (Digimon OR Tamer) whose EFFECTIVE colours
/// include Purple — read AFTER the deletion sweep (Q2072: simultaneous purple removal → no purple
/// left → no fire). `effective_colors` includes printed ∪ AddColor (a treated-as-purple counts).
fn has_purple_in_play(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    {
        ctx.game.battle(p).any(|inst| {
            ctx.game
                .effective_colors(ctx.registry, &inst.iid())
                .contains(&Color::Purple)
        })
    }
}

fn on_deletion_play_devimon(ctx: &ActivationCtx) -> RunResult {
    if !has_purple_in_play(ctx) {
        return Ok(Outcome::Nothing); // Q2072: no purple left → no fire
    }
    // "you may play 1 [Devimon] from your trash without paying the cost".
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], devimon, &PLAY_DEVIMON_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT11-038",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If you have a purple Digimon or Tamer in play, you may play 1 [Devimon] from your trash without paying the cost.",
            "【消滅時】紫の自分のデジモンかテイマーがいるとき、自分のトラッシュから、「デビモン」1枚をコストを支払わずに登場できる。",
            "【消滅時】場上存在我方紫色的數碼寶貝或馴獸師時，從我方廢卡區中，1張「惡魔獸」不需耗費消耗值即可登場。",
            "【消灭时】当我方的场上存在紫色数码宝贝或紫色驯兽师时，可以从我方的废弃区中，不支付费用登场1张“恶魔兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_play_devimon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DEVIMON: CardDef = CardDef {
        number: "T-DEVI",
        name: "デビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    // A purple Tamer that satisfies the "purple in play" gate.
    static PUR_TAMER: CardDef = CardDef {
        number: "T-PTAM",
        name: "Purple Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, susp: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(susp)
    }

    // [On Deletion]: Angemon dies (battle), a purple Tamer is in play → play [Devimon] from trash free.
    #[test]
    fn on_deletion_plays_devimon_with_purple_in_play() {
        let reg = Registry::new(vec![&CARD, &DEVIMON, &PUR_TAMER, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks p0's suspended Angemon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT11-038", true)); // 5000, suspended
        g.players[0].battle.push(inst(2, "T-PTAM", false)); // purple Tamer → gate passes
        g.players[1].battle.push(inst(10, "T-BIG", false)); // 15000 attacker
        g.players[0].trash = vec!["T-DEVI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEVI")),
            "[Devimon] played from trash for free"
        );
    }

    // Q2072: with NO purple in play (only Angemon, which is yellow), the effect doesn't fire.
    #[test]
    fn on_deletion_no_fire_without_purple() {
        let reg = Registry::new(vec![&CARD, &DEVIMON, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT11-038", true));
        g.players[1].battle.push(inst(10, "T-BIG", false));
        g.players[0].trash = vec!["T-DEVI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(gates, 0, "no purple in play → effect doesn't fire");
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEVI"))
        );
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 2)
        );
    }
}
