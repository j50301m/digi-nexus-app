//! EX2-074 Beelzemon: Blast Mode（ベルゼブモン：ブラストモード） — Digimon / Purple / Lv.7 / DP 15000 / play 15 / Mega / Virus /
//!   [Demon Lord].
//! Digivolve: Purple Lv.6: Cost 6.
//! [Effect]
//!   When this card is trashed from your deck, delete 1 of your opponent's level 4 or lower Digimon.
//!   [When Digivolving] Delete all of your opponent's Digimon with the highest level.
//!   [Your Turn] For every 10 cards in your trash, this Digimon gains ＜Security Attack +1＞.
//! [Inherited] (none) / [Security] (none)
//!
//! Q&A references: Q3368.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_074::MILL_DELETE_PICK;

/// `When::WhenTrashedFromDeck` (`ActiveAt::Deck`): delete 1 opponent Lv≤4 Digimon.
fn when_milled(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(4),
        false,
        &MILL_DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

/// `[When Digivolving]`: delete ALL opponent Digimon with the highest level (every tied maximum).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let max = CardNumber::highest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|i| {
                top_card_def(ctx.game, ctx.registry, i)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );

    if !max.exists() {
        return Ok(Outcome::Nothing);
    };
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx.all_digimons(Filter::opponent_digimon().min_level(max)),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}
pub static CARD: CardDef = CardDef {
    number: "EX2-074",
    name: "ベルゼブモン：ブラストモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(6),
        cost: 6,
        ..DigivolveReq::EMPTY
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
                "[When Digivolving] Delete all of your opponent's Digimon with the highest level.",
                "【進化時】最もLv,の高い相手のデジモン全てを消滅させる。",
                "【進化時】消滅對方全數Lv最高的數碼寶貝。",
                "【进化时】消灭对方所有Lv.最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from your deck, delete 1 of your opponent's level 4 or lower Digimon.",
                "このカードがデッキから破棄されたとき、Lv.4以下の相手のデジモン1体を消滅させる。",
                "此張卡片從卡組中被廢除時，消滅對方1隻Lv.4以下的數碼寶貝。",
                "当此卡牌从卡组中被丢弃时，消灭对方1只等级不高于Lv.4的数码宝贝。",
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
                run: |ctx| when_milled(ctx),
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| pctx.trash_count(pctx.controller).tens().nonzero(),
            grants: &[CountedModifier::SecurityAttack(1)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE6: CardDef = CardDef {
        number: "T-BASE6",
        name: "Base6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: deletes ALL opponent Digimon tied at the highest level (both Lv.6).
    #[test]
    fn digivolving_deletes_all_highest_level() {
        let reg = Registry::new(vec![&CARD, &BASE6, &FOE4, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 15;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE6"])); // digivolve source
        g.players[0].hand = vec!["EX2-074".into()];
        g.players[0].deck = vec!["D".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(10, &["T-F4"])); // Lv.4 — survives
        g.players[1].battle.push(inst(11, &["T-F6"])); // Lv.6 — deleted
        g.players[1].battle.push(inst(12, &["T-F6"])); // Lv.6 — deleted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 survives"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 11 || i.iid == 12),
            "both Lv.6 deleted"
        );
    }

    // When milled: delete 1 opponent Lv≤4 Digimon.
    #[test]
    fn milled_deletes_lv4() {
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
        let reg = Registry::new(vec![&CARD, &MILLER, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MILLER"]));
        g.players[0].deck = vec!["EX2-074".into()]; // milled → self reactor
        g.players[1].battle.push(inst(10, &["T-F4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 deleted on mill"
        );
    }

    // [Your Turn] ＜Security Attack +N＞ scales with the trash count (10 → +1).
    #[test]
    fn security_attack_scales_with_trash() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-074"]));
        // 0 trash → no bonus.
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
        // 10 trash → +1.
        g.players[0].trash = (0..10).map(|i| format!("J{i}")).map(Into::into).collect();
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    // [Your Turn] gating: dormant on the opponent's turn.
    #[test]
    fn security_attack_dormant_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-074"]));
        g.players[0].trash = (0..10).map(|i| format!("J{i}")).map(Into::into).collect();
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "dormant off-turn"
        );
    }
}
