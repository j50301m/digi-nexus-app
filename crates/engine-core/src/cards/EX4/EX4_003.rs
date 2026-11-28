//! EX4-003 Tsunomon（ツノモン） — Digi-Egg / Black / Lv.2 / In-Training / [Lesser].
//! Digivolve: (none — Digi-Egg).
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When one of your other Digimon digivolves, ＜Draw 1＞.
//!   (Draw 1 card from your deck.)
//! [Security] (none)

use crate::cards::prelude::*;

fn on_other_digivolve_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Digivolved { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "one of your OTHER Digimon" — exclude the carrier's own digivolve.
    if ctx.self_iid.clone() == Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    // The digivolving Digimon must belong to the controller.
    if crate::find_instance(ctx.game, iid.clone()).is_none_or(|(o, _)| o != ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-003",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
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
            "[Your Turn][Once Per Turn] When one of your other Digimon digivolves, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】[ターンに1回]他の自分のデジモンが進化したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方其他的數碼寶貝進化時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方的其它数码宝贝进化时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenYouDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_other_digivolve_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carrymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ROOKIE: CardDef = CardDef {
        number: "T-ROOK",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CHAMP: CardDef = CardDef {
        number: "T-CHAMP",
        name: "Champmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DECKCARD: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_when_another_digimon_digivolves() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &ROOKIE, &CHAMP, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        // Tsunomon (egg) under CARRIER — the Digimon holding the inherited box.
        g.players[0].battle.push(inst(1, &["EX4-003", "T-CARRY"]));
        // A separate Rookie the controller will digivolve.
        g.players[0].battle.push(inst(2, &["T-ROOK"]));
        g.players[0].hand = vec!["T-CHAMP".into()];
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // hand: -1 (played Champmon) +1 (§8-1-3 digivolve draw) +1 (Tsunomon draw) = net +1.
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "the inherited box drew 1 for the OTHER Digimon's digivolve (on top of the digivolve draw)"
        );
    }
}
