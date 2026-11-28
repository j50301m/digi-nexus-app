//! BT3-075 Craniamon（クレニアムモン） — Black Digimon, Lv.6, DP 12000, play cost 13, [Holy Warrior]/[Royal Knight], Vaccine.
//! Digivolve: Black Lv.5: Cost 4.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//!         [All Turns] Your Digimon with ＜Blocker＞ can't be deleted by your opponent's effects.
//! Inherited: (none)
//! Security: (none)
//! Q1096: Battle and DP-zero rule deletions are unaffected.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-075",
    name: "クレニアムモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::Always,
        apply: PersistentApply::RecipientConditional {
            condition: |ctx| {
                ctx.self_iid
                    .clone()
                    .as_ref()
                    .is_some_and(|iid| ctx.has_keyword(iid, Property::Blocker))
            },
            grants: &[NonKeywordModifier::Immune(
                Immunity::DeletionByOpponentEffects,
            )],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A friendly Digimon WITH ＜Blocker＞ (printed) — protected; one WITHOUT — not.
    static BLOCKER_MON: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN_MON: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The persistent surfaces `Immune(DeletionByOpponentEffects)` on every friendly ＜Blocker＞
    // Digimon (incl. Craniamon itself), and NOT on a friendly non-＜Blocker＞ one. Revert the
    // KeywordReader / the ＜Blocker＞ read and the immunity never lands.
    #[test]
    fn friendly_blocker_digimon_gain_deletion_by_effects_immunity() {
        let reg = Registry::new(vec![&CARD, &BLOCKER_MON, &PLAIN_MON]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-075"])); // Craniamon (has ＜Blocker＞ itself)
        g.players[0].battle.push(inst(2, &["T-BLK"])); // friendly ＜Blocker＞ Digimon
        g.players[0].battle.push(inst(3, &["T-PLN"])); // friendly non-＜Blocker＞ Digimon
        g.players[1].battle.push(inst(10, &["T-BLK"])); // an OPPONENT ＜Blocker＞ (not protected)
        let blk = Modifier::Immune(Immunity::DeletionByOpponentEffects);
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&blk),
            "Craniamon itself protected"
        );
        assert!(
            crate::collect_modifiers(&g, &reg, 2).contains(&blk),
            "friendly ＜Blocker＞ protected"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 3).contains(&blk),
            "non-＜Blocker＞ not protected"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 10).contains(&blk),
            "opponent ＜Blocker＞ not protected"
        );
    }

    // End-to-end: an opponent's effect can't delete a protected friendly ＜Blocker＞ Digimon.
    #[test]
    fn opponent_effect_cannot_delete_protected_blocker() {
        // A foe whose [Main] tries to delete 1 opponent Digimon.
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(iid) =
                            ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                        else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(iid),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLOCKER_MON, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // the killer's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-075"])); // Craniamon → grants the immunity
        g.players[0].battle.push(inst(2, &["T-BLK"])); // a protected friendly ＜Blocker＞
        g.players[1].battle.push(inst(10, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2])); // try to delete the protected ＜Blocker＞
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the opponent's effect could not delete the protected ＜Blocker＞ Digimon"
        );
    }

    // (Q1096 scope): "by your OPPONENT's effects" — your OWN effect still deletes your
    // protected ＜Blocker＞ Digimon. Revert the grant to the unscoped `DeletionByEffects` → the
    // own-side deletion is wrongly blocked → this fails.
    #[test]
    fn own_effect_still_deletes_protected_blocker() {
        // p0's own [Main]: delete p0's iid 2 (the protected ＜Blocker＞).
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLOCKER_MON, &OWN_DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-075"])); // Craniamon fields the protection
        g.players[0].battle.push(inst(2, &["T-BLK"])); // the protected friendly ＜Blocker＞
        g.players[0].battle.push(inst(3, &["T-ODEL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 3 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "YOUR OWN effect deletes your protected ＜Blocker＞ (the card only bars the opponent's)"
        );
    }

    // Q1096: "They can still be deleted by … being reduced to zero DP" — the §17 DP→0 rule check
    // (`Cause::DpZero`, `by_player: None`) is not "an opponent's effect". Revert to the unscoped
    // `DeletionByEffects` (which gates `DpZero`) → the rule deletion is wrongly blocked → fails.
    #[test]
    fn dp_zero_rule_deletion_not_prevented() {
        // An opponent [Main] that reduces iid 2's DP by 5000 (T-BLK has 5000 → 0).
        static REDUCER: CardDef = CardDef {
            number: "T-RED",
            name: "Reducemon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(2),
                                delta: -5000,
                                duration: crate::DurationData::UntilNextTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLOCKER_MON, &REDUCER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-075"]));
        g.players[0].battle.push(inst(2, &["T-BLK"])); // protected, 5000 DP
        g.players[1].battle.push(inst(10, &["T-RED"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 10 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "DP reduced to 0 → the §17 rule check deletes it despite the opponent-effect immunity"
        );
    }
}
