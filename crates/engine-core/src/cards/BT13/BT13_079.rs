//! BT13-079 Falcomon（ファルコモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / digivolve Purple 0 from Lv.2
//! Traits: Avian · Form Rookie · Attribute Vaccine
//! [Effect] [On Play] 1 of your purple Digimon gains ＜Retaliation＞ until the end of your opponent's
//!   turn.
//! [Inherited] [On Deletion] If deleted outside of a battle, your opponent trashes 1 card in their
//!   hand.
//! [Security] (none)
//! Q&A: Q2321 the OPPONENT chooses which card to trash. Q2322 "outside of a battle" = the deletion
//!   CAUSE is not a battle loss (`Cause::Battle`) — an effect deletion during the opponent's attack
//!   still fires.
//!
//! - inherited `[On Deletion]`: when the carrier is deleted OUTSIDE OF A BATTLE (cause != battle),
//!   the OPPONENT trashes 1 card from their own hand (opp = chooser, Q2321).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_079::OPP_TRASH_PICK;
use crate::decision::prompt::catalog::bt13_079::RETALIATION_PICK;

fn on_play_grant_retaliation(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::your_digimon().color(Color::Purple));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RETALIATION_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Retaliation,
        duration: until_their_turn_end(ctx),
    }]))
}

fn inherited_non_battle_opp_trash(ctx: &Ctx) -> RunResult {
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    // "this card" + "outside of a battle" (Q2322: cause != battle).
    if *owner != ctx.controller || *cause == Cause::Battle {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    // The OPPONENT chooses which of their own hand cards to trash (Q2321); empty hand → no-op.
    if ctx.game.hand_len(opp) == 0 {
        return Ok(Outcome::Nothing);
    }
    let indices = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &OPP_TRASH_PICK)?;
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: opp,
        indices,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-079",
    name: "ファルコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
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
    traits: &[crate::TypeTrait::AVIAN],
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
                "[On Play] 1 of your purple Digimon gains ＜Retaliation＞ until the end of your opponent's turn.",
                "【登場時】次の相手のターン終了まで、紫の自分のデジモン1体は≪道連れ≫を得る。",
                "【登場時】在下一個對方回合結束前，我方1隻紫色數碼寶貝獲得《同行》。",
                "【登场时】直到下个对方的回合结束为止，我方的1只紫色数码宝贝获得《同归于尽》效果。",
            ),
        },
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
                "[On Deletion] If deleted outside of a battle, your opponent trashes 1 card in their hand.",
                "【消滅時】バトル以外で消滅していたなら、相手は相手の手札を1枚破棄する。",
                "【消滅時】若因對戰之外的原因消滅時，對方廢除對方手牌1張。",
                "【消灭时】若被战斗以外的方式消灭，则对方丢弃其1张手牌。",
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
                run: |ctx| on_play_grant_retaliation(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_non_battle_opp_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
    static HC: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: grant ＜Retaliation＞ to a chosen purple Digimon.
    #[test]
    fn on_play_grants_retaliation_to_purple() {
        let reg = Registry::new(vec![&CARD, &PURPLE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PUR"])); // the grant target
        g.players[0].hand = vec!["BT13-079".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Retaliation),
            "the purple Digimon gained ＜Retaliation＞"
        );
    }

    // Inherited [On Deletion] outside a battle (effect delete): the opponent trashes 1 hand card.
    #[test]
    fn inherited_non_battle_deletion_opponent_trashes_hand() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &DEL, &HC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // p0 Digimon with Falcomon buried (the inherited carrier), deleted by p0's own effect
        // (an effect deletion = "outside of a battle").
        g.players[0].battle.push(inst(1, &["BT13-079", "T-PUR"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[1].hand = vec!["T-HC".into(), "T-HC".into()];
        let before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].hand.len(),
            before - 1,
            "the opponent trashed 1 card from their hand"
        );
    }
}
