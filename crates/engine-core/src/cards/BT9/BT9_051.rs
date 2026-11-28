//! BT9-051 Panjyamon (X Antibody)（パンジャモンX抗体） — Green/Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Beastkin]/[X Antibody], Vaccine.
//! Digivolve: Green/Blue Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Panjyamon]
//!         Treat this card/Digimon as if it also has [Leomon] in its name.
//!         [All Turns] When this Digimon would be deleted in battle, you may play 1 [Leomon] from
//!         this Digimon's digivolution cards without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[All Turns]`: the battle WouldSelf window plays the selected original under-card before
//!   the stack scatters, without preventing deletion. Exact [Leomon] is required (Q1847/1848).
//!
//! References: Q1848, §2-3-4-4, §8-1-2-1.

use crate::card_query::catalog::bt9_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_051::PLAY_GATE;

/// A Digimon card whose NAME is exactly [Leomon] (alias-aware §2-3-1-1; Q1847 — NOT a different name).
fn is_leomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_LEOMON.matches(&d)
}

use crate::decision::prompt::catalog::bt9_051::PLAY_PICK;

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
    number: "BT9-051",
    name: "パンジャモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Panjyamon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("パンジャモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::X_ANTIBODY],
    also_having: &["レオモン"],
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
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // also_having: Panjyamon (X) is treated as having [Leomon] in its name (CONTAINS form, Q1848).
    #[test]
    fn also_treated_as_leomon_in_name() {
        assert!(
            test_name_contains(&CARD, "レオモン"),
            "qualifies for [Leomon] in its name"
        );
        // §2-3-4-4 (Ver.4.1) + Q1848: the having-form (Rule) counts ONLY for "[Leomon] in its
        // name" reads — it never makes this a card WITH THE NAME [Leomon].
        assert!(
            test_name_contains(&CARD, "レオモン"),
            "having [Leomon] in its name (contains read)"
        );
        assert!(
            !test_name_is(&CARD, "レオモン"),
            "Q1848: an exact-name [Leomon] read must NOT match"
        );
    }

    // Battle WouldSelf plays the original Leomon before the stack scatters.
    #[test]
    fn plays_leomon_on_battle_deletion() {
        let reg = Registry::new(vec![&CARD, &LEOMON, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["T-LEO", "BT9-051"], true));
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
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
        assert!(!e.game().players[0].trash.iter().any(|c| c == LEOMON.number));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            ));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Panjyamon(X) deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LEO")),
            "the original [Leomon] was played from under the host"
        );
    }
}
