//! BT9-070 Gazimon (X Antibody)（ガジモンX抗体） — Purple Digimon, Lv.3, DP 3000, play cost 3, Rookie,
//! [Mammal]/[X Antibody], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Gazimon]
//!         [When Digivolving] Trash the top 3 cards of your deck.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed `Purple Lv.2: Cost 0` line PLUS the X-Antibody special line
//!   `[Digivolve] 0 from [Gazimon]` (`name_exact: "ガジモン"`, bare bracket, colour/level-agnostic).
//! - effect[0] `[When Digivolving]`: `Op::TrashTopDeck { n: 3 }` — a flat mandatory self-mill of the
//!   top 3 of your deck (no pick).

use crate::cards::prelude::*;

fn when_digivolving_trash_top3(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 3,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-070",
    name: "ガジモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ガジモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Trash the top 3 cards of your deck.",
            "【進化時】自分のデッキの上から3枚破棄する。",
            "【進化時】從我方卡組最上面廢除3張卡片。",
            "【进化时】丢弃我方卡组最上方的3张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_trash_top3(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAZIMON: CardDef = CardDef {
        number: "T-GAZI",
        name: "ガジモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Digivolve] 0 from [Gazimon] + [When Digivolving] trash top 3 of deck.
    #[test]
    fn special_line_then_mills_three() {
        let reg = Registry::new(vec![&CARD, &GAZIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GAZI"]));
        g.players[0].hand = vec!["BT9-070".into()];
        // deck: top-of-deck is the Vec tail. 4 cards so the §8-1-3 draw (1) + mill (3) are covered.
        g.players[0].deck = vec![
            "T-GAZI".into(),
            "T-GAZI".into(),
            "T-GAZI".into(),
            "T-GAZI".into(),
        ];
        let deck0 = g.players[0].deck.len();
        let trash0 = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        if r == StepResult::AwaitDecision {
            let d = e.decision().expect("original requirement choice");
            assert_eq!(d.prompt.intent, PickIntent::DigivolveCost);
            assert!(matches!(&d.kind, DecisionKind::ChooseMode { labels, .. }
                if labels.len() == 2 && labels[1].en.contains("Gazimon")));
            r = e.answer_choice(Answer::Number(1));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "[Digivolve] 0 from [Gazimon] — no cost");
        // §8-1-3 digivolve draw (1) + the [When Digivolving] mill (3) = 4 cards left the deck.
        assert_eq!(c.players[0].deck.len(), deck0 - 4, "draw 1 + mill 3");
        assert_eq!(
            c.players[0].trash.len(),
            trash0 + 3,
            "exactly 3 cards milled to trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT9-070")
        );
    }
}
