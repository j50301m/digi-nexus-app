//! ST14-10 Beelzemon: Blast Mode（ベルゼブモン：ブラストモード） — Purple Digimon, Lv.7, DP 14000, play cost 14, Mega,
//!         [Demon Lord], Virus.
//! Digivolve: cost 4 from a Lv.6 Purple.
//! Effect: When this card is trashed from your deck, delete 1 of your opponent's level 3 or lower
//!         Digimon. For every 10 cards in your trash, increase the highest level this effect can
//!         choose by 1.
//!         [When Digivolving] Unsuspend this Digimon. If you have 20 or more cards in your trash,
//!         gain 3 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[1] `[When Digivolving]`: unsuspend self; +3 memory if trash ≥ 20.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st14_10::DELETE_OPP;

fn when_trashed_from_deck(ctx: &Ctx) -> RunResult {
    let max_level = 3u8.saturating_add((ctx.game.trash_len(ctx.controller) / 10) as u8);
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(max_level),
        false,
        &DELETE_OPP,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let first: Vec<Op> = ctx
        .self_iid
        .clone()
        .clone()
        .map(|iid| Op::Unsuspend { iid })
        .into_iter()
        .collect();
    let after = |ctx: &Ctx| {
        Ok(if ctx.game.trash_len(ctx.controller) >= 20 {
            Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 3,
            }])
        } else {
            Outcome::Nothing
        })
    };
    if first.is_empty() {
        after(ctx)
    } else {
        Ok(Outcome::then_sequence(first, move |ctx, _| after(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST14-10",
    name: "ベルゼブモン：ブラストモード",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(6),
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
    traits: &[crate::TypeTrait::DEMON_LORD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Unsuspend this Digimon. If you have 20 or more cards in your trash, gain 3 memory.",
                "【進化時】このデジモンをアクティブにする。自分のトラッシュが20枚以上のとき、メモリー+3。",
                "【進化時】此數碼寶貝置為活動狀態。我方廢卡區有20張卡片以上時，記憶體+3。",
                "【进化时】将此数码宝贝转换为活跃状态。当我方的废弃区中有20张或更多卡牌时，内存值+3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from your deck, delete 1 of your opponent's level 3 or lower Digimon. For every 10 cards in your trash, increase the highest level this effect can choose by 1.",
                "このカードがデッキから破棄されたとき、Lv.3以下の相手のデジモン1体を消滅させる。自分のトラッシュ10枚ごとに、この効果で選べるLv.+1。",
                "這張卡片從卡組中被廢除時，消滅對方1隻Lv.3以下的數碼寶貝。我方廢卡區每有10張卡片，使用此效果可以選擇的Lv.+1。",
                "当此卡牌从卡组中被丢弃时，消灭对方1只等级不高于Lv.3的数码宝贝。我方的废弃区中每有10张卡牌，通过此效果可以选择的Lv.+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_trashed_from_deck(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LV4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BASE6: CardDef = CardDef {
        number: "T-BASE6",
        name: "Base6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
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
    fn milled_blast_mode_deletes_within_raised_level_cap() {
        let reg = Registry::new(vec![&CARD, &OPP_LV4, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(2, &["T-MILLER"]));
        // Blast Mode on TOP of the deck (the next milled card).
        g.players[0].deck = vec!["D0".into(), "ST14-10".into()];
        // 10 in trash; after milling Blast Mode → 11 → cap = 3 + 1 = 4 → can delete the Lv.4.
        g.players[0].trash = (0..10).map(|i| format!("J{i}")).map(Into::into).collect();
        g.players[1].battle.push(stack_of(20, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        assert!(e.committed().players[1].battle.iter().all(|i| i.iid != 20)); // deleted
    }

    #[test]
    fn level_cap_too_low_cannot_delete_lv4() {
        let reg = Registry::new(vec![&CARD, &OPP_LV4, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(2, &["T-MILLER"]));
        g.players[0].deck = vec!["ST14-10".into()];
        // Empty trash; after milling Blast Mode → 1 → cap = 3 → Lv.4 is out of reach.
        g.players[1].battle.push(stack_of(20, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 20)); // survived
    }

    #[test]
    fn when_digivolving_unsuspends_and_gains_memory_at_20_trash() {
        let reg = Registry::new(vec![&CARD, &BASE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        let mut base = stack_of(1, &["T-BASE6"]);
        base.suspended = true; // so Unsuspend has a visible effect
        g.players[0].battle.push(base);
        g.players[0].hand = vec!["ST14-10".into()];
        g.players[0].trash = (0..20).map(|i| format!("J{i}")).map(Into::into).collect(); // >= 20 → +3 memory
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(!inst.suspended); // unsuspended
        // memory 4 - 4 (digivolve cost) + 3 (trash >= 20) = 3.
        assert_eq!(c.memory, 3);
    }
}
