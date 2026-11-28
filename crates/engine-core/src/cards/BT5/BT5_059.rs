//! BT5-059 Keramon（ケラモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Unidentified], Unknown.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal 5 cards from the top of your deck. Add 1 Digimon card with
//!         [Unidentified] in its type and 1 [Arata Sanada] card among them to your hand. Place the
//!         remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1335, Q1336.

use crate::card_query::catalog::bt5_059 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt5_059::GROUP_UNIDENTIFIED_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt5_059::GROUP_ARATA_SANADA;

use crate::decision::prompt::catalog::bt5_059::REVEAL_ARATA_PROMPT;
use crate::decision::prompt::catalog::bt5_059::REVEAL_UNIDENTIFIED_PROMPT;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [Unidentified] Digimon add and the [Arata Sanada] add are roles
            // over the same reveal — both "up to 1" (Q1335: each add is independent), two distinct cards
            // via the window's unconditional cross-role exclusion.
            let uni_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt5_059::TRAIT_EXACT_1.matches(&d)
            });
            let arata_offsets = offsets_where(&|d| d.matches_name(&query::NAME_EXACT_ARATA_SANADA));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_UNIDENTIFIED_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_UNIDENTIFIED_DIGIMON.clone()),
                            eligible: uni_offsets,
                            min: 0, // Q1335: each add is independent ("up to 1")
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_ARATA_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ARATA_SANADA.clone()),
                            eligible: arata_offsets,
                            min: 0,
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
    number: "BT5-059",
    name: "ケラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::UNIDENTIFIED],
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
            "[On Play] Reveal 5 cards from the top of your deck. Add 1 Digimon card with [Unidentified] in its type and 1 [Arata Sanada] card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンする。その中の特徴に「種族不明」を持つデジモンカードと「真田アラタ」1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開5張卡片。將其中擁有「種族不明」特徵的數碼寶貝卡和「真田新」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的5张卡牌。将其中1张拥有“种族不明”特征的数码宝贝卡牌和1张“真田新”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Unidentified]-type Digimon (a candidate for the first add).
    static UNI_DIGI: CardDef = CardDef {
        number: "T-UNI",
        name: "ユニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    // The [Arata Sanada] Tamer (the second add).
    static ARATA: CardDef = CardDef {
        number: "T-ARATA",
        name: "真田アラタ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: reveal 5 → add the [Unidentified] Digimon AND the [Arata Sanada], rest to deck
    // bottom.
    #[test]
    fn on_play_adds_unidentified_and_arata() {
        let reg = Registry::new(vec![&CARD, &UNI_DIGI, &ARATA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT5-059".into()];
        // tail = deck top: offsets 0..5 = UNI(o0), ARATA(o1), F(o2), F(o3), F(o4).
        g.players[0].deck = vec![
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-ARATA".into(),
            "T-UNI".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        // ONE window: the [Unidentified] Digimon for role 0, the [Arata Sanada] for role 1.
        r = resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![1]]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-UNI".to_string()),
            "[Unidentified] Digimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ARATA".to_string()),
            "[Arata Sanada] added"
        );
        assert_eq!(c.players[0].deck.iter().filter(|x| *x == "T-F").count(), 3);
        // 3 returned to bottom
    }

    // Q1335: only an [Arata Sanada] revealed (no [Unidentified] Digimon) — the player may still
    // add the [Arata Sanada].
    #[test]
    fn on_play_adds_only_arata_when_no_unidentified() {
        let reg = Registry::new(vec![&CARD, &ARATA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT5-059".into()];
        // offsets: ARATA(o0), F(o1..o4).
        g.players[0].deck = vec![
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-ARATA".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        // The window still asks (the [Arata Sanada] role has a candidate); the [Unidentified]
        // role is empty and takes nothing.
        assert_eq!(r, StepResult::AwaitDecision);
        r = resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![], vec![0]]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ARATA".to_string())
        );
        assert_eq!(c.players[0].deck.iter().filter(|x| *x == "T-F").count(), 4);
    }
}
