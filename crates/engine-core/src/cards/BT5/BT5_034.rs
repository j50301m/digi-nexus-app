//! BT5-034 Kotemon（コテモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] Reveal 5 cards from the top of your deck. Add up to 2 yellow Digimon cards with
//!         [Warrior] and/or [Holy Warrior] in their types among them to your hand. Place the
//!         remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1316.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_034::ADD_PICK;

fn accept(def: &impl CardTraits) -> bool {
    def.is_digimon_card()
        && def.printed_colors().contains(&Color::Yellow)
        && (crate::card_query::catalog::bt5_034::TRAIT_EXACT_1.matches(def)
            || crate::card_query::catalog::bt5_034::TRAIT_EXACT_2.matches(def))
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` ⇒ index safe.
            // up to 2, optional mass pick — no separate gate.
            let to_hand_offsets =
                pick_cards_from_revealed_where(ctx, &reveal, accept, 0, 2, &ADD_PICK)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-034",
    name: "コテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::REPTILE],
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
            "[On Play] Reveal 5 cards from the top of your deck. Add up to 2 yellow Digimon cards with [Warrior] and/or [Holy Warrior] in their types among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンする。その中の特徴に「戦士型」か「聖騎士型」を持つ黄のデジモンカード2枚までを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開5張卡片。將其中至多2張擁有「戰士型」或「聖騎士型」特徵的黃色數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的5张卡牌。将其中最多2张拥有“战士型”或“圣骑士型”特征的黄色数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static WAR: CardDef = CardDef {
        number: "T-WAR",
        name: "Warmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WARRIOR],
        ..CardDef::EMPTY
    };
    static HOLY: CardDef = CardDef {
        number: "T-HOLY",
        name: "Holymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HOLY_WARRIOR],
        ..CardDef::EMPTY
    };
    static NONYEL: CardDef = CardDef {
        number: "T-NY",
        name: "NonYel",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WARRIOR], // Warrior but RED → excluded
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: reveal 5 (Warrior, HolyWarrior, RedWarrior, Plain, Plain), add the yellow Warrior +
    // yellow Holy Warrior (2 total), rest to deck bottom. The red Warrior is excluded.
    #[test]
    fn adds_up_to_two_matching_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &WAR, &HOLY, &NONYEL, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT5-034".into()];
        // top→bottom: offsets 0..4 = WAR, HOLY, NONYEL, PLAIN, PLAIN.
        g.players[0].deck = vec![
            "T-PLN".into(),
            "T-PLN".into(),
            "T-NY".into(),
            "T-HOLY".into(),
            "T-WAR".into(),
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-WAR"),
            "added the yellow Warrior"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HOLY"),
            "added the yellow Holy Warrior"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-NY"),
            "red Warrior NOT added"
        );
    }
}
