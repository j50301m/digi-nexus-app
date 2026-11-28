//! BT14-042 Kunemon（クネモン） — Digimon / Green / Lv.3 / DP 2000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Virus
//! Traits: Larva
//! [Effect]
//!   [On Play] By suspending this Digimon, reveal the top 3 cards of your deck. Add 1 green card
//!     among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §15-7, §15-7-2.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt14_042::GROUP_GREEN;

use crate::decision::prompt::catalog::bt14_042::COST_GATE;

use crate::decision::prompt::catalog::bt14_042::ADD_PICK;

const ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2: "by suspending this Digimon" — unpayable if already suspended / under a can't-suspend lock.
        if is_suspended(ctx.game, &self_iid) || ctx.restricted(&self_iid, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7: the deck is revealed after the suspend was paid.
            Ok(Outcome::reveal(
                p,
                3,
                RevealRemainder::DeckBottom,
                move |ctx, batch| {
                    let reveal = ctx.revealed(&batch);
                    // offset 0 = the deck top = the last Vec element.
                    // "1 green card among them" — any card type whose colours include green.
                    let green_offsets: Vec<DeckOffset> =
                        revealed_offsets_where(&reveal, |d| d.has_color(Color::Green));
                    // "Add 1 green card among them" is mandatory when a green card is revealed (min 1,
                    // forced when exactly one); no green card revealed ⇒ the group is empty and the add is
                    // skipped.
                    let groups = vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_GREEN.clone()),
                        eligible: green_offsets,
                        min: 1,
                        max: 1,
                    }];
                    let to_hand_offsets =
                        ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?;
                    Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                        batch,
                        routes: vec![RevealRoute::Hand(to_hand_offsets)],
                        rest: RevealRemainder::DeckBottom,
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-042",
    name: "クネモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::LARVA],
    effect_texts: &[EffectText {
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
            "[On Play] By suspending this Digimon, reveal the top 3 cards of your deck. Add 1 green card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】このデジモンをレストさせることで、自分のデッキの上から3枚オープンする。その中の緑のカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】使此數碼寶貝休息，並從我方卡組最上面翻開3張卡片。將其中1張綠色卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】可将此数码宝贝转换为休息状态，并翻开我方卡组最上方的3张卡牌。将其中的1张绿色卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: suspend self → reveal top 3 → add the 1 green card, rest to the deck bottom.
    #[test]
    fn on_play_suspends_self_adds_green() {
        let reg = Registry::new(vec![&CARD, &GREEN, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-042".into()];
        // deck top (Vec tail) → bottom: GREEN, RED, RED.
        g.players[0].deck = vec!["T-RED".into(), "T-RED".into(), "T-GRN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // grouped add: GREEN is at offset 0 (deck top).
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        let self_inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT14-042"))
            .expect("Kunemon on field");
        assert!(self_inst.suspended, "Kunemon suspended itself (the cost)");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GRN"),
            "the green card was added to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RED"),
            "the non-green cards were not added"
        );
    }

    #[test]
    fn declining_suspend_never_reveals_the_deck() {
        let reg = Registry::new(vec![&CARD, &GREEN, &RED]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![RED.number.into(), GREEN.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(
            e.game().players[0].deck,
            vec![RED.number.to_string(), GREEN.number.to_string()]
        );
        assert!(!e.game().players[0].battle[0].suspended);
        assert_eq!(e.game().memory, 2);
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Revealed { .. }))
        );
    }
}
