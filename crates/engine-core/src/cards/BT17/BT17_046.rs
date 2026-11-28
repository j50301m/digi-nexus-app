//! BT17-046 Gargomon（ガルゴモン） — Digimon / Green / Lv.4 / DP 6000 / play 6 / digivolve Green 2 from Lv.3
//!   / Champion / Vaccine / [Beastkin].
//! Effect: [On Deletion] You may play 1 [Terriermon] from your trash without paying the cost.
//! Inherited: [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! Security: (none)

use crate::card_query::catalog::bt17_046 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_046::PLAY_TERRIER_GATE;

/// "[Terriermon]" — a Digimon whose name contains "Terriermon" (alias-aware, §A7).
fn terriermon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_TERRIERMON.matches(&d)
}

fn on_deletion_play_terriermon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], terriermon, &PLAY_TERRIER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT17-046",
    name: "ガルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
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
            "[On Deletion] You may play 1 [Terriermon] from your trash without paying the cost.",
            "【消滅時】自分のトラッシュから、「テリアモン」1枚をコストを支払わずに登場できる。",
            "【消滅時】從我方廢卡區中，1張「大耳獸」不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的废弃区中，不支付费用登场1张“梗犬兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_play_terriermon(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TERRIER: CardDef = CardDef {
        number: "T-TER",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // inherited [All Turns]: while suspended +1000 DP.
    #[test]
    fn inherited_suspended_plus_1000() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-046", "T-CAR"], true));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "suspended → +1000 (inherited)"
        );
        g.players[0].battle[0].suspended = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "not suspended → base"
        );
    }

    // [On Deletion]: a stronger opponent deletes Gargomon in battle → may play [Terriermon] from trash.
    #[test]
    fn on_deletion_plays_terriermon_from_trash() {
        let reg = Registry::new(vec![&CARD, &TERRIER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent attacks p0's Gargomon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p1's turn → memory on p1's (turn player's) side, so the turn doesn't auto-end
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-046"], true)); // a legal (suspended) attack target
        g.players[0].trash = vec!["T-TER".into()];
        g.players[1].battle.push(inst(2, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Gargomon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TER")),
            "[Terriermon] played from trash for free"
        );
    }
}
