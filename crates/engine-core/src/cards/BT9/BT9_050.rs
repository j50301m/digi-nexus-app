//! BT9-050 Leomon (X Antibody)（レオモンX抗体） — Green/Blue Digimon, Lv.4, DP 5000, play cost 5, Champion,
//! [Beastkin]/[X Antibody], Vaccine.
//! Digivolve: Green/Blue Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Leomon]
//!         [All Turns] When this Digimon would be deleted in battle, you may play 1 [Leomon] from
//!         this Digimon's digivolution cards without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! The battle WouldSelf window runs before the original stack scatters. The optional play takes
//! the chosen original under-card directly; it neither prevents deletion nor retrieves a trash copy.
//! Q1847 requires the exact name [Leomon], not [Leomon (X Antibody)].
//!
//! References: §8-1-2-1.

use crate::card_query::catalog::bt9_050 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_050::PLAY_GATE;

/// A Digimon card whose NAME is exactly [Leomon] (alias-aware §2-3-1-1; Q1847 — NOT [Leomon (X
/// Antibody)], which is a different name).
fn is_leomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_LEOMON.matches(&d)
}

use crate::decision::prompt::catalog::bt9_050::PLAY_PICK;

fn would_be_deleted_play_leomon(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldBeDeletedSelf {
        iid, owner, cause, ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    if owner != ctx.controller
        || cause != Cause::Battle
        || ctx.self_iid.clone() != Some(iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx.game.instance(&iid) else {
        return Ok(Outcome::Nothing);
    };
    let candidates: Vec<_> = host
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, def)| is_leomon(*def))
        .map(|(index, source_id, _def)| (index, source_id.to_string()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_card_prompt(&iid, is_leomon, &PLAY_PICK),
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-050",
    name: "レオモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Leomon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("レオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When this Digimon would be deleted in battle, you may play 1 [Leomon] from this Digimon’s digivolution cards without paying its memory cost.",
            "【お互いのターン】このデジモンがバトルで消滅するとき、このデジモンの進化元から、「レオモン」1枚をコストを支払わずに登場できる。",
            "【雙方回合】此數碼寶貝在對戰中消滅時，從此數碼寶貝的進化元，1張「獅子獸」不需耗費消耗值即可登場。",
            "【双方的回合】当此数码宝贝通过战斗将要被消灭时，可以从此数码宝贝的进化源中，不支付费用登场1张“狮子兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldBeDeletedSelf,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_be_deleted_play_leomon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LEOMON: CardDef = CardDef {
        number: "T-LEO",
        name: "レオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEASTKIN],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Battle WouldSelf: play the original Leomon before the dying host's stack scatters.
    #[test]
    fn plays_original_leomon_before_battle_deletion() {
        let reg = Registry::new(vec![&CARD, &LEOMON, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1 attacks); Leomon(X) belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        // p0's Leomon(X) (5000) over a [Leomon] digivolution card, suspended → a valid target.
        g.players[0]
            .battle
            .push(inst(1, &["T-LEO", "BT9-050"], true));
        // p1's big attacker deletes it in battle.
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[0].trash.push(LEOMON.number.into());
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(
            e.game().players[0].battle.iter().any(|i| i.iid == 1),
            "Would question before stack scatters"
        );
        assert_eq!(e.game().players[0].trash, [LEOMON.number]);
        e = Engine::restore(e.snapshot(), &reg);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // yes: play the Leomon
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Leomon(X) deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LEO")),
            "the original [Leomon] was played from under the host"
        );
        assert_eq!(c.memory, 0, "played for free");
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|c| *c == LEOMON.number)
                .count(),
            1,
            "the preexisting trash copy remains"
        );
    }

    // Declining the gate plays nothing (the Leomon stays in the trash).
    #[test]
    fn decline_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &LEOMON, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["T-LEO", "BT9-050"], true));
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-LEO"),
            "the Leomon stays in trash"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LEO")),
            "nothing was played"
        );
    }

    // No [Leomon] among the digivolution cards (a fresh single-card stack) → no offer.
    #[test]
    fn no_offer_without_a_leomon_under_card() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT9-050"], true)); // single-card stack
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        // The deletion settles with no replay decision.
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "deleted with no replay"
        );
    }
}
