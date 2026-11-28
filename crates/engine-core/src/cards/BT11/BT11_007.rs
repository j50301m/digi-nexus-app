//! BT11-007 Biyomon（ピヨモン） — Red Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Bird], Vaccine.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 red Digimon card with [Vaccine] in
//!         its traits and 1 red Tamer card among them to your hand. Place the rest at the bottom of
//!         your deck in any order.
//! Inherited: [On Deletion] If you have a red Tamer in play, gain 1 memory.
//! Security: (none)
//!
//! - `[On Play]` reveal-add (two-distinct reveal idiom, BT3-008/BT10-008): reveal top 3, add up to
//!   TWO DISTINCT cards — group A = a red DIGIMON with [Vaccine] in its traits, group B = a red
//!   TAMER. Q2050/2051: add as many as possible (each group min1/max1 over its candidates; the Tamer
//!   pick excludes the offset taken by the Digimon pick → two distinct cards). Rest → deck bottom.
//!   Q2049: the red Tamer does NOT need [Vaccine] — the [Vaccine] restriction applies ONLY to the
//!   Digimon clause (per-clause predicates differ).
//!
//! - inherited `[On Deletion]`: if the controller has a red Tamer in play, gain 1 memory. Q2052: a
//!   simultaneous self+own-red-Tamer deletion does NOT fire (the red Tamer is no longer in play to
//!   satisfy the condition — read at resolution).

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_007::GROUP_RED_VACCINE_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_007::GROUP_RED_TAMER;

use crate::decision::prompt::catalog::bt11_007::REVEAL_DIGIMON_PROMPT;
use crate::decision::prompt::catalog::bt11_007::REVEAL_TAMER_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // group A: a red DIGIMON with [Vaccine] in its traits. In DCG the Vaccine/Virus/Data line is the
            // card's ATTRIBUTE (the `Attribute` field), which "[Vaccine] in its traits" references — a real
            // red Vaccine Digimon (e.g. BT11-007 itself) lists Vaccine ONLY as its attribute, not a digi_type.
            // A `rule_trait`-granted "[Vaccine]" also counts. (Same convention as BT11-089.)
            let digimon_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Red)
                    && crate::card_query::catalog::bt11_007::TRAIT_EXACT_1.matches(&d)
            });
            // group B: a red TAMER (Q2049: no [Vaccine] requirement here).
            let tamer_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Red)
            });
            // ONE window: both adds are roles over the same reveal — "two distinct cards" is
            // the window's unconditional cross-role exclusion.
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_DIGIMON_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RED_VACCINE_DIGIMON.clone()),
                            eligible: digimon_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_TAMER_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RED_TAMER.clone()),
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

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    // "If you have a red Tamer in play, gain 1 memory" — read at resolution (Q2052).
    let has_red_tamer = ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
    });
    if has_red_tamer {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT11-007",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If you have a red Tamer in play, gain 1 memory.",
                "【消滅時】赤の自分のテイマーがいるとき、メモリー+1。",
                "【消滅時】場上存在我方紅色馴獸師時，記憶體+1。",
                "【消灭时】当我方的场上存在红色驯兽师时，内存值+1。",
            ),
        },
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 red Digimon card with [Vaccine] in its traits and 1 red Tamer card among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ワクチン種」を持つ赤のデジモンカードと赤のテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「疫苗種」特徵的紅色數碼寶貝卡和紅色馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“疫苗种”特征的红色数码宝贝卡牌和1张红色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_VAX: CardDef = CardDef {
        number: "T-RV",
        name: "RedVaxmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    // A red Digimon WITHOUT [Vaccine] (Data) — NOT a group-A candidate.
    static RED_DATA: CardDef = CardDef {
        number: "T-RD",
        name: "Redナノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Data,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A red Tamer WITHOUT [Vaccine] — still a valid group-B candidate (Q2049).
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q2050/2051: with a red [Vaccine] Digimon AND a red Tamer revealed, add BOTH; the rest to bottom.
    #[test]
    fn on_play_adds_red_vaccine_digimon_and_red_tamer() {
        let reg = Registry::new(vec![&CARD, &RED_VAX, &RED_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-007".into()];
        // tail = top: revealed offsets 0..3 = RED_VAX(o0), RED_TAMER(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-RT".into(), "T-RV".into()];
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // ONE window: role 0 takes the red [Vaccine] Digimon (option 0), role 1 the red Tamer (option 1).
        let r = e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RV".to_string()),
            "red [Vaccine] Digimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RT".to_string()),
            "red Tamer added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler to deck bottom"
        );
    }

    // Q2049: a red Tamer with NO [Vaccine] is still addable; a red Data Digimon is NOT (Digimon clause
    // requires [Vaccine]).
    #[test]
    fn on_play_red_data_digimon_not_eligible_but_tamer_is() {
        let reg = Registry::new(vec![&CARD, &RED_DATA, &RED_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-007".into()];
        // revealed: RED_DATA(o0), RED_TAMER(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-RT".into(), "T-RD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        // The window still asks (the Tamer role has a candidate); the empty Digimon role takes
        // nothing (no red [Vaccine] Digimon among the reveal).
        assert_eq!(r, StepResult::AwaitDecision);
        r = resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![], vec![1]]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RT".to_string()),
            "red Tamer added (no [Vaccine] needed)"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RD".to_string()),
            "red Data Digimon NOT added"
        );
    }

    // inherited [On Deletion]: gain 1 memory only if a red Tamer is in play at resolution.
    #[test]
    fn inherited_gains_memory_with_red_tamer() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
        let reg = Registry::new(vec![&CARD, &RED_VAX, &RED_TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's carrier
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // p0: a carrier over a buried Biyomon (inherited box live) + a red Tamer.
        g.players[0].battle.push(inst(1, &["BT11-007", "T-RV"]));
        g.players[0].battle.push(inst(2, &["T-RT"]));
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::ActivateMain { iid: 3 });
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
        // memory is signed for p0; the gain moves it toward p0 by 1.
        assert_eq!(
            e.committed().memory - before,
            1,
            "gained 1 memory (red Tamer in play)"
        );
    }

    // Regression: "a red Tamer in play" is the Tamer's CURRENT colour. A printed-blue
    // Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the memory fires.
    // (The printed read answered "blue" and gained nothing.)
    #[test]
    fn inherited_gains_memory_with_a_tamer_that_is_red_only_by_effect() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_VAX, &BLUE_TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-007", "T-RV"]));
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        act_scripted(&mut e, Action::ActivateMain { iid: 3 }, &[]);
        assert_eq!(
            e.committed().memory - before,
            1,
            "the Tamer is red NOW ⇒ gained 1 memory"
        );
    }
}
