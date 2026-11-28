//! BT7-004 Koromon（コロモン） — Green Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking] Reveal the top card of your deck, and place it at the top or bottom
//!            of your deck.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_004::MODE_BOTTOM_DECK;
use crate::decision::prompt::catalog::bt7_004::MODE_TOP_DECK;
use crate::decision::prompt::catalog::bt7_004::PLACE_MODE;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.deck_len(p) == 0 {
        return Ok(Outcome::Nothing); // empty deck — nothing to reveal
    }
    // Reveal first; the top/bottom choice is asked once the card is public.
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal { player: p, n: 1 }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Sequence(Vec::new()));
            };
            let reveal = ctx.revealed(&batch.clone());
            // 0 = top, 1 = bottom.
            let to_top = ctx.with_revealed(
                &reveal,
                ctx.pick_mode_prompt(&[&MODE_TOP_DECK, &MODE_BOTTOM_DECK], &PLACE_MODE),
            )? == 0;
            Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
                batch,
                to_top_offsets: if to_top {
                    reveal.iter().map(|r| r.offset).collect()
                } else {
                    Vec::new()
                },
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-004",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Reveal the top card of your deck, and place it at the top or bottom of your deck.",
            "【アタック時】自分のデッキの上から1枚オープンして、そのカードをデッキの上か下に戻す。",
            "【攻擊時】從我方的卡組最上面翻開1張卡片，再將該卡片放回卡組的上面或下面。",
            "【攻击时】翻开我方卡组最上方的1张卡牌，将该卡牌放回到卡组的最上方或最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 attacker sitting over Koromon — when it attacks, Koromon's inherited box fires.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static A: CardDef = CardDef {
        number: "T-A",
        name: "Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "T-B",
        name: "Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    /// Attack the player; drive the place-mode choice with `mode` (0 = top, 1 = bottom). Returns the
    /// committed deck (deck top = last `Vec` element).
    fn attack_with_mode(mode: i32) -> Vec<CardId> {
        let reg = Registry::new(vec![&CARD, &ATK, &A, &B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        // Attacker over Koromon; not summon-sick.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-004", "T-ATK"], false));
        // Deck bottom→top: [T-B, T-A]; the revealed top is T-A.
        g.players[0].deck = vec!["T-B".into(), "T-A".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(mode)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        e.committed().players[0]
            .deck
            .iter()
            .map(|card| card.number().clone())
            .collect()
    }

    // Place on top: the revealed card stays on top (order unchanged).
    #[test]
    fn reveal_then_place_on_top() {
        let deck = attack_with_mode(0);
        assert_eq!(
            deck.last().map(String::as_str),
            Some("T-A"),
            "T-A kept on top"
        );
        assert_eq!(deck.len(), 2);
    }

    // Place on bottom: the revealed top (T-A) goes to the deck bottom (index 0), T-B becomes top.
    #[test]
    fn reveal_then_place_on_bottom() {
        let deck = attack_with_mode(1);
        assert_eq!(
            deck.first().map(String::as_str),
            Some("T-A"),
            "T-A moved to bottom"
        );
        assert_eq!(
            deck.last().map(String::as_str),
            Some("T-B"),
            "T-B now on top"
        );
    }
}
