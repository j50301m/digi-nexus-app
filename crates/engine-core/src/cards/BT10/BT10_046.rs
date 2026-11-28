//! BT10-046 Palmon（パルモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Vegetation], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Vegetation] or [Plant] in
//!         one of its traits, and 1 card with [Fairy] in its traits among them to your hand. Place the
//!         rest at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: reveal top 4, add 1 「特徴に「植物型」を含む」 card (Q1971: 古代植物型/
//!   食虫植物型 match the fragment) AND 1 (DIFFERENT) 「特徴に「妖精型」を持つ」 card, rest to deck
//!   bottom (the owned reveal batch). Mandatory-as-possible (Q1972/Q1973: not optional — add as many as
//!   the reveal allows). Two distinct picks (a card matching both groups can fill only one).

use crate::card_query::catalog::bt10_046 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_046::GROUP_VEGETATION_OR_PLANT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_046::GROUP_FAIRY;

use crate::decision::prompt::catalog::bt10_046::FAIRY_PICK;
use crate::decision::prompt::catalog::bt10_046::VEG_PICK;

// 「特徴に「植物型」を含む」 — Q1971: 古代植物型/食虫植物型 match the fragment.
fn vegetation_or_plant(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_CONTAINS_VEGETATION)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the [Vegetation]/[Plant] add and the [Fairy] add are roles over the
            // same reveal — "two DIFFERENT cards" is the window's unconditional cross-role exclusion.
            let veg_offsets = revealed_offsets_where(&revealed, vegetation_or_plant);
            let fairy_offsets =
                revealed_offsets_where(&revealed, |r| r.matches_trait(&query::TRAIT_EXACT_FAIRY));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: VEG_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_VEGETATION_OR_PLANT.clone()),
                            eligible: veg_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: FAIRY_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_FAIRY.clone()),
                            eligible: fairy_offsets,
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

pub static CARD: CardDef = CardDef {
    number: "BT10-046",
    name: "パルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::VEGETATION],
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Vegetation] or [Plant] in one of its traits, and 1 card with [Fairy] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「植物型」を含むカードと特徴に「妖精型」を持つカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中含有「植物型」特徵的卡片和擁有「妖精型」特徵的卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张特征中包含“植物型”的卡牌和1张拥有“妖精型”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEG: CardDef = CardDef {
        number: "T-VEG",
        name: "Vegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    static ANCIENT_PLANT: CardDef = CardDef {
        number: "T-AP",
        name: "Ancientmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANCIENT_PLANT], // Q1971: contains the 「植物型」 fragment
        ..CardDef::EMPTY
    };
    static FAIRY_CARD: CardDef = CardDef {
        number: "T-FAY",
        name: "Faymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: reveal top 4 (Veg, Fairy, AncientPlant, Plain); add 1 Veg/Plant + 1 Fairy; rest bottom.
    #[test]
    fn on_play_adds_one_veg_and_one_fairy() {
        let reg = Registry::new(vec![&CARD, &VEG, &ANCIENT_PLANT, &FAIRY_CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT10-046".into()];
        // deck top→bottom: top = last element. Order so offsets 0/1/2/3 = VEG/FAIRY/AP/PLAIN.
        g.players[0].deck = vec![
            "T-PLN".into(),
            "T-AP".into(),
            "T-FAY".into(),
            "T-VEG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEG"),
            "added the [Vegetation]"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FAY"),
            "added the [Fairy]"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PLN"),
            "plain not added"
        );
    }

    // Q1971: 古代植物型 contains the 「植物型」 fragment, so it fills that group.
    #[test]
    fn ancient_plant_counts_as_plant() {
        let reg = Registry::new(vec![&CARD, &ANCIENT_PLANT, &FAIRY_CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT10-046".into()];
        // top 4: AncientPlant, Plain, Plain, Plain (no Fairy → only the plant adds).
        g.players[0].deck = vec![
            "T-PLN".into(),
            "T-PLN".into(),
            "T-PLN".into(),
            "T-AP".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-AP"),
            "[Ancient Plant] added via the 「植物型」 fragment"
        );
    }
}
