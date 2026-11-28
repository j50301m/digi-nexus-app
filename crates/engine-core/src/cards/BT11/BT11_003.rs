//! BT11-003 Tokomon（トコモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you play a Digimon with [Angel], [Archangel], or
//!            [Fallen Angel] in its traits, ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)

use crate::cards::prelude::*;

fn angel_kin(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt11_003::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt11_003::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt11_003::TRAIT_EXACT_3.matches(&d)
}

fn when_play_angel_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "When YOU play …"
        }
        // The just-played Digimon's traits (its active top card).
        if !top_card_def(ctx.game, ctx.registry, iid.clone()).is_some_and(|d| angel_kin(&d)) {
            return false;
        }
        true
    })
}

fn when_play_angel(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-003",
    name: "トコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play a Digimon with [Angel], [Archangel], or [Fallen Angel] in its traits, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】[ターンに1回]特徴に「天使型」か「大天使型」か「堕天使型」を持つ自分のデジモンが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方擁有「天使型」或「大天使型」或「墮天使型」特徵的數碼寶貝登場時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方拥有“天使型”或“大天使型”或“堕天使型”特征的数码宝贝登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(when_play_angel_trigger)),
            run: |ctx| when_play_angel(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ANGEL: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run_play(card: &'static str) -> usize {
        let reg = Registry::new(vec![&CARD, &CARRIER, &ANGEL, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // A carrier over a buried Tokomon (inherited box live) + the card to play in hand.
        g.players[0].battle.push(inst(1, &["BT11-003", "T-CAR"]));
        g.players[0].hand = vec![card.into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().players[0].hand.len()
    }

    #[test]
    fn draws_when_playing_angel_trait_digimon() {
        assert_eq!(run_play("T-ANG"), 1, "playing an [Angel] Digimon drew 1");
    }

    #[test]
    fn no_draw_when_playing_non_angel() {
        assert_eq!(run_play("T-PL"), 0, "a non-Angel Digimon → no draw");
    }
}
