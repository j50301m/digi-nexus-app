//! BT8-038 Magnamon（マグナモン） — Yellow/Blue Digimon, Lv.4, DP 7000, play cost 7, Armor Form,
//! [Holy Warrior]/[Royal Knight], Free.
//! Digivolve: Yellow/Blue Lv.3: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from [Veemon]
//!         ＜Blocker＞
//!         ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!           Digimon to prevent that deletion.)
//!         [When Digivolving] Unsuspend this Digimon, and it gets +2000 DP until the end of your
//!           opponent's next turn for each card with [Armor Form] in its traits in your trash.
//! Inherited: (none)
//! Security: (none)
//!
//! - properties: ＜Blocker＞ (§16-5) + ＜Armor Purge＞ (§16-19, A2 — would-be-deleted, you may trash
//!   the top card to prevent it). Both are printed `Property` icons.
//!
//! References: Q1726, §2-3-1-2, §2-7, §8-1-2-1.

use crate::cards::prelude::*;

/// 「特徴に『アーマー体』を持つ」 — "a card with [Armor Form] in its traits".
///
/// §2-3-2: the form cell IS a trait, so `base_traits` answers this — and it also picks up a
/// §2-3-4-2 `(Rule) Trait: Has [X]` grant, which the raw `form ==` compare silently misses.
/// Any card type with that form counts.
fn is_armor_form(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt8_038::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me.clone() }],
        move |ctx, _| armor_boost(ctx, me),
    ))
}

fn armor_boost(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    // "+2000 DP … for each card with [Armor Form] in its traits in your trash" — count after unsuspend and its actual payment.
    let armor_count = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .filter(|c| ctx.registry.get(c).is_some_and(is_armor_form))
        .count();
    if armor_count > 0 {
        ops.push(Op::ModifyDp {
            iid: me,
            delta: 2000 * armor_count as i32,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-038",
    name: "マグナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // oracle: "YellowBlue 4 from Lv.3" — a Lv.3 source of EITHER colour (§8-1-2-1 OR).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition] "[Digivolve] 3 from [Veemon]" — exact-name, colour-agnostic.
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ブイモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Blocker, Property::ArmorPurge],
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
            "[When Digivolving] Unsuspend this Digimon, and it gets +2000 DP until the end of your opponent's next turn for each card with [Armor Form] in its traits in your trash.",
            "【進化時】このデジモンをアクティブにし、次の相手のターン終了時まで、自分のトラッシュの特徴に「アーマー体」を持つカード1枚ごとに、このデジモンをDP+2000。",
            "【進化時】將此數碼寶貝置為活動狀態，並在下一個對方回合結束前，在我方廢卡區每有1張擁有「裝甲體」特徵的卡片，此數碼寶貝的DP值+2000。",
            "【进化时】将此数码宝贝转换为活跃状态，且直到下个对方的回合结束时为止，我方废弃区中每有1张拥有“装甲体”特征的卡牌，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A "Veemon" Lv.3 source (the exact-name special line; colour-agnostic so make it off-colour).
    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Armor Form] card to seed the trash (§2-3-2: its form cell IS one of its traits).
    static ARMOR_CARD: CardDef = CardDef {
        number: "T-ARM",
        name: "Armormon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Armor,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Digivolve] from [Veemon] (cost 3); [When Digivolving] unsuspends self + grants +2000 × 2
    // (two [Armor Form] cards in trash) until the end of the opponent's next turn.
    #[test]
    fn digivolve_from_veemon_unsuspends_and_boosts_per_armor_card() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &ARMOR_CARD, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-VEE"], true)); // suspended Veemon source
        g.players[0].hand = vec!["BT8-038".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 digivolve draw
        // Two [Armor Form] cards + a plain one (only the Armor-form ones count).
        g.players[0].trash = vec!["T-ARM".into(), "T-PLN".into(), "T-ARM".into()];
        let mut e = Engine::new(g, &reg);
        // Veemon line is the only satisfied one for an off-colour source → single cost-3 line.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle,
            "no decision — the [When Digivolving] is forced (no pick)"
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the [Veemon] line costs 3");
        let m = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("magnamon");
        assert!(!m.suspended, "[When Digivolving] unsuspended it");
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000 + 4000,
            "base 7000 + 2000 × 2 Armor-Form cards in trash"
        );
    }

    // Duration control only: the granted boost persists through the opponent's turn.
    // This fixture does not execute Armor Purge; it does not prove that separate Q1726 interaction.
    #[test]
    fn boost_persists_through_the_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &ARMOR_CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-VEE"], false));
        g.players[0].hand = vec!["BT8-038".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-ARM".into()]; // one Armor-Form card → +2000
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            9000,
            "7000 + 2000"
        );
        // Pass to the opponent and back: "until the end of your opponent's next turn" keeps it on
        // p0's turn AND through p1's turn.
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p0 → p1 (opponent's next turn)
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            9000,
            "the boost is still up during the opponent's next turn"
        );
    }

    // No [Armor Form] cards in trash → only the unsuspend happens (no DP op).
    #[test]
    fn no_armor_cards_means_unsuspend_only() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-VEE"], true));
        g.players[0].hand = vec!["BT8-038".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].trash = vec!["T-PLN".into()]; // no Armor-Form card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "no Armor-Form card → no boost"
        );
    }

    // Synthetic inherited tax: actual unsuspend payment changes the trash before the DP count.
    #[test]
    fn unsuspend_tax_payment_is_counted_as_new_armor_in_trash() {
        static TAX: CardDef = CardDef {
            number: "T-TAX",
            name: "Taxmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::UnsuspendTax]),
            }],
            ..CardDef::EMPTY
        };
        for pay in [true, false] {
            let reg = Registry::new(vec![&CARD, &VEEMON, &ARMOR_CARD, &FILLER, &TAX]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &[TAX.number, VEEMON.number], true));
            g.players[0].hand = vec![CARD.number.into(), ARMOR_CARD.number.into()];
            g.players[0].deck = vec![FILLER.number.into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut gates = 0;
            while r == StepResult::AwaitDecision {
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        gates += 1;
                        e.answer_choice(Answer::Bool(pay))
                    }
                    DecisionKind::ChooseCards { options, .. } => {
                        let index = options.iter().position(|c| c == ARMOR_CARD.number).unwrap();
                        e.answer_choice(Answer::Indices(vec![index]))
                    }
                    other => panic!("unexpected tax question {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(gates, 1);
            assert_eq!(e.committed().players[0].battle[0].suspended, !pay);
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == &ARMOR_CARD.number.to_string()),
                pay
            );
            assert_eq!(
                crate::effective_dp(e.committed(), &reg, 1),
                if pay { 9000 } else { 7000 }
            );
        }
    }

    #[test]
    fn armor_form_predicate_reads_the_form() {
        assert!(is_armor_form(LiveCard::loose(&ARMOR_CARD)));
        assert!(!is_armor_form(LiveCard::loose(&PLAIN)));
        assert!(
            is_armor_form(LiveCard::loose(&CARD)),
            "Magnamon itself is an Armor Form card"
        );
    }
}
