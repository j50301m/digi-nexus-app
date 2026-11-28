//! BT24-010 Greymon（グレイモン） — Digimon / Red+Black / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Dinosaur]/[Titan]/[TS].
//! Digivolve: Red/Black Lv.3: Cost 3 (§4-24 — TWO single-colour OR lines, never `&[Red, Black]`).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon] in name or w/[TS] trait: Cost 2
//!   (an OR → two more lines: name-contains "Agumon" / traits ["TS"]).
//! [Effect]
//!   ＜Blocker＞
//!   [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Inherited]
//!   ＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's
//!   unsuspended Digimon with the highest DP.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_010::DEDIGI_PICK;

/// `[On Deletion]`: ＜De-Digivolve 1＞ 1 of your opponent's Digimon (mandatory).
fn on_deletion(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}
pub static CARD: CardDef = CardDef {
    number: "BT24-010",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed dual-colour line = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Agumon] in name OR w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DINOSAUR,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "【消滅時】相手のデジモン1体を≪退化1≫。",
            "【消滅時】將對方1隻數碼寶貝《退化1》。",
            "【消灭时】将对方的1只数码宝贝《退化1》。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // §4-24 discipline: every digivolve line is single-colour; the special lines carry
    // name-contains / trait forms at cost 2.
    #[test]
    fn digivolve_lines_are_single_colour_or_split() {
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour requirement must be two single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("アグモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 2)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [On Deletion]: Greymon deleted → the picked opponent Digimon is de-digivolved by 1.
    #[test]
    fn on_deletion_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-010"])); // Greymon (about to be deleted)
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        g.players[1].battle.push(inst(11, &["T-L3", "T-L4"])); // a stacked opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Greymon was deleted"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-L3".to_string()],
            "＜De-Digivolve 1＞ peeled the top back to the Lv.3"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-L4"),
            "the peeled top was trashed"
        );
    }

    // Inherited ＜Raid＞: the carrier with Greymon buried HAS the keyword; without it, not.
    #[test]
    fn inherited_grants_raid_to_carrier() {
        let reg = Registry::new(vec![&CARD, &L4]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-010", "T-L4"])); // Greymon buried
        g.players[0].battle.push(inst(2, &["T-L4"])); // control: no Greymon
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Raid, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Raid),
            "carrier gains ＜Raid＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Raid),
            "control has no ＜Raid＞"
        );
    }
}
