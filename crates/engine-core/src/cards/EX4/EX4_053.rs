//! EX4-053 Falcomon（ファルコモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Avian], Vaccine.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 purple Digimon card with [Ravemon] in
//!         its name or [Bird] or [Avian] in one of its traits and 1 [Keenan Crier] among them to your
//!         hand. Place the rest at the bottom of your deck in any order.
//! Inherited: [On Deletion] If deleted outside of a battle, your opponent trashes 1 card in their hand.
//! Security: (none)
//! Q&A: Q3495 — one applicable card can still be added. Q3496 — you MUST add as many as possible.
//!      Q3497 — for the inherited box, the OPPONENT chooses which card to trash.
//!
//! - effect[1] inherited `[On Deletion]` (BT4-088 opponent-discard + BT13-085 "outside of a battle"
//!   gate): if this card was deleted OUTSIDE a battle (`cause != Battle`), the opponent trashes 1 of
//!   their OWN hand cards of their choice.

use crate::card_query::catalog::ex4_053 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_053::GROUP_PURPLE_AVIAN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_053::GROUP_KEENAN_CRIER;

use crate::decision::prompt::catalog::ex4_053::OPP_TRASH_PICK;
use crate::decision::prompt::catalog::ex4_053::REVEAL_PROMPT;

/// 「名称に「レイヴモン」を含むか特徴に「鳥」を含む紫のデジモンカード」.
fn purple_ravemon_or_bird_avian(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.printed_colors().contains(&Color::Purple)
        && (d.matches_name(&query::NAME_CONTAINS_1)
            || d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD))
}

fn keenan_crier(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_3)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_PURPLE_AVIAN.clone()),
                    eligible: eligible_where(&purple_ravemon_or_bird_avian),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_KEENAN_CRIER.clone()),
                    eligible: eligible_where(&keenan_crier),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    if *owner != ctx.controller || *cause == Cause::Battle {
        return Ok(Outcome::Nothing); // "this card" + "outside of a battle"
    }
    let opp = 1 - ctx.controller;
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
    number: "EX4-053",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 purple Digimon card with [Ravemon] in its name or [Bird] or [Avian] in one of its traits and 1 [Keenan Crier] among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「レイヴモン」を含むか特徴に「鳥」を含む紫のデジモンカードと「イクト」1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中名稱包含「鴉神獸」或含有「鳥」特徵的紫色數碼寶貝卡和「郁人」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“渡鸦兽”或特征中包含“鸟”的紫色数码宝贝卡牌和1张“郁人”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                "【消滅時】このデジモンがバトル以外で消滅していたなら、相手は相手の手札を1枚破棄する。",
                "【消滅時】若此數碼寶貝因對戰之外的原因消滅時，對方廢除對方手牌1張。",
                "【消灭时】若此数码宝贝被战斗以外的方式消灭，则对方丢弃其1张手牌。",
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

    static RAVEMON: CardDef = CardDef {
        number: "T-RAVE",
        name: "レイヴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    static KEENAN: CardDef = CardDef {
        number: "T-KEEN",
        name: "イクト",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: add one purple [Bird] Digimon and one [Keenan Crier]; the rest go to the deck BOTTOM.
    #[test]
    fn adds_avian_and_keenan_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &KEENAN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Top 3 (offset 0,1,2) = RAVEMON, KEENAN, FILLER.
        g.players[0].hand = vec!["EX4-053".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-KEEN".into(), "T-RAVE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-RAVE"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-KEEN"));
        // FILLER put at the BOTTOM of the deck (deck front = bottom).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.number()),
            Some(&"T-FILL".to_string())
        );
    }

    // Inherited [On Deletion] outside a battle (effect delete): the opponent trashes 1 hand card.
    #[test]
    fn inherited_outside_battle_opponent_discards() {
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
        let reg = Registry::new(vec![&CARD, &RAVEMON, &FILLER, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // p0's carrier of Falcomon's inherited box (a Lv.6 top over the buried EX4-053).
        g.players[0].battle.push(inst(1, &["EX4-053", "T-RAVE"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[1].hand = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // The opponent's hand dropped from 2 to 1 (one card trashed of their choice).
        assert_eq!(e.committed().players[1].hand.len(), 1);
    }
}
