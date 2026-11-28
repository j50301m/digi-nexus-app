//! BT13-082 Peckmon（ペックモン） — Digimon / Purple / Lv.4 / DP 5000 / play 5 / digivolve Purple 2 from Lv.3
//! Traits: Avian · Form Champion · Attribute Vaccine
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!   opponent to attack it instead.)
//! [Inherited] [On Deletion] If deleted outside of a battle, your opponent trashes 1 card in their
//!   hand.
//! [Security] (none)
//! Q&A: Q2326 the OPPONENT chooses which card to trash. Q2327 "outside of a battle" = the deletion
//!   CAUSE is not a battle loss (`Cause::Battle`); an effect deletion in a battle context still fires.
//!
//! - printed ＜Blocker＞ = `Property::Blocker` (engine-fixed §16-5).
//! - inherited `[On Deletion]`: identical to BT13-079's — non-battle deletion of the carrier → the
//!   OPPONENT trashes 1 card from their own hand (opp = chooser, Q2326).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_082::OPP_TRASH_PICK;

fn inherited_non_battle_opp_trash(ctx: &Ctx) -> RunResult {
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    if *owner != ctx.controller || *cause == Cause::Battle {
        return Ok(Outcome::Nothing); // "this card" + "outside of a battle"
    }
    let opp = 1 - ctx.controller;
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
    number: "BT13-082",
    name: "ペックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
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
    traits: &[crate::TypeTrait::AVIAN],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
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
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_non_battle_opp_trash(ctx),
        },
    )],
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

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-082"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // Inherited [On Deletion] outside a battle: the opponent trashes 1 hand card (Q2326 opp chooses).
    #[test]
    fn inherited_non_battle_deletion_opponent_trashes_hand() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &DEL, &HC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-082", "T-PUR"])); // Peckmon buried (inherited live)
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
