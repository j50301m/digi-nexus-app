//! BT11-079 DarkLizardmon（ダークリザモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Evil Dragon],
//! Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted in battle, delete the Digimon it battled.)
//!         [On Deletion] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Retaliation＞ = printed icon `Property::Retaliation` (§16-13).
//! - `[On Deletion]` "＜Draw 1＞. Then, trash 1 card in your hand." = the shared
//!   `common::draw_one_then_trash_one` body (draw, then a mandatory 1-of-hand trash; the just-drawn
//!   card is a valid trash candidate). Fires on this card's own deletion (the `When::OnDeletion`
//!   self-trigger window).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-079",
    name: "ダークリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL_DRAGON],
    properties: &[Property::Retaliation],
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
            "[On Deletion] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
            "【消滅時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
            "【消滅時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
            "【消灭时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon whose effect deletes p0's DarkLizardmon (iid 1) → fires its [On Deletion].
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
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

    #[test]
    fn has_retaliation_icon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT11-079"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "printed ＜Retaliation＞"
        );
    }

    // [On Deletion]: when deleted, draw 1 then trash 1 from hand (net hand size unchanged; deck −1).
    #[test]
    fn on_deletion_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's DarkLizardmon
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-079"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            // the draw-then-trash pick: trash the first candidate.
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "DarkLizardmon was deleted"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "drew 1 from the deck"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            1,
            "trashed 1 card"
        );
    }
}
