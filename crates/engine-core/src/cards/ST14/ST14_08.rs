//! ST14-08 Beelzemon（ベルゼブモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega,
//!         [Demon Lord]/[Seven Great Demon Lords], Virus.
//! Digivolve: cost 4 from a Lv.5 Purple.
//! Effect: [When Digivolving] Trash the top 4 cards of your deck.
//!         [All Turns][Once Per Turn] When a card is trashed from your deck, gain 1 memory for
//!         every 10 cards in your trash.
//!         [Your Turn][Once Per Turn] When a card is trashed from your deck, this Digimon gains
//!         ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving_trash(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 4,
    }]))
}

fn gain_memory_per_10(ctx: &Ctx) -> RunResult {
    let gain = (ctx.game.trash_len(ctx.controller) / 10) as i32;
    if gain == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: gain,
    }]))
}

fn gain_security_attack(ctx: &Ctx) -> RunResult {
    // [Your Turn] only.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST14-08",
    name: "ベルゼブモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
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
                "[When Digivolving] Trash the top 4 cards of your deck.",
                "【進化時】自分のデッキの上から4枚破棄する。",
                "【進化時】從我方卡組最上面廢除4張卡片。",
                "【进化时】丢弃我方卡组最上方的4张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a card is trashed from your deck, gain 1 memory for every 10 cards in your trash.",
                "【お互いのターン】[ターンに1回]自分のデッキが破棄されたとき、自分のトラッシュ10枚ごとに、メモリー+1。",
                "【雙方回合】［每回合1次］我方卡組被廢除時，我方廢卡區每有10張卡片，記憶體+1。",
                "【双方的回合】[每回合1次]当我方的卡组被丢弃时，我方的废弃区中每有10张卡牌，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is trashed from your deck, this Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
                "【自分のターン】［ターンに1回］自分のデッキが破棄されたとき、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンのチェックする枚数+1）を得る。",
                "【我方回合】［每回合1次］我方卡組被廢除時，在這個回合，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認的張數+1）。",
                "【我方的回合】[每回合1次]当我方的卡组被丢弃时，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
                run: |ctx| when_digivolving_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| gain_memory_per_10(ctx),
            },
        ),
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| gain_security_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn mill_one(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashTopDeck {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static MILLER: CardDef = CardDef {
        number: "T-MILLER",
        name: "Miller",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_trashes_top_4() {
        let reg = Registry::new(vec![&CARD, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].battle.push(stack_of(1, &["T-BASE5"]));
        g.players[0].hand = vec!["ST14-08".into()];
        g.players[0].deck = (0..6).map(|i| format!("X{i}")).map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        // 6 deck - 1 (§8-1-3 draw) - 4 (trash) = 1; trash has the 4 milled.
        assert_eq!(e.committed().players[0].trash.len(), 4);
        assert_eq!(e.committed().players[0].deck.len(), 1);
    }

    #[test]
    fn deck_trash_gains_memory_and_security_attack() {
        let reg = Registry::new(vec![&CARD, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST14-08"])); // the reactor
        g.players[0].battle.push(stack_of(2, &["T-MILLER"]));
        g.players[0].deck = vec!["D0".into()];
        // 25 in trash; after milling 1 → 26 → floor(26/10) = 2 memory.
        g.players[0].trash = (0..25).map(|i| format!("J{i}")).map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 2); // gained floor(26/10) from P0's perspective
        assert!(crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1))); // SecAttack granted
    }

    #[test]
    fn no_memory_when_trash_under_10() {
        let reg = Registry::new(vec![&CARD, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST14-08"]));
        g.players[0].battle.push(stack_of(2, &["T-MILLER"]));
        g.players[0].deck = vec!["D0".into()];
        g.players[0].trash = vec!["J0".into()]; // 1 → +mill = 2 < 10 → no memory
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        assert_eq!(e.committed().memory, 0); // floor(2/10) = 0
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        )); // still grants
    }

    #[test]
    fn once_per_turn_memory_gain_does_not_double() {
        // Two mills in one turn: the [All Turns][Once Per Turn] memory box fires ONLY on the first.
        let reg = Registry::new(vec![&CARD, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST14-08"]));
        g.players[0].battle.push(stack_of(2, &["T-MILLER"]));
        g.players[0].deck = vec!["D0".into(), "D1".into()];
        g.players[0].trash = (0..20).map(|i| format!("J{i}")).map(Into::into).collect(); // 20 in trash
        let mut e = Engine::new(g, &reg);
        // First mill: 20 → 21 → gain floor(21/10) = 2.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        assert_eq!(e.committed().memory, 2);
        // Second mill same turn: OPT already used → no further memory gain (would be 4 if doubled).
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(e.committed().memory, 2);
    }
}
