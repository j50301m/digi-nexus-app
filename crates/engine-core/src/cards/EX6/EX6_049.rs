//! EX6-049 Devimon（デビモン） — Digimon / Purple / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Fallen Angel].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] If your opponent has 5 or fewer cards in their hand, delete 1 of
//!     your opponent's level 3 Digimon. If they have 7 or more, they trash 1 card in their hand.
//! [Inherited]
//!   [All Turns] While your opponent has 6 or fewer cards in their hand, this Digimon gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_049::DELETE_PICK;
use crate::decision::prompt::catalog::ex6_049::OPP_TRASH_PICK;

fn trash_if_ge7(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) >= 7 {
        let opp_pick = ctx.pick_zone_cards_for_prompt(
            opp,
            opp,
            CardZone::Hand,
            CardFilter::any(),
            1,
            1,
            &OPP_TRASH_PICK,
        )?;
        Ok(if opp_pick.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(vec![Op::TrashFromHand {
                player: opp,
                indices: opp_pick,
            }])
        })
    } else {
        Ok(Outcome::Nothing)
    }
}

/// `[On Play]`/`[When Digivolving]` reads the second condition after any deletion.
fn on_play_branch(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) <= 5 {
        if let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_level(3).max_level(3),
            false,
            &DELETE_PICK,
        )? {
            Ok(Outcome::then_sequence(
                vec![Op::Delete { iid }],
                |ctx, _applied| trash_if_ge7(ctx),
            ))
        } else {
            trash_if_ge7(ctx)
        }
    } else {
        trash_if_ge7(ctx)
    }
}

/// Inherited `[All Turns]`: +1000 DP while the opponent has ≤6 cards in hand.
fn inherited_opp_hand_dp_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.hand_len(opp) <= 6
}

pub static CARD: CardDef = CardDef {
    number: "EX6-049",
    name: "デビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] If your opponent has 5 or fewer cards in their hand, delete 1 of your opponent's level 3 Digimon. If they have 7 or more, they trash 1 card in their hand.",
            "【登場時】【進化時】相手の手札が5枚以下なら、Lv.3の相手のデジモン1体を消滅させる。相手の手札が7枚以上なら、相手は相手の手札を1枚破棄する。",
            "【登場時】【進化時】若對方手牌在5張以下，消滅對方1隻Lv.3的數碼寶貝。若對方手牌在7張以上，對方廢除對方手牌1張。",
            "【登场时】【进化时】若对方持有的手牌不多于5张，则消灭对方1只Lv.3的数码宝贝。若对方持有7张或更多手牌，则对方丢弃其1张手牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_branch(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_branch(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_opp_hand_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Devimon's INHERITED [All Turns] +DP is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] with opponent at ≤5 hand: delete 1 opponent Lv.3 Digimon (Lv.4 not a target).
    #[test]
    fn on_play_le5_deletes_opponent_lv3() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-049".into()];
        g.players[1].battle.push(inst(10, &["T-O3"])); // Lv.3 target
        g.players[1].battle.push(inst(11, &["T-O4"])); // Lv.4 not a target
        g.players[1].hand = vec!["T-O3".into(); 4]; // opponent ≤5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only opp Lv.3"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.3 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.4 untouched"
        );
    }

    // effect[1] `[When Digivolving]`: the same hand-size branch off the DIGIVOLVE entry (every test
    // around it enters through the `[On Play]` box).
    #[test]
    fn when_digivolving_le5_deletes_opponent_lv3() {
        static PURPLE3: CardDef = CardDef {
            number: "T-P3",
            name: "Purplethree",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4, &PURPLE3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"])); // the Purple Lv.3 digivolve source
        g.players[0].hand = vec!["EX6-049".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // for the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-O3"])); // Lv.3 target
        g.players[1].battle.push(inst(11, &["T-O4"])); // Lv.4 not a target
        g.players[1].hand = vec!["T-O3".into(); 4]; // opponent ≤5 → the delete branch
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
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-P3".to_string(), "EX6-049".to_string()]),
            "Devimon digivolved onto the Purple Lv.3"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.3 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.4 untouched"
        );
        assert_eq!(c.memory, 4, "the Purple Lv.3 digivolve line cost 2");
    }

    // [On Play] with opponent at ≥7 hand: the OPPONENT trashes 1 of THEIR hand (no delete).
    #[test]
    fn on_play_ge7_opponent_trashes() {
        let reg = Registry::new(vec![&CARD, &OPP3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-049".into()];
        g.players[1].battle.push(inst(10, &["T-O3"])); // present but NOT deleted (≥7 branch)
        g.players[1].hand = vec!["T-FILL".into(); 7]; // opponent ≥7
        let opp_before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            opp_before - 1,
            "opponent trashed 1 of their hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 survives (no delete at ≥7)"
        );
    }

    // [On Play] with opponent at exactly 6: neither branch fires.
    #[test]
    fn on_play_exactly_6_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-049".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].hand = vec!["T-FILL".into(); 6]; // exactly 6
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no prompt at exactly 6");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 survives at exactly 6"
        );
    }

    // Inherited [All Turns]: +1000 DP while the opponent has ≤6 cards in hand.
    #[test]
    fn inherited_plus_1000_while_opp_le6() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["EX6-049", "T-TOP"])); // Devimon under a Lv.4 top
        g.players[1].hand = vec!["EX6-049".into(); 6]; // opponent ≤6 → grant active
        let base = TOP.dp.test_value();
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, base + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            base + 1000,
            "+1000 while opponent ≤6 hand"
        );

        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 2;
        g2.players[0].battle.push(inst(1, &["EX6-049", "T-TOP"]));
        g2.players[1].hand = vec!["EX6-049".into(); 7]; // opponent 7 → no grant
        crate::persistent_test_support::assert_dp_zero_boundary(&g2, &reg, 1, base);
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            base,
            "no bonus while opponent has 7 hand"
        );
    }
}
