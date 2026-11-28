//! BT3-006 DemiMeramon（プチメラモン） — Purple Digi-Egg, Lv.2, In-Training, [Flame].
//! Effect: (none)
//! Inherited: [On Deletion] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card
//!            in your hand.
//! Security: (none)
//!
//! Inherited `[On Deletion]` (`ActiveAt::Inherited`, ST6-01 Pagumon idiom): when the Digimon
//! DemiMeramon sits under is deleted, the carried egg is deleted too (§4-3-3 / §15-3-4 "this
//! card"), firing this box. "＜Draw 1＞ then trash 1 card in your hand" = the shared
//! `common::draw_one_then_trash_one` (it already carries its prompt; the trash picks from the hand
//! the draw produced, so the just-drawn card is trashable).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-006",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
            "【消滅時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
            "【消滅時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方1張手牌。",
            "【消灭时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_one_then_trash_one(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn same_number_deletion_sources_keep_their_public_positions_after_restore() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt8_084::CARD,
            &crate::cards::card_st1_12::CARD,
            &crate::cards::card_st1_16::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -10;
        g.next_iid = 20;
        // A DNA stack after its other digivolution cards have been removed.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-006", "BT3-006", "BT8-084"], false));
        g.players[0].deck = vec!["ST1-12".into(); 4];
        g.players[1].battle.push(stack_of(2, &["ST1-12"], false));
        g.players[1].hand = vec!["ST1-16".into()];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut chose_source = false;
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let choice = e.decision().unwrap().clone();
            let answer = match choice.kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                DecisionKind::ChoosePendingEffect { options } => {
                    assert_eq!(options.len(), 2);
                    let labels: Vec<_> = options
                        .iter()
                        .map(|o| o.copy_position.as_ref().unwrap().en.as_ref())
                        .collect();
                    assert!(
                        labels
                            .iter()
                            .any(|s| s.contains("before deletion: Digivolution card 1"))
                    );
                    assert!(
                        labels
                            .iter()
                            .any(|s| s.contains("before deletion: Digivolution card 2"))
                    );
                    let json = serde_json::to_string(&e.snapshot()).unwrap();
                    e = Engine::restore(serde_json::from_str(&json).unwrap(), &reg);
                    assert_eq!(e.decision(), Some(&choice));
                    chose_source = true;
                    Answer::Number(1)
                }
                other => panic!("unexpected choice: {other:?}"),
            };
            result = e.answer_choice(answer);
        }
        assert!(chose_source);
        assert_eq!(result, StepResult::Idle);
        assert!(e.committed().players[0].battle.is_empty());
        assert_eq!(e.committed().players[0].deck.len(), 2);
    }

    #[test]
    fn on_deletion_draws_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p1 attacks p0's host)
        g.phase = Phase::Main;
        g.turn_count = 2;
        // p0's host with DemiMeramon as a digivolution card, suspended so it can be attacked.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-006", "T-HOST"], true));
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[0].hand = vec!["T-ATK".into()]; // a card to trash
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false)); // 5000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // host deleted
        assert_eq!(c.players[0].deck.len(), 1); // drew 1
        // Drew 1 (hand 1→2) then trashed 1 (→1): net hand size 1.
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 then trashed 1");
    }
}
