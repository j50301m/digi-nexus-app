//! BT15-013 Birdramon（バードラモン） — Digimon / Red / Lv.4 / DP 5000 / play 5 / digivolve Red 2 from Lv.3 /
//!   Champion / Vaccine / [Giant Bird].
//! Effect: [When Digivolving] Return 1 red Digimon card with [Avian], [Bird], [Beast], [Animal] or
//!   [Sovereign], other than [Sea Animal], in one of its traits from your trash to the hand.
//! Inherited: [Your Turn][Once Per Turn] When a card is removed from your opponent's security stack,
//!   gain 1 memory.
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: return 1 card 「特徴に「鳥」/「獣」を含む赤のデジモンカード」 from
//!   the trash to the hand (mandatory when a candidate exists, forced when exactly one). The RED
//!   requirement reads the trash card's printed colours (off-field, no live instance).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_013::RETURN_PICK;

/// 「特徴に「鳥」/「獣」を含む赤のデジモンカード」 — Q3377: 「鳥」 covers 鳥型/ヒナ鳥型/巨鳥型/
/// 鳥竜型…, 「獣」 covers 獣型/獣人型/海獣型/聖獣型/四聖獣…
fn qualifies(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Red)
        && (crate::card_query::catalog::bt15_013::TRAIT_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::bt15_013::TRAIT_CONTAINS_2.matches(&d))
}

fn when_digivolving_return(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(qualifies))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
    let chosen = ctx.pick_from_cards_prompt(options, 1, 1, &RETURN_PICK)?;
    let Some(&pos) = chosen.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(idx, _)) = matching.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

/// inherited `[Your Turn][Once Per Turn]`: a card left the OPPONENT's security stack on your turn →
/// gain 1 memory.
fn inherited_opp_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-013",
    name: "バードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When a card is removed from your opponent's security stack, gain 1 memory.",
                "【自分のターン】［ターンに1回］相手のセキュリティが減ったとき、メモリー+1。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Return 1 red Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in one of its traits from your trash to the hand.",
                "【進化時】自分のトラッシュから、特徴に「鳥」/「獣」を含む赤のデジモンカード1枚を手札に戻す。",
                "【進化時】從我方廢卡區中，將1張含有「鳥」/「獸」特徵紅色的數碼寶貝卡放回手牌。",
                "【进化时】从我方的废弃区中，将1张特征中包含“鸟”/“兽”的红色数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_return(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_AVIAN: CardDef = CardDef {
        number: "T-RAV",
        name: "RedAvianmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    static BLUE_AVIAN: CardDef = CardDef {
        number: "T-BAV",
        name: "BlueAvianmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AVIAN], // right trait, wrong colour
        ..CardDef::EMPTY
    };
    static RED_SEA: CardDef = CardDef {
        number: "T-RSEA",
        name: "RedSeamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AQUATIC], // no trait contains 「鳥」 or 「獣」
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: return the red 鳥型 card from trash; the blue one (wrong colour) and the
    // red 水棲型 one (no 「鳥」/「獣」) are not candidates.
    #[test]
    fn when_digivolving_returns_red_trait_digimon() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &RED_AVIAN, &BLUE_AVIAN, &RED_SEA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // Lv.3 red source
        g.players[0].hand = vec!["BT15-013".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-BAV".into(), "T-RAV".into(), "T-RSEA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-RAV".to_string()],
                        "only the red trait Digimon offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RAV"),
            "red [Avian] returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BAV"),
            "blue [Avian] stays (wrong colour)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-RSEA"),
            "red 水棲型 stays (no 「鳥」/「獣」)"
        );
    }

    // Inherited [Your Turn][OPT]: opponent's security removed on your turn → gain 1 memory.
    #[test]
    fn inherited_gains_memory_on_opp_security_removed() {
        let reg = Registry::new(vec![&CARD, &HOST, &SOURCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-013", "T-HOST"])); // Birdramon buried (inherited live)
        g.players[1].security = vec!["T-SRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::memory_from(e.committed(), 0) >= 1,
            "gained 1 memory on opp security removal"
        );
    }
}
