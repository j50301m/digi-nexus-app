//! EX9-054 RareRaremon（レアレアモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Undead, Virus.
//! Digivolve: Black cost 3 from Lv.4.
//! Effect:
//!   [On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with [Negamon] in its text from your
//!     hand without paying the cost. For every 2 [Negamon] in your trash or your Digimon's digivolution
//!     cards, add 1 to this effect's level maximum.
//! Inherited: [All Turns] [Once Per Turn] When attack targets change, if this Digimon has [Abbadomon]
//!            in its name, it unsuspends.
//! Security: (none)
//!
//! References: Q4808, Q4809, §16-12.

use crate::card_query::catalog::ex9_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_054::DEDIG_PICK;
use crate::decision::prompt::catalog::ex9_054::PLAY_GATE;
use crate::decision::prompt::catalog::ex9_054::PLAY_PICK;

/// The number of cards NAMED [Negamon] (the bare-icon count, `name_is "ネガーモン"` — BT25-076 convention)
/// across the controller's TRASH and every one of their battle-area Digimon's digivolution cards
/// (under-cards). A card literally named Negamon is EX9-005; a [Negamon]-TEXT card is NOT counted here.
fn negamon_icon_count(ctx: &Ctx) -> usize {
    let p = ctx.controller;
    let is_nega = |c: &CardId| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
    };
    let in_trash = ctx.game.trash(p).iter().filter(|c| is_nega(c)).count();
    // Digivolution cards = every card strictly BELOW the top of each battle-area stack (§4-3-2).
    let in_dv: usize = ctx
        .game
        .battle(p)
        .map(|inst| {
            inst.under_cards(ctx.registry)
                .filter(|(_, d)| query::NAME_EXACT_1.matches(d))
                .count()
        })
        .sum();
    in_trash + in_dv
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 1＞ 1 opponent Digimon.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[On Deletion]`: you may play 1 [Negamon]-text Digimon from your hand free, level ≤ (4 + count/2).
fn on_deletion_play_negamon(ctx: &ActivationCtx) -> RunResult {
    // "For every 2 [Negamon] … add 1 to this effect's level maximum." (Q4808: 2 → +1.)
    let cap = 4u8.saturating_add(u8::try_from(negamon_icon_count(ctx) / 2).unwrap_or(u8::MAX));
    let p = ctx.controller;
    // Eligible hand cards: [Negamon]-TEXT Digimon (Q4809) with level ≤ cap.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().matches(|lv| lv <= cap)
                    && crate::card_query::catalog::ex9_054::TEXT_NEGAMON.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_idx, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][Once Per Turn]` (`When::TargetSwitched`): if THIS Digimon (the carrier) has
