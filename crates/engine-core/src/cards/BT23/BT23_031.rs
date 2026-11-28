//! BT23-031 Angewomon（エンジェウーモン） — Digimon / Yellow / Lv.5 / DP 6000 / play 7 / Ultimate / Vaccine /
//!   [Archangel]/[CS].
//! Digivolve: Yellow/Purple Lv.4: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3.
//! [Effect]
//!   When this card would be played from the hand, if you have [LadyDevimon] or [Mirei Mikagura],
//!     reduce the play cost by 3.
//!   [On Play] [When Digivolving] Add your top security card to the hand. Then, if you have 3 or
//!     fewer security cards, ＜Recovery +1 ≪Deck≫＞.
//! [Inherited]
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon
//!     gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! [Security] (none)
//! Q&A: Q5276 — with 0 security cards the box still activates: the add is skipped
//!   (do-what-you-can) and the ＜Recovery +1＞ still resolves.

use crate::card_query::catalog::bt23_031 as query;
use crate::cards::prelude::*;

/// "you have [LadyDevimon] or [Mirei Mikagura]" — a battle-area card (Digimon or Tamer) with
/// either exact name (alias-aware).
fn has_ladydevimon_or_mirei(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.matches_name(&query::NAME_EXACT_LADYDEVIMON) || d.matches_name(&query::NAME_EXACT_2)
        })
    })
}

/// `When::WouldBePlayed`: reduce THIS card's hand-play cost by 3 while a [LadyDevimon] /
/// [Mirei Mikagura] is in play.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT23-031" || !has_ladydevimon_or_mirei(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(3)))
}

/// `[On Play]/[When Digivolving]`: add the top security card to the hand; then, if ≤3 security
/// cards remain, ＜Recovery +1＞.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(index) = ctx.game.security_len(p).checked_sub(1) else {
        return recover_if_three_or_fewer(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![index],
        }],
        |ctx, _| recover_if_three_or_fewer(ctx),
    ))
}

fn recover_if_three_or_fewer(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) <= 3 {
        Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}
pub static CARD: CardDef = CardDef {
    number: "BT23-031",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ARCHANGEL, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Add your top security card to the hand. Then, if you have 3 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.",
                "【登場時】【進化時】自分のセキュリティを上から1枚手札に加える。その後、自分のセキュリティが3枚以下なら、≪リカバリー+1《デッキ》≫。",
                "【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌。之後，若我方安全區卡片在3張以下，《復活+1《卡組》》。",
                "【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌。此后，若我方持有的安防卡牌不多于3张，则《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played from the hand, if you have [LadyDevimon] or [Mirei Mikagura], reduce the play cost by 3.",
                "このカードが手札から登場するとき、自分の「レディーデビモン」/「御神楽ミレイ」がいるなら、支払う登場コスト-3。",
                "這張卡片從手牌中登場時，若場上存在我方的「女惡魔獸」/「御神樂米蕾」，耗費登場消耗值-3。",
                "当此卡牌将要从手牌中登场时，若我方的场上存在“女恶魔兽”/“御神乐美丽”，则需支付的登场费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LADY: CardDef = CardDef {
        number: "T-LADY",
        name: "レディーデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
    }

    // WouldBePlayed: with a [LadyDevimon] in play the hand play costs 7 − 3 = 4.
    // The [On Play] then adds the top security card and recovers (4 → 3 → +1 = 4).
    #[test]
    fn play_cost_reduced_with_ladydevimon() {
        let reg = Registry::new(vec![&CARD, &LADY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-LADY"]));
        g.players[0].hand = vec!["BT23-031".into()];
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 6, "cost 7 − 3 = 4 paid (10 → 6)");
        // [On Play]: 4 security → top added to hand (→3) → 3 ≤ 3 → recovery (→4).
        assert_eq!(c.players[0].security.len(), 4);
        assert_eq!(c.players[0].hand.len(), 1, "the added security card");
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "＜Recovery +1＞ took the deck top"
        );
    }

    // No [LadyDevimon]/[Mirei Mikagura] → the full cost 7 is paid.
    #[test]
    fn full_cost_without_the_names() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-031".into()];
        g.players[0].security = vec!["T-FILL".into(); 5];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 3, "full cost 7 paid (10 → 3)");
        // [On Play]: 5 security → add (→4) → 4 > 3 → NO recovery.
        assert_eq!(c.players[0].security.len(), 4);
        assert_eq!(c.players[0].deck.len(), 2, "no ＜Recovery＞ at 4 remaining");
    }

    // Q5276: with 0 security the add is skipped but the ＜Recovery +1＞ still resolves.
    #[test]
    fn zero_security_still_recovers() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-031".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery +1＞ resolved (Q5276)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "nothing was added from security"
        );
    }

    // [When Digivolving]: the identical add+recover body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_adds_security_and_recovers() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT23-031".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4]; // §8-1-3 digivolve draw + recovery source
        g.players[0].security = vec!["T-FILL".into(); 4];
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
        // 4 security → top added to hand (→3) → 3 ≤ 3 → recovery (→4).
        assert_eq!(c.players[0].security.len(), 4);
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the §8-1-3 digivolve draw + the added security card"
        );
    }

    // Inherited ＜Alliance＞ on a stacked carrier.
    #[test]
    fn inherited_alliance_grant() {
        let reg = Registry::new(vec![&CARD, &LADY]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT23-031", "T-LADY"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Alliance));
    }
}
