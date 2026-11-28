//! BT18-031 Neemon（ネーモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / digivolve Yellow 0 from Lv.2 /
//!   Rookie / Data / [Beast].
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Hybrid] or [Ten
//!   Warriors] trait and 1 yellow Tamer card with inherited effects among them to the hand. Return the
//!   rest to the bottom of the deck.
//!   [Your Turn] [Once Per Turn] When any of your Tamers with inherited effects are played, gain 1 memory.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2954 — you MUST add as many cards to your hand as possible (each slot mandatory when filled).
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_031::GROUP_HYBRID_OR_TEN_WARRIORS;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_031::GROUP_YELLOW_TAMER_WITH_INHERITED;

use crate::decision::prompt::catalog::bt18_031::ADD_HYBRID;
use crate::decision::prompt::catalog::bt18_031::ADD_TAMER;

/// "[Hybrid] or [Ten Warriors] trait" — any card type, ANY of the two traits.
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt18_031::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_031::TRAIT_EXACT_2.matches(&d)
}

/// "a Tamer card with inherited effects" (Q2717 idiom, BT17-009) = a Tamer whose lower text carries an
/// "Inherited Effect" box (a printed `[Inherited]` effect / inherited-scoped persistent / security-mod
/// / digivolve-cost grant). A Tamer with ONLY a `[Security]` box does NOT count.
fn tamer_with_inherited(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

/// "a YELLOW Tamer card with inherited effects" — the slot-2 reveal predicate.
fn yellow_tamer_with_inherited(d: &impl CardFacts) -> bool {
    d.printed_colors().contains(&Color::Yellow) && tamer_with_inherited(d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` ⇒ index safe.
            // ONE window: slot 1 a [Hybrid]/[Ten Warriors] card, slot 2 a yellow
            // Tamer-with-inherited — each mandatory when present (Q2954); "a DIFFERENT revealed card" is
            // the window's unconditional cross-role exclusion.
            let hybrid_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, hybrid_or_ten_warriors);
            let tamer_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, yellow_tamer_with_inherited);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_HYBRID.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_HYBRID_OR_TEN_WARRIORS.clone()),
                            eligible: hybrid_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TAMER.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_TAMER_WITH_INHERITED.clone()),
                            eligible: tamer_offsets,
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

fn when_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "your Tamers"
        }
        // "with inherited effects" — read the just-played Tamer's top def.
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| tamer_with_inherited(&d)) {
            return false;
        }
        true
    })
}

fn when_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-031",
    name: "ネーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Hybrid] or [Ten Warriors] trait and 1 yellow Tamer card with inherited effects among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ハイブリッド体」/「十闘士」を持つカード1枚と進化元効果を持つ黄のテイマーカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「混合體」/「十鬥士」特徵的卡片和1張持有進化元效果的黃色馴獸師卡加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“混合体”/“十斗士”特征的卡牌和1张拥有进化源效果的黄色驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your Tamers with inherited effects are played, gain 1 memory.",
                "【自分のターン】[ターンに1回]進化元効果を持つ自分のテイマーが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方持有進化元效果的馴獸師登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方拥有进化源效果的驯兽师登场时，内存值+1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(when_tamer_played_trigger)),
                run: |ctx| when_tamer_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_D: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A YELLOW Tamer WITH an inherited box → qualifies for slot 2 + the gain-memory trigger.
    static YELLOW_TAMER_INHERIT: CardDef = CardDef {
        number: "T-YTI",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    // A Tamer with ONLY a [Security] box → does NOT qualify.
    static TAMER_SECURITY: CardDef = CardDef {
        number: "T-TS",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayThisSecurityCard,
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drive_grouped(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // [On Play]: reveal Hybrid + yellow Tamer-with-inherited + plain → add both, plain to deck bottom.
    #[test]
    fn on_play_adds_hybrid_and_yellow_inherited_tamer() {
        let reg = Registry::new(vec![&CARD, &HYBRID_D, &YELLOW_TAMER_INHERIT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-031".into()];
        // top→bottom: offsets 0/1/2 = HYB / YTI / PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-YTI".into(), "T-HYB".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "[Hybrid] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YTI"),
            "yellow Tamer-with-inherited added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }

    // [Your Turn]: playing a Tamer-with-inherited gains 1 memory (Neemon buried so its top box is live).
    #[test]
    fn playing_inherited_tamer_gains_memory() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER_INHERIT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-031"])); // Neemon on top → its [Your Turn] box live
        g.players[0].hand = vec!["T-YTI".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        assert_eq!(r, StepResult::Idle);
        // before(3) − T-YTI play cost(2) + Neemon's +1 = 2; without the +1 it would be 1, so the
        // gain DID fire (the Tamer play cost itself nets the total below `before`).
        assert_eq!(
            e.committed().memory,
            before - 2 + 1,
            "gained 1 memory off the inherited-Tamer play"
        );
    }

    // [Your Turn] negative: a [Security]-only Tamer (no inherited effects) does NOT gain memory.
    #[test]
    fn security_only_tamer_does_not_gain() {
        let reg = Registry::new(vec![&CARD, &TAMER_SECURITY, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-031"]));
        g.players[0].hand = vec!["T-TS".into()]; // play cost 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        assert_eq!(r, StepResult::Idle);
        // Memory dropped exactly by the play cost (3 → 1): NO +1 gain for a Tamer without inherited effects.
        assert_eq!(
            e.committed().memory,
            1,
            "no +1 gain for a Tamer without inherited effects (only the cost-2 play applied)"
        );
    }
}
