//! BT12-006 Monimon（モニモン） — Purple Digi-Egg, Lv.2, In-Training, [CRT].
//! [Effect] (none)
//! [Inherited] [On Deletion] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞.
//! [Security] (none)
//!
//! References: §4-23-1.

use crate::cards::prelude::*;

fn on_deletion_draw_if_save(ctx: &Ctx) -> RunResult {
    let has_save_text = if let Some(iid) = ctx.self_iid.clone() {
        top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|card| crate::card_query::catalog::bt12_006::SAVE_TEXT.matches(&card))
    } else if let Some(Deletion { top, .. }) = ctx.event.single_deletion() {
        ctx.registry
            .get(top)
            .is_some_and(|card| crate::card_query::catalog::bt12_006::SAVE_TEXT.matches(&card))
    } else {
        false
    };
    if !has_save_text {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-006",
    name: "モニモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::CRT],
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
            "[On Deletion] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【消滅時】このデジモンに≪セーブ≫の記述があるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【消滅時】此數碼寶貝有記載《儲存》時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【消灭时】当此数码宝贝记述有《保存》时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_draw_if_save(ctx),
        },
    )],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SAVE_CARRIER: CardDef = CardDef {
        number: "T-SC",
        name: "SaveCarriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static PLAIN_CARRIER: CardDef = CardDef {
        number: "T-PC",
        name: "PlainCarriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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

    fn run_deletion(carrier_top: &'static CardDef) -> Game {
        let reg = Registry::new(vec![&CARD, carrier_top, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Monimon buried under the carrier (its inherited box is live), p0 owns it.
        g.players[0]
            .battle
            .push(inst(1, &["BT12-006", carrier_top.number]));
        g.players[0].deck = vec!["BT12-006".into(), "BT12-006".into()];
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().clone()
    }

    // Carrier prints ＜Save＞ → ＜Draw 1＞ on its deletion.
    #[test]
    fn save_carrier_deletion_draws() {
        let c = run_deletion(&SAVE_CARRIER);
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 (carrier prints Save)");
    }

    // Carrier does NOT print ＜Save＞ → no draw.
    #[test]
    fn plain_carrier_deletion_no_draw() {
        let c = run_deletion(&PLAIN_CARRIER);
        assert_eq!(c.players[0].hand.len(), 0, "no draw (no Save in text)");
    }

    // §4-23-2: a BURIED ＜Save＞-printing digivolution card is that card's text, not the deleted
    // Digimon's. Stack (bottom→top): SAVE_CARRIER (prints Save) / Monimon / PLAIN_CARRIER (top,
    // no Save). Deleting it draws nothing.
    #[test]
    fn a_buried_save_printer_is_not_the_deleted_digimons_text() {
        let reg = Registry::new(vec![&CARD, &SAVE_CARRIER, &PLAIN_CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // bottom→top: a buried Save printer, Monimon, then a plain (non-Save) active top.
        g.players[0]
            .battle
            .push(inst(1, &["T-SC", "BT12-006", "T-PC"]));
        g.players[0].deck = vec!["BT12-006".into(), "BT12-006".into()];
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "the ＜Save＞ was on a digivolution card, so it was not this Digimon's text"
        );
    }
}
