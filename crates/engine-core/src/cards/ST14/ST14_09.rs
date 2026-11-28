//! ST14-09 BeelStarmon（ベルスターモン） — Purple Digimon, Lv.6, DP 11000, play cost 13, Mega,
//!         [Wizard]/[Three Musketeers], Virus.
//! Digivolve: cost 3 from a Lv.5 Purple.
//! Effect: When you would play this card from your hand, reduce the play cost by 4 for every 10
//!         cards in your trash.
//!         [All Turns][Once Per Turn] When a card is trashed from your deck, you may play 1
//!         [Impmon] from your trash without paying the cost. The Digimon played by this effect
//!         gains ＜Rush＞ for the turn.
//!         [Opponent's Turn] When an opponent's Digimon attacks, trash the top card of your deck.
//! Inherited: (none)
//! Security: (none)
//!
//! - M3: `play_cost_mods` per-count reduction `4 * floor(trash/10)`.
//! - M1 + M8 (effect[0], OPT): a deck-trash optionally plays an [Impmon] from the trash for free,
//!   granting it ＜Rush＞ via `Op::PlayCardFromZone.then_grant`.
//! - M4 (effect[1]): `When::WhenOpponentAttacks` — when an opponent's Digimon attacks, mill 1.

use crate::card_query::catalog::st14_09 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st14_09::PICK_IMPMON;
use crate::decision::prompt::catalog::st14_09::RECUR_GATE;

fn play_cost_reduction(c: &PersistentCtx) -> i32 {
    let trash = c.game.trash_len(c.controller);
    4 * (trash / 10) as i32
}

fn deck_trash_recur_impmon(ctx: &ActivationCtx) -> RunResult {
    let filter = CardFilter::any()
        .card_type(CardType::Digimon)
        .matches_name(&query::NAME_EXACT_IMPMON);
    // No Impmon in the trash → the "you may" is moot; don't prompt.
    let has_impmon = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .any(|c| filter.matches(ctx.registry.get(c)));
    if !has_impmon {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RECUR_GATE, |ctx| {
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_zone_cards_prompt(ctx.controller, CardZone::Trash, filter, 1, 1, &PICK_IMPMON),
        )?;
        let Some(&idx) = picks.first() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: ctx.controller,
            zone: Zone::Trash,
            index: idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: Some((Kw::Rush, Duration::ThisTurn)),
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn opp_attack_mill(ctx: &Ctx) -> RunResult {
    // [Opponent's Turn]: honor the printed bracket explicitly. The `WhenOpponentAttacks` broadcast
    // already targets only the non-attacking side (so today this can only fire on the opponent's
    // turn), but gating on the turn keeps the effect faithful if an out-of-turn attack is ever added.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST14-09",
    name: "ベルスターモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::THREE_MUSKETEERS],
    play_cost_mods: &[PlayCostMod {
        reduction: play_cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a card is trashed from your deck, you may play 1 [Impmon] from your trash without paying the cost. The Digimon played by this effect gains ＜Rush＞ for the turn.",
                "【お互いのターン】[ターンに1回]自分のデッキが破棄されたとき、自分のトラッシュから、「インプモン」1枚をコストを支払わずに登場できる。このターンの間、この効果で登場したデジモンは≪速攻≫を得る。",
                "【雙方回合】［每回合1次］我方卡組被廢除時，從我方廢卡區中，1張「小妖獸」不需耗費消耗值即可登場。此回合內，以此效果登場的數碼寶貝獲得《速攻》。",
                "【双方的回合】[每回合1次]当我方的卡组被丢弃时，可以从我方的废弃区中，不支付费用登场1张“小妖兽”。本回合中，通过此效果登场的数码宝贝获得《速攻》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's Digimon attacks, trash the top card of your deck.",
                "【相手のターン】相手のデジモンがアタックしたとき、自分のデッキの上から1枚破棄する。",
                "【對方回合】對方的數碼寶貝攻擊時，從我方卡組最上面廢除1張卡片。",
                "【对方的回合】当对方的数码宝贝进行攻击时，丢弃我方卡组最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| deck_trash_recur_impmon(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| opp_attack_mill(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static IMPMON: CardDef = CardDef {
        number: "T-IMPMON",
        name: "インプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
    fn play_cost_reduced_4_per_10_trash() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST14-09".into()];
        g.players[0].trash = (0..25).map(|i| format!("J{i}")).map(Into::into).collect(); // 25 → reduction 4*2 = 8
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // effective cost = 13 - 8 = 5 → memory 10 - 5 = 5.
        assert_eq!(e.committed().memory, 5);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST14-09".to_string()])
        );
    }

    #[test]
    fn full_cost_with_empty_trash() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST14-09".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 13); // no reduction
    }

    #[test]
    fn deck_trash_recurs_impmon_with_rush() {
        let reg = Registry::new(vec![&CARD, &IMPMON, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST14-09"])); // reactor
        g.players[0].battle.push(stack_of(2, &["T-MILLER"]));
        g.players[0].deck = vec!["D0".into()];
        g.players[0].trash = vec!["T-IMPMON".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        // "you may"
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // the sole Impmon
        let c = e.committed();
        let imp = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-IMPMON".to_string()])
            .expect("Impmon recurred");
        assert!(crate::has_keyword(c, &reg, imp.iid, Property::Rush)); // gained <Rush>
        assert!(!c.players[0].trash.iter().any(|x| x == "T-IMPMON")); // left the trash
    }

    #[test]
    fn opponent_attack_mills_top_of_deck() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST14-09"])); // p0 reactor
        g.players[0].deck = vec!["D0".into(), "D1".into()];
        g.players[0].security = vec!["S0".into()]; // p1 attacks the player; p0 has security
        g.players[1].battle.push(stack_of(30, &["T-ATK"])); // p1 attacker
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 30,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        // BeelStarmon milled 1 from p0's deck when the opponent declared the attack.
        assert_eq!(e.committed().players[0].deck.len(), 1);
        assert!(e.committed().players[0].trash.iter().any(|x| x == "D1")); // top milled
    }
}
