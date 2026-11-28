//! ST16-02 Elecmon（エレキモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Virus.
//! Digivolve: Lv.2 Purple: Cost 0.
//! Effect: [On Play] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]` = the shared `draw_one_then_trash_one` body (走 `Op::Draw` +
//!   `Op::TrashFromHand`). The hand→trash routes through the single A1 choke, so this is the
//!   clean PRODUCER for the `When::HandTrashedByEffect` trigger (ST16-13/14 reactors).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST16-02",
    name: "エレキモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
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
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
            "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
            "【登場時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
            "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_draws_then_trashes_one() {
        // Play Elecmon from hand: ＜Draw 1＞ pulls the deck top, then trash 1 hand card. With one
        // existing hand card + the drawn card, the chosen index maps to a post-draw hand position.
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["ST16-02".into(), "F-KEEP".into()];
        g.players[0].deck = vec!["F-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        // Play Elecmon (hand_idx 0 = Elecmon).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Trash candidates = the remaining hand card + the just-drawn deck top; trash index 0.
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 1, "exactly 1 card trashed");
        assert_eq!(c.players[0].deck.len(), 0, "drew the deck top");
        // Elecmon entered the field.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST16-02".to_string()])
        );
    }

    #[test]
    fn empty_hand_after_draw_only_draws() {
        // No hand card and an empty deck: ＜Draw 1＞ draws nothing, and there is nothing to trash —
        // the [On Play] resolves with no trash and no panic.
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["F-BASE"])); // a base to digivolve-from is not needed
        g.players[0].hand = vec!["ST16-02".into()];
        g.players[0].deck = vec![]; // draw nothing
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "nothing to trash");
    }
}
