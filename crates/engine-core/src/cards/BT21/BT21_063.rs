//! BT21-063 Gumdramon（ガムドラモン） — Purple/Red Digimon, Lv.3, DP 1000, play cost 3, Rookie, Vaccine,
//! [Mini Dragon]/[Hero].
//! Digivolve: Purple/Red Lv.2: Cost 1.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/＜Save＞ in text or w/[Hero] trait:
//!           Cost 0
//!         [On Play] By trashing 1 card with ＜Save＞ in its text or the [Hero] trait from your hand,
//!           ＜Draw 2＞.
//!         [On Deletion] ＜Save＞
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_063::TRASH_GATE;
use crate::decision::prompt::catalog::bt21_063::TRASH_PICK;

/// "a card with ＜Save＞ in its text or the [Hero] trait" — a bare-`&CardDef` predicate
/// (＜Save＞ in text = `crate::prints_save`; [Hero] is a rule-trait-aware trait).
fn save_text_or_hero(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt21_063::SAVE_TEXT.matches(&d)
        || crate::card_query::catalog::bt21_063::TRAIT_EXACT_1.matches(&d)
}
pub static CARD: CardDef = CardDef {
    number: "BT21-063",
    prints_save: true,
    name: "ガムドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/＜Save＞ in text: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Hero] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::HERO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞",
                "【消滅時】≪セーブ≫",
                "【消滅時】《儲存》",
                "【消灭时】《保存》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card with ＜Save＞ in its text or the [Hero] trait from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、≪セーブ≫の記述があるか特徴に「ヒーロー」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張有記載《儲存》或擁有「英雄」特徵的卡片，並《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张记述有《保存》或拥有“HERO”特征的卡牌，并《抽2张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| save_text_or_hero(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A [Hero]-trait card (qualifies for the trash) and a plain card (does not).
    static HEROCARD: CardDef = CardDef {
        number: "T-HERO",
        name: "Heromon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &HEROCARD, &PLAIN])
    }

    #[test]
    fn data_lines() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(CARD.digivolve[2].prints_save);
        assert_eq!(CARD.digivolve[3].traits, &["ヒーロー"]);
        // dual-colour authored as two single-colour OR-lines (never `&[Purple, Red]`).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play]: trash a [Hero]-trait card → draw 2.
    #[test]
    fn on_play_trash_hero_draw_two() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-063".into(), "T-HERO".into()];
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
            c.players[0].trash.iter().any(|x| x == "T-HERO"),
            "the [Hero] card trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 2 (started 0 after playing both)"
        );
    }

    // [On Deletion] ＜Save＞: when deleted, may place this card under one of your Tamers.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        static TAMER: CardDef = CardDef {
            number: "T-TM63",
            name: "Tamer63mon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL63",
            name: "Deletermon63",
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
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-063"])); // the ＜Save＞ Digimon
        g.players[0].battle.push(inst(2, &["T-TM63"])); // a Tamer to save it under
        g.players[0].battle.push(inst(3, &["T-DEL63"])); // the deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(vec![
                    *options.first().expect("Tamer destination"),
                ])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Gumdramon left the field"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT21-063"),
            "Gumdramon was placed under the Tamer (＜Save＞)"
        );
    }

    // No qualifying hand card → the trash/draw is not offered.
    #[test]
    fn no_trash_without_qualifier() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-063".into(), "T-PL".into()];
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-PL".to_string()],
            "no draw, no trash"
        );
    }
}