/// [Abbadomon] in its name, it unsuspends.
fn inherited_target_switched_unsuspend(ctx: &Ctx) -> RunResult {
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon" = the carrier RareRaremon is buried under; gate on its effective name.
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_ABBADOMON) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-054",
    name: "レアレアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, if this Digimon has [Abbadomon] in its name, it unsuspends.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、このデジモンが名称に「アバドモン」を含むなら、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］攻擊對象變更時，若此數碼寶貝的名稱包含「亞巴頓獸」，將此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，若此数码宝贝的名称中包含“亚巴顿兽”，则将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with [Negamon] in its text from your hand without paying the cost. For every 2 [Negamon] in your trash or your Digimon's digivolution cards, add 1 to this effect's level maximum.",
                "【消滅時】自分の手札から、「ネガーモン」の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。自分のトラッシュかデジモンの進化元にある「ネガーモン」2枚ごとに、この効果のLv.上限+1。",
                "【消滅時】從我方手牌中，1張有記載「負面獸」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。我方廢卡區中或數碼寶貝的進化元中每有2張「負面獸」，此效果的Lv.上限+1。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张记述有“负面兽”且等级不高于Lv.4的数码宝贝卡牌。我方废弃区中或我方数码宝贝的进化源中每有2张“负面兽”，此效果的Lv.数值上限+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_negamon(ctx),
            },
        ),
        // Inherited [All Turns][OPT] target-switch self-unsuspend (gated on host name [Abbadomon]).
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_target_switched_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Digimon with a digivolution card (＜De-Digivolve＞ target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Negamon]-TEXT Lv.4 Digimon (uses EX9-047's number so `has_negamon_in_text` matches it).
    static NEGA_TEXT4: CardDef = CardDef {
        number: "EX9-047",
        name: "アイズモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    // A [Negamon]-TEXT Lv.**5** Digimon — one level ABOVE the base cap of 4, so it becomes playable
    // only once the [Negamon] icon count has raised the maximum. Matches `has_negamon_in_text` by
    // NUMBER (EX9-046 Soundbirdmon); its name deliberately does NOT contain "ネガーモン", so it is not
    // itself counted as an icon.
    static NEGA_TEXT5: CardDef = CardDef {
        number: "EX9-046",
        name: "サウンドバードモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A card literally NAMED [Negamon] — the bare ICON the cap counts (`name_is "ネガーモン"`), as
    // opposed to the [Negamon]-in-TEXT cards the effect PLAYS. The two readings are different.
    static NEGAMON_ICON: CardDef = CardDef {
        number: "EX9-005",
        name: "ネガーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter for the carrier at iid 1 — a real engine action to reach `[On Deletion]`
    // (an unconditional `Op::Delete{iid:1}`, so a play + activation deletes whatever sits at iid 1).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BLACK4: CardDef = CardDef {
        number: "T-BLACK4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: ＜De-Digivolve 1＞ trashes the opponent's TOP card, exposing the digivolution card
    // underneath as the new top (§16-12: de-digivolving is a de-evolution, not a bottom trim).
    #[test]
    fn on_play_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // above the play cost of 7
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-054".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER", "T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the board");
        assert_eq!(
            opp.stack(),
            vec!["T-UNDER".to_string()],
            "＜De-Digivolve 1＞ trashed the top card, exposing T-UNDER as the new top"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-OPP"));
    }

    // [When Digivolving]: same body, driven through a real digivolve.
    #[test]
    fn when_digivolving_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &BLACK4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8; // above the digivolve cost of 3
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BLACK4"], false));
        g.players[0].hand = vec!["EX9-054".into()];
        g.players[0].deck = vec!["T-UNDER".into()]; // §8-1-3 bonus draw
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER", "T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-054"));
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the board");
        assert_eq!(
            opp.stack(),
            vec!["T-UNDER".to_string()],
            "＜De-Digivolve 1＞ trashed the top card, exposing T-UNDER as the new top"
        );
    }

    // [On Deletion]: base cap (no [Negamon] icons anywhere) still allows a Lv.4 [Negamon]-text hand
    // card. Driven by a REAL deletion: p1 plays+activates a `[Main]` deleter that deletes iid 1 (where
    // RareRaremon sits as the top card, no host), reaching `[On Deletion]` through the engine.
    #[test]
    fn on_deletion_plays_negamon_text_card_within_base_cap() {
        let reg = Registry::new(vec![&CARD, &DEL, &NEGA_TEXT4]);
        let mut g = Game::new();
        g.turn = 1; // p1 does the deleting
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50; // T-DEL (the first allocated instance) lands at iid 50
        g.players[0].battle.push(inst(1, &["EX9-054"], false));
        g.players[0].hand = vec!["EX9-047".into()]; // a Lv.4 [Negamon]-text card, within cap 4
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 50 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the sole [Negamon]-text hand candidate
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "RareRaremon was deleted"
        );
        assert!(c.players[0].hand.is_empty(), "the hand card was played");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-047")),
            "the [Negamon]-text card was played free, got {:?}",
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack_top().cloned())
                .collect::<Vec<_>>()
        );
    }

    // The Q4808 cap boundary, restored as an engine-routed PAIR. Both boards hold the same
    // Lv.5 [Negamon]-text hand card; the ONLY difference is how many [Negamon] ICONS the controller
    // has (1 vs 2), which is exactly the "for every 2, add 1" boundary. Below, the card is EXCLUDED
    // (no gate is even raised); above, it is playable.

    // ONE [Negamon] icon → 1/2 = 0 → the cap stays at the base 4, so the Lv.5 card is not eligible
    // and the whole optional box is skipped. The empty script is the assertion.
    #[test]
    fn on_deletion_cap_is_4_without_two_negamon() {
        let reg = Registry::new(vec![&CARD, &DEL, &NEGA_TEXT5, &NEGAMON_ICON]);
        let mut g = Game::new();
        g.turn = 1; // p1 does the deleting
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50; // T-DEL (the first allocated instance) lands at iid 50
        g.players[0].battle.push(inst(1, &["EX9-054"], false));
        g.players[0].trash = vec!["EX9-005".into()]; // exactly ONE [Negamon] icon — not enough
        g.players[0].hand = vec!["EX9-046".into()]; // the Lv.5 [Negamon]-text card, over cap 4
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        act_scripted(&mut e, Action::ActivateMain { iid: 50 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "RareRaremon was deleted, so [On Deletion] really did run"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["EX9-046".to_string()],
            "the Lv.5 card is above the base cap of 4, so it was never offered"
        );
    }

    // TWO [Negamon] icons — one in the trash, one among a DIFFERENT Digimon's digivolution cards —
    // sum to 2 across both zones (Q4808) → the cap rises to 5 and the same Lv.5 card becomes
    // playable for free. Dropping either zone from the count drops it to 1 and reddens this test.
    #[test]
    fn on_deletion_cap_rises_with_two_negamon_across_zones() {
        let reg = Registry::new(vec![&CARD, &DEL, &NEGA_TEXT5, &NEGAMON_ICON, &BLACK4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX9-054"], false));
        // A SEPARATE live stack carrying the second icon as a digivolution card — read from the
        // board, not from the stack that is being deleted.
        g.players[0]
            .battle
            .push(inst(2, &["EX9-005", "T-BLACK4"], false));
        g.players[0].trash = vec!["EX9-005".into()]; // the first icon
        g.players[0].hand = vec!["EX9-046".into()];
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 50 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the Lv.5 candidate, now within the raised cap
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the Lv.5 card left the hand at cap 5"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-046")),
            "the Lv.5 [Negamon]-text card was played free, got {:?}",
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack_top().cloned())
                .collect::<Vec<_>>()
        );
    }

    // Inherited [All Turns][OPT] target-switch: a ＜Blocker＞ block-in is a real §12-1-1 target switch
    // (`Event::TargetSwitched`, board-wide broadcast) — fires ONLY when the carrier (host) has
    // [Abbadomon] in its name → self unsuspends.
    #[test]
    fn inherited_unsuspends_when_host_is_abbadomon_on_a_real_target_switch() {
        static ABBADO_HOST: CardDef = CardDef {
            number: "T-ABBA",
            name: "アバドモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::UNIDENTIFIED],
            ..CardDef::EMPTY
        };
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        // A non-Digimon security filler — a Digimon-type one risks a §13-1-8-3 battle instead.
        static SEC_FILLER: CardDef = CardDef {
            number: "T-SEC",
            name: "Secmon",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ABBADO_HOST, &BLOCKER, &ATTACKER, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // favours p1 (the attacker's own turn)
        g.next_iid = 60;
        // The Abbadomon-named host (carrying RareRaremon) sits suspended and idle — unrelated to the
        // attack/block itself, so unsuspending it can only be this inherited box firing.
        g.players[0]
            .battle
            .push(inst(1, &["EX9-054", "T-ABBA"], true));
        g.players[0].battle.push(inst(2, &["T-BLK"], false));
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[0].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])], // p0 blocks with T-BLK, redirecting the attack (§12-1-1)
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("the Abbadomon host is still on the board")
                .suspended,
            "the Abbadomon-named host unsuspended on the target switch"
        );
    }

    // Same target switch, but the host is NOT named Abbadomon — the box stays dormant (revert-proof
    // for the name gate).
    #[test]
    fn inherited_stays_dormant_when_host_is_not_abbadomon() {
        static PLAIN_HOST: CardDef = CardDef {
            number: "T-PLAIN",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static SEC_FILLER: CardDef = CardDef {
            number: "T-SEC",
            name: "Secmon",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &BLOCKER, &ATTACKER, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 60;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-054", "T-PLAIN"], true));
        g.players[0].battle.push(inst(2, &["T-BLK"], false));
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[0].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("the plain host is still on the board")
                .suspended,
            "a non-Abbadomon host does NOT unsuspend on a target switch"
        );
    }
}
