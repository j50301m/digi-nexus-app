//! BT24-031 Elecmon（エレキモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Mammal]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Iliad] trait and 1 card
//!     with the [TS] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] You may add your top security card to the hand. Then, if
//!     you have 0 security cards, ＜Recovery +1 ≪Deck≫＞.
//! Security: (none)
//! Q&A: Q5611 — with 0 security cards the inherited effect can still be activated (skip the add,
//!   the ＜Recovery +1＞ half still applies).

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_031::GROUP_ILIAD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_031::GROUP_TS;

use crate::decision::prompt::catalog::bt24_031::ADD_ILIAD;
use crate::decision::prompt::catalog::bt24_031::ADD_SECURITY_GATE;
use crate::decision::prompt::catalog::bt24_031::ADD_TS;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |trait_name: &crate::TraitRef| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, |d| trait_name.matches(&d))
            };
            // ONE window: group A "1 card with the [Iliad] trait" (any card type), group B
            // "1 card with the [TS] trait" — "two distinct cards" is the window's unconditional
            // cross-role exclusion.
            let iliad_offsets = offsets_where(&crate::card_query::catalog::bt24_031::TRAIT_EXACT_1);
            let ts_offsets = offsets_where(&crate::card_query::catalog::bt24_031::TRAIT_EXACT_2);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_ILIAD.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ILIAD.clone()),
                            eligible: iliad_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TS.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TS.clone()),
                            eligible: ts_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[When Attacking][OPT]`: may add the top security card to hand; then, if 0 security
/// cards remain, ＜Recovery +1 ≪Deck≫＞ (Q5611: activatable with 0 security — recovery only).
fn inherited_attack_security_cycle(ctx: &Ctx) -> RunResult {
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid) {
        return Ok(Outcome::Nothing); // the carrier of this inherited box is the attacker
    }
    let p = ctx.controller;
    let sec_len = ctx.game.security_len(p);
    let mut ops: Vec<Op> = Vec::new();
    if sec_len > 0 && ctx.pick_yesno_prompt(&ADD_SECURITY_GATE)? {
        // Top of the security stack = the Vec tail (the next card a check would reveal).
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![sec_len - 1],
        });
    }
    let next = move |ctx: &Ctx| {
        Ok(if ctx.game.security_len(p) == 0 {
            Outcome::Sequence(vec![Op::ToSecurityFromDeck { player: p, n: 1 }])
        } else {
            Outcome::Nothing
        })
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT24-031",
    name: "エレキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Iliad] trait and 1 card with the [TS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「イリアス」を持つカード1枚と特徴に「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「伊利亞斯」特徵的卡片和1張擁有「TS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“伊利亚斯”特征的卡牌和1张拥有“TS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may add your top security card to the hand. Then, if you have 0 security cards, ＜Recovery +1 ≪Deck≫＞.",
                "【アタック時】[ターンに1回]自分のセキュリティを上から1枚手札に加えられる。その後、自分のセキュリティが0枚なら、≪リカバリー+1《デッキ》≫。",
                "【攻擊時】［每回合1次］可以從我方安全區最上面將1張卡片加入手牌。之後，若我方安全區卡片0張，《復活+1《卡組》》。",
                "【攻击时】[每回合1次]可以将我方安防区最上方的1张卡牌加入手牌。此后，若我方的安防卡牌为0张，则《恢复+1〈卡组〉》。",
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
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_security_cycle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ILIAD: CardDef = CardDef {
        number: "T-ILI",
        name: "Iliadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static TSTAM: CardDef = CardDef {
        number: "T-TST",
        name: "Tstamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 — one [Iliad] + one [TS] to hand, rest to the bottom.
    #[test]
    fn on_play_adds_iliad_and_ts() {
        let reg = Registry::new(vec![&CARD, &ILIAD, &TSTAM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-031".into()];
        // deck tail = top: reveal window (top→down) = ILI, TST, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-TST".into(), "T-ILI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ILI"),
            "added the [Iliad] card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TST"),
            "added the [TS] card"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the lone non-match went to the bottom"
        );
    }

    // Inherited: with 1 security card, "yes" adds it to hand → 0 left → ＜Recovery +1＞ refills.
    #[test]
    fn inherited_add_then_recovery_when_last_security_taken() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-031", "T-CAR"])); // Elecmon buried
        g.players[0].security = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-CAR".into(), "T-CAR".into()];
        g.players[1].security = vec!["T-FILL".into()]; // the checked card (DP 1000 < 5000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the former top security card is in hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery +1＞ refilled from the deck"
        );
        assert_eq!(c.players[0].deck.len(), 1, "one deck card became security");
    }

    // Q5611: with 0 security cards the box still activates — no add, ＜Recovery +1＞ only.
    #[test]
    fn q5611_recovery_fires_with_zero_security() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-031", "T-CAR"]));
        g.players[0].security = vec![];
        g.players[0].deck = vec!["T-CAR".into(), "T-CAR".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "Q5611: recovery without an add"
        );
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // Declining the add with security remaining: no add, no recovery.
    #[test]
    fn declining_add_skips_recovery() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-031", "T-CAR"]));
        g.players[0].security = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-CAR".into(), "T-CAR".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the add
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "security untouched");
        assert_eq!(c.players[0].deck.len(), 2, "no recovery happened");
        assert!(c.players[0].hand.is_empty(), "nothing was added to hand");
    }
}
