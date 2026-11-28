//! BT2-068 Impmon（インプモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Evil], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Deletion] Trash the top 3 cards of your deck.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` self-trigger (`When::OnDeletion`): when this Digimon is deleted, the controller
//! mills 3 (`Op::TrashTopDeck { n: 3 }`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-068",
    name: "インプモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::EVIL],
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
            "[On Deletion] Trash the top 3 cards of your deck.",
            "【消滅時】自分のデッキの上から3枚破棄する。",
            "【消滅時】從我方卡組最上面廢除3張卡片。",
            "【消灭时】丢弃我方卡组最上方的3张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
                    player: ctx.controller,
                    n: 3,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JNK",
        name: "ジャンクモン",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // p0 attacks p1's suspended Impmon and deletes it → Impmon's controller (p1) mills 3.
    #[test]
    fn deletion_mills_three() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-ATK"], false)];
        g.players[1].battle = vec![inst(2, &["BT2-068"], true)]; // suspended target
        g.players[1].deck = vec!["T-JNK".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "Impmon deleted"
        );
        // [On Deletion] mills exactly the top 3 of p1's deck (5 → 2).
        assert_eq!(c.players[1].deck.len(), 2, "3 milled from a 5-card deck");
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-JNK").count(),
            3,
            "the 3 milled deck-top cards are in the trash"
        );
        // The deleted Impmon's own card is also trashed (§14-deletion) — total trash = 3 milled + Impmon.
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"BT2-068".to_string()),
            "Impmon itself trashed"
        );
        assert_eq!(c.players[1].trash.len(), 4);
    }
}
