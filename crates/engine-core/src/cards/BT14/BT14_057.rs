//! BT14-057 ChuuChuumon（チューチューモン） — Digimon / Black,Purple / Lv.3 / DP 2000 / play 3 / digivolve Black,Purple 1 from Lv.2
//! Traits: Beast / Bagra Army / Twilight · Form Rookie · Attribute Virus
//! [Effect] [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! [Inherited] ＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)
//! [Security] (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-057",
    name: "チューチューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    prints_save: true, // prints the bare ＜Save＞ ([On Deletion] ＜Save＞)
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::BAGRA_ARMY,
        crate::TypeTrait::TWILIGHT,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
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
            "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
            "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
            "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
            "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| save_on_deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A tiny activator that deletes iid 1 (stand-in for an opponent's deletion effect).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    #[test]
    fn prints_save_and_two_colour_lines() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 1)
        );
    }

    // [On Deletion] ＜Save＞: when deleted, may place this card under one of your Tamers.
    #[test]
    fn save_on_deletion_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-057"])); // the ＜Save＞ Digimon
        g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer to save it under
        g.players[0].battle.push(inst(3, &["T-DEL"])); // the deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "ChuuChuumon left the field"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT14-057"),
            "ChuuChuumon was placed under the Tamer (＜Save＞)"
        );
    }

    // Inherited ＜Blocker＞ on the carrier.
    #[test]
    fn inherited_blocker_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT14-057", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
