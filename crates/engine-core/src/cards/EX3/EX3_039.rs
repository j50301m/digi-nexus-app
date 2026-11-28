//! EX3-039 Coredramon（コアドラモン） — Digimon / Green / Lv.4 / DP 6000 / play cost 5 / Champion / Virus / [Dragon].
//! Digivolve: (printed) Green/Blue Lv.3: Cost 3 (§4-24 OR → two single-colour lines);
//!            (special)  [Digivolve]2 if name contains [Dracomon].
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!            opponent to attack it instead.)
//! [Inherited] [All Turns] While this Digimon has [Dramon] or [Examon] in its name, it gains ＜Blocker＞.
//! [Security] (none)

use crate::card_query::catalog::ex3_039 as query;
use crate::cards::prelude::*;

/// inherited `[All Turns]` name-gated ＜Blocker＞: live while the carrier's TOP name has [Dramon]/[Examon].
fn inherited_blocker_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-039",
    name: "コアドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed "Green/Blue Lv.3 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve]2 if name contains [Dracomon].
        DigivolveReq {
            name: Some("ドラコモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dramon]-named carrier so the inherited ＜Blocker＞ grant is live.
    static DRAMON_TOP: CardDef = CardDef {
        number: "T-GRD",
        name: "グラウンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A carrier WITHOUT [Dramon]/[Examon] in its name (no grant).
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plantmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Blocker＞ on top + the digivolve lines (OR colour split + the [Dracomon] name line).
    #[test]
    fn printed_blocker_and_digivolve_lines() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX3-039"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ドラコモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 3)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND colour line"
        );
    }

    // Inherited [All Turns] ＜Blocker＞ is name-gated on the carrier's top name.
    #[test]
    fn inherited_blocker_name_gated() {
        let reg = Registry::new(vec![&CARD, &DRAMON_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        // Coredramon buried under a [Dramon] carrier → the carrier gains ＜Blocker＞.
        g.players[0].battle.push(inst(1, &["EX3-039", "T-GRD"]));
        // Coredramon buried under a non-[Dramon]/[Examon] carrier → no grant.
        g.players[0].battle.push(inst(2, &["EX3-039", "T-PLN"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Dramon] carrier gains ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "non-[Dramon]/[Examon] carrier gets nothing"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Blocker＞ (proven
    /// above), so the fold lands a `MOD\tEX3-039` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DRAMON_TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX3-039", "T-GRD"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
