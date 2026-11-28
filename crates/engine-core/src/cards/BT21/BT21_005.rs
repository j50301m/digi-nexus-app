//! BT21-005 Swipemon（スワイプモン） — Digi-Egg / Green / Lv.2 / Appmon / Social attr / [Swipe].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When this Digimon gets linked, ＜Draw 1＞.
//! Security: (none)
//!
//! References: Q4528, §2, §2-6.

use crate::cards::prelude::*;

/// inherited `[Your Turn][OPT]` "when THIS Digimon gets linked, ＜Draw 1＞" (N7 host observer).
fn inherited_on_linked_draw(ctx: &Ctx) -> RunResult {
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
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-005",
    name: "スワイプモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::SWIPE],
    attribute: Attribute::Social,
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
            "[Your Turn] [Once Per Turn] When this Digimon gets linked, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］此數碼寶貝連線時，《1抽》。",
            "【我方的回合】[每回合1次]当此数码宝贝进行链接时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::AnyLinked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_linked_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Digimon this egg sits under — the host a link card plugs into.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Link] card whose condition the host meets, so linking it is a legal action.
    static LINKER: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static DRAWN: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [Your Turn][OPT]: the carrier this egg sits under gets linked → ＜Draw 1＞.
    #[test]
    fn inherited_draws_when_the_carrier_gets_linked() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINKER, &DRAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Egg at the bottom (a digivolution card, so its inherited box is live), host on top.
        g.players[0].battle.push(inst(1, &["BT21-005", "T-HOST"]));
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[0].deck = vec!["T-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-DRAW".to_string()],
            "the inherited box drew the deck's card"
        );
        assert!(c.players[0].deck.is_empty());
    }

    // "THIS Digimon" is the carrier: a link onto the player's OTHER Digimon draws nothing.
    #[test]
    fn inherited_ignores_a_link_onto_another_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINKER, &DRAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-005", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-HOST"])); // the one that actually gets linked
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[0].deck = vec!["T-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 2,
            },
            &[],
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "no ＜Draw 1＞ fired");
        assert_eq!(c.players[0].deck.len(), 1);
    }
}
