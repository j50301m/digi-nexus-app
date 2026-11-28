//! BT15-052 Puppetmon（ピノッキモン） — Digimon / Green / Lv.6 / DP 11000 / play 11 / digivolve Green 3 from Lv.5
//!   / Mega / Virus
//! Traits: Puppet / Dark Masters
//! [Effect]
//!   [On Play] [When Attacking] Return 1 of your opponent's suspended Digimon to the bottom of the
//!     deck.
//!   [Your Turn] This Digimon can only digivolve into white Digimon.
//!   [End of Opponent's Turn] Delete this Digimon. Then, you may play 1 Digimon card with the [Dark
//!     Masters] trait, other than [Puppetmon], from your hand without paying the cost.
//! [Inherited Effect]
//!   ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon, it performs any
//!     security checks it normally would.)
//! [Security] (none)
//! Q&A: Q2514 — a Dark Masters PLAYED by 031/052/066/079's [End of Opponent's Turn] does NOT re-fire
//!   its own [End of Opponent's Turn] that turn (it entered after the EOT triggers were collected; the
//!   `[Once Per Turn]`-free EOT box just isn't re-polled for a newly-entered instance this handover).
//!   Q2535 — Puppetmon CAN digivolve into a 2-colour Digimon that includes white.

use crate::card_query::catalog::bt15_052 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_052::PLAY_PICK;
use crate::decision::prompt::catalog::bt15_052::RETURN_PICK;

/// "into white Digimon" — the digivolve target card's colours include white (Q2535: 2-colour OK).
fn into_white(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::White)
}

/// "a [Dark Masters]-trait Digimon card other than [Puppetmon]" in hand.
fn dark_masters_not_puppetmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt15_052::TRAIT_EXACT_1.matches(&d)
        && !query::NAME_EXACT_1.matches(&d)
}

fn on_play_or_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

fn end_of_opponent_turn(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: me }],
        |ctx, _| play_after_deletion(ctx),
    ))
}

fn play_after_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(dark_masters_not_puppetmon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&choice) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            && let Some(&(hand_index, _)) = cands.get(choice)
        {
            ops.push(Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: hand_index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-052",
    name: "ピノッキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::DARK_MASTERS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] Return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【登場時】【アタック時】レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【攻擊時】將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【登场时】【攻击时】将对方1只处于休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] Delete this Digimon. Then, you may play 1 Digimon card with the [Dark Masters] trait, other than [Puppetmon], from your hand without paying the cost.",
                "【相手のターン終了時】このデジモンを消滅させる。その後、自分の手札から、「ピノッキモン」以外の特徴に「ダークマスターズ」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【對方回合結束時】消滅此數碼寶貝。之後，從我方手牌中，1張「木偶獸」以外擁有「黑暗四天王」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合结束时】消灭此数码宝贝。此后，可以从我方的手牌中，不支付费用登场1张“木偶兽”以外的拥有“黑暗四天王”特征的数码宝贝卡牌。",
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
                run: |ctx| on_play_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_opponent_turn(ctx),
            },
        ),
    ],
    // [Inherited] ＜Piercing＞ — keyword grant live while Puppetmon is a digivolution card (BT3-016).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    // [Your Turn] This Digimon can only digivolve into white Digimon (M10, BT4-115).
    digivolve_into: Some(DigivolveIntoRestriction {
        turn: TurnScope::YourTurn,
        accept: into_white,
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER_DM: CardDef = CardDef {
        number: "T-DM",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: return 1 of the opponent's SUSPENDED Digimon to the bottom of the deck.
    #[test]
    fn on_play_returns_suspended_opponent_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-052".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended → valid target
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // unsuspended → not a target
        let deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "suspended foe returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "unsuspended foe stays"
        );
        assert_eq!(r, StepResult::Idle);
        // Paying 11 from a legal 10 crosses memory; after the return resolves,
        // the opponent draws their only deck card at the start of their turn.
        assert_eq!(c.players[1].deck.len(), deck_before);
        assert_eq!(c.players[1].hand, vec!["T-FOE"]);
        assert!(
            e.events().iter().any(|event| matches!(
                event,
                ClientEvent::LeftField {
                    to: Zone::DeckBottom,
                    card,
                    ..
                } if card.iid == Some(10)
            )),
            "the chosen suspended foe actually reached the deck bottom before the draw"
        );
    }

    // [When Attacking]: same return-1-suspended-opponent effect, fired by declaring an attack.
    #[test]
    fn when_attacking_returns_suspended_opponent_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-052"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended → valid target
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // unsuspended → not a target
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-FOE".into(); 2];
        let deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "suspended foe returned by [When Attacking]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "unsuspended foe stays"
        );
        assert_eq!(
            c.players[1].deck.len(),
            deck_before + 1,
            "returned to the bottom of the deck"
        );
    }

    // [Your Turn] only-white: a non-white digivolve target is not legal; a white one is.
    #[test]
    fn can_only_digivolve_into_white() {
        assert!(CARD.digivolve_into.is_some());
        let into = CARD.digivolve_into.unwrap().accept;
        static WHITE: CardDef = CardDef {
            number: "T-W",
            name: "Whitemon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static WHITE_GREEN: CardDef = CardDef {
            number: "T-WG",
            name: "WhiteGreenmon",
            card_type: CardType::Digimon,
            colors: &[Color::White, Color::Green],
            level: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        assert!(into(LiveCard::loose(&WHITE)), "white target allowed");
        assert!(
            into(LiveCard::loose(&WHITE_GREEN)),
            "Q2535: a 2-colour incl. white is allowed"
        );
        assert!(
            !into(LiveCard::loose(&FOE)),
            "a non-white target is not allowed"
        );
    }

    // [End of Opponent's Turn]: Puppetmon deletes itself, then plays another [Dark Masters] free.
    #[test]
    fn eot_deletes_self_then_plays_other_dark_masters() {
        let reg = Registry::new(vec![&CARD, &OTHER_DM, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn ending → [End of Opponent's Turn] for p0's Puppetmon
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -3; // p1 side
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-052"], false)); // Puppetmon (p0)
        g.players[0].hand = vec!["T-DM".into()]; // a [Dark Masters] to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // hand turn back to p0 → fires p0's EOT
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Puppetmon deleted itself"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
            "another [Dark Masters] was played free"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
