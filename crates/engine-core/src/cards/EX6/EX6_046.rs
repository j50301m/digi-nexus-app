//! EX6-046 DemiDevimon（ピコデビモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Evil].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [On Deletion] If your opponent has 5 or fewer cards in their hand, ＜Draw 1＞ and trash 1 card in
//!     your hand. If they have 7 or more, they trash 1 card in their hand.
//! [Inherited]
//!   [All Turns] While your opponent has 6 or fewer cards in their hand, this Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: Q3777 — with the opponent at ≤5 cards, the player that ACTIVATED this effect (the controller
//!   of the deleted DemiDevimon) is the one who draws and trashes from their own hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_046::OPP_TRASH_PICK;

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

/// `[On Deletion]`: settle the first condition, then read the opponent's current hand.
fn on_deletion_branch(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    if ctx.game.hand_len(opp) <= 5 {
        Ok(Outcome::then_sequence(
            vec![Op::Draw { player: p, n: 1 }],
            |ctx, _applied| {
                let ops = trash_one_in_hand(ctx)?;
                if ops.is_empty() {
                    trash_if_ge7(ctx)
                } else {
                    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
                        trash_if_ge7(ctx)
                    }))
                }
            },
        ))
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
    number: "EX6-046",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If your opponent has 5 or fewer cards in their hand, ＜Draw 1＞ and trash 1 card in your hand. If they have 7 or more, they trash 1 card in their hand.",
            "【消滅時】相手の手札が5枚以下なら、≪1ドロー≫し、自分の手札を1枚破棄する。相手の手札が7枚以上なら、相手は相手の手札を1枚破棄する。",
            "【消滅時】若對方手牌在5張以下，《1抽》，並廢除我方手牌1張。若對方手牌在7張以上，對方廢除對方手牌1張。",
            "【消灭时】若对方持有的手牌不多于5张，则《抽1张卡》，并丢弃我方的1张手牌。若对方持有7张或更多手牌，则对方丢弃其1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_branch(ctx),
        },
    )],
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

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon that deletes iid 1 (a Cause::Effect deletion → fires [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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
    // A Lv.3 top so DemiDevimon's INHERITED [All Turns] +DP is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion] with opponent at ≤5 hand: the ACTIVATOR draws 1 then trashes 1 of their own hand.
    #[test]
    fn on_deletion_le5_activator_draws_and_trashes() {
        let reg = Registry::new(vec![&CARD, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-046"])); // p0's DemiDevimon
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-FILL".into()]; // 1 card
        g.players[0].deck = vec!["T-FILL".into()]; // 1 card to draw
        g.players[1].hand = vec!["T-FILL".into(); 3]; // opponent ≤5
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
        // Drew 1 (+1) then trashed 1 (−1) → net same size; the trash grew by 1.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "draw 1 then trash 1 = net 0"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "a card was trashed from hand"
        );
    }

    // [On Deletion] with opponent at ≥7 hand: the OPPONENT trashes 1 of THEIR hand.
    #[test]
    fn on_deletion_ge7_opponent_trashes() {
        let reg = Registry::new(vec![&CARD, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-046"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[1].hand = vec!["T-FILL".into(); 7]; // opponent ≥7
        let opp_before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
        assert_eq!(
            e.committed().players[1].hand.len(),
            opp_before - 1,
            "the opponent trashed 1 of their hand"
        );
    }

    // [On Deletion] with opponent at exactly 6: neither branch fires.
    #[test]
    fn on_deletion_exactly_6_does_nothing() {
        let reg = Registry::new(vec![&CARD, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-046"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].hand = vec!["T-FILL".into(); 6]; // exactly 6
        let p0_hand = g.players[0].hand.len();
        let opp_hand = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no prompt — neither branch fires at exactly 6"
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), p0_hand, "no draw/trash at 6");
        assert_eq!(
            c.players[1].hand.len(),
            opp_hand,
            "opponent hand untouched at 6"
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
        g.players[0].battle.push(inst(1, &["EX6-046", "T-TOP"])); // DemiDevimon under a Lv.3 top
        g.players[1].hand = vec!["EX6-046".into(); 6]; // opponent ≤6 → grant active
        let base = TOP.dp.test_value();
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, base + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            base + 1000,
            "+1000 while opponent ≤6 hand"
        );

        // Bump opponent to 7 cards → the grant turns off.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 2;
        g2.players[0].battle.push(inst(1, &["EX6-046", "T-TOP"]));
        g2.players[1].hand = vec!["EX6-046".into(); 7]; // opponent 7 → no grant
        crate::persistent_test_support::assert_dp_zero_boundary(&g2, &reg, 1, base);
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            base,
            "no bonus while opponent has 7 hand"
        );
    }
}
