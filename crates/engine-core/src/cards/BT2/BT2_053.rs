//! BT2-053 Keramon（ケラモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Unidentified], Unknown.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn] When you play another Digimon with the same name as this Digimon,
//!            trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! Q1023: "the same name as this Digimon" means the CARRIER's current name, not the printed
//! "Keramon" — this box lives on as a digivolution card under whatever it digivolved into.

use crate::cards::prelude::*;

fn on_another_keramon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn] only
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "When YOU play …"
        }
        // "another Digimon with the same name as this Digimon": exclude the carrying stack, and
        // compare the played instance against the carrier's own current name (Q1023).
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if *iid == me {
            return false;
        }
        if !ctx.game.shares_name(ctx.registry, &me, iid) {
            return false;
        }
        true
    })
}

fn on_another_keramon_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-053",
    name: "ケラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    form: Form::Rookie,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When you play another Digimon with the same name as this Digimon, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】このデジモンと同じ名称の他の自分のデジモンが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】與此數碼寶貝同名的我方其他數碼寶貝登場時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】当我方与此数码宝贝名称相同的其它数码宝贝登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(
                on_another_keramon_played_trigger,
            )),
            run: |ctx| on_another_keramon_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Lv.4 carrier to sit over the Keramon digivolution card.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A second [Topmon] (cost 0) to hard-play — the carrier's name is the reference (Q1023).
    static TOP2: CardDef = CardDef {
        number: "T-TOP2",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A second [Keramon] — the PRINTED name of the box's own card, which is NOT the reference.
    static KERA2: CardDef = CardDef {
        number: "T-KERA",
        name: "ケラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn setup(hand: &str) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &TOP, &TOP2, &KERA2, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 100;
        // Keramon as a digivolution card under a Lv.4 → its inherited box is live.
        g.players[0].battle.push(stack_of(1, &["BT2-053", "T-TOP"]));
        g.players[0].hand = vec![hand.into()];
        g.players[0].deck = vec!["T-OTHER".into()];
        (reg, g)
    }

    #[test]
    fn playing_another_digimon_sharing_the_carriers_name_draws_one() {
        let (reg, g) = setup("T-TOP2");
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), before - 1);
    }

    /// Q1023: the reference is the carrier's name, so a second [Keramon] — the printed name of the
    /// card this box is on — does nothing.
    #[test]
    fn playing_another_keramon_draws_nothing() {
        let (reg, g) = setup("T-KERA");
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), before);
    }

    #[test]
    fn playing_a_differently_named_digimon_draws_nothing() {
        let (reg, g) = setup("T-OTHER");
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), before);
    }
}
