//! BT11-047 Palmon（パルモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Vegetation], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [Start of Your Turn] ＜Draw 1＞ (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[Start of Your Turn]` = `When::StartOf(Phase::Unsuspend)` (the start of your turn is
//!   the unsuspend phase, §6-2). ＜Draw 1＞ → `Op::Draw { n: 1 }` for the controller.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-047",
    name: "パルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Turn]",
            "【自分のターン開始時】",
            "【我方回合開始時】",
            "【我方的回合开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Turn] ＜Draw 1＞ (Draw 1 card from your deck.)",
            "【自分のターン開始時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
            "【我方回合開始時】《1抽》（從我方的卡組中抽取1張卡片）",
            "【我方的回合开始时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: drawing 1 at the unsuspend phase (the trigger fires when one
    // `AdvancePhase` processes the Unsuspend phase, §6-2-1-1).
    #[test]
    fn start_of_turn_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT11-047"]));
        g.players[0].deck = vec!["T-FILL".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "drew 1 at the start of the turn"
        );
    }
}
