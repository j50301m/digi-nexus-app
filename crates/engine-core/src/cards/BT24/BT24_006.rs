//! BT24-006 Tapmon（タップモン） — Digi-Egg / Purple / Lv.2 / Appmon / System attr / [Tap].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When this Digimon gets linked, ＜Draw 1＞ and trash 1
//!            card in your hand.
//! Security: (none)
//!
//! References: §2, §2-6.

use crate::cards::prelude::*;

/// Inherited `[Your Turn][OPT]`: when THIS Digimon (the carrier) gets linked, ＜Draw 1＞ then
/// trash 1 card in your hand.
fn inherited_on_linked_draw_trash(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    common::draw_one_then_trash_one(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-006",
    name: "タップモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::TAP],
    attribute: Attribute::System,
    form: Form::Appmon,
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When this Digimon gets linked, ＜Draw 1＞ and trash 1 card in your hand.",
            "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、≪1ドロー≫し、自分の手札1枚を破棄する。",
            "【我方回合】［每回合1次］此數碼寶貝連線時，《1抽》、廢除我方手牌1張。",
            "【我方的回合】[每回合1次]当此数码宝贝进行链接时，《抽1张卡》，并丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::AnyLinked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_linked_draw_trash(ctx),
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
    // A free `[Link]` card with no condition — linkable onto any Digimon.
    static LINKER: CardDef = CardDef {
        number: "T-LNK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Linking a card onto the carrier → ＜Draw 1＞ then trash 1 (the buried Tapmon's box).
    #[test]
    fn draws_and_trashes_when_carrier_linked() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINKER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-006", "T-HOST"])); // carrier with Tapmon buried
        g.players[0].hand = vec!["T-LNK".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-HOST".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The draw-then-trash pick: choose the T-FILL in hand (index 0 post-link).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(
            carrier.links().iter().any(|l| l == "T-LNK"),
            "the link card attached to the carrier"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "drew 1, trashed 1 (net: the drawn card stays)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the chosen hand card was trashed"
        );
        assert_eq!(c.players[0].deck.len(), 2, "the draw came off the deck");
    }

    // Linking onto a DIFFERENT Digimon (not the carrier) must not fire the box.
    #[test]
    fn other_host_linked_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINKER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-006", "T-HOST"])); // the carrier (unlinked)
        g.players[0].battle.push(inst(2, &["T-HOST"])); // another Digimon — the link target
        g.players[0].hand = vec!["T-LNK".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-HOST".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "no draw fired");
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(c.players[0].deck.len(), 3, "deck untouched");
    }
}
