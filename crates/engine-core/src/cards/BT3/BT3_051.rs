//! BT3-051 Dokugumon（ドクグモン） — Green Digimon, Lv.4, DP 5000, play cost 6, Champion, [Insectoid], Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 level 5 and 1 level 6 Digimon card
//!         among them to your hand. Trash the remaining cards.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt3_051::GROUP_LV5_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt3_051::GROUP_LV6_ADD;

use crate::decision::prompt::catalog::bt3_051::ADD_LV5;
use crate::decision::prompt::catalog::bt3_051::ADD_LV6;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // `is_level` answers for a reveal-scoped "also treated as level N" too (BT17-068, Q2826).
            let lv = |lv: u8| move |r: &RevealedCard| r.is_digimon_card() && r.is_level(lv);
            // ONE window: the Lv.5 add and the Lv.6 add are roles over the same reveal — "one
            // physical card can't fill both" is the window's unconditional cross-role exclusion.
            let lv5_offsets = revealed_offsets_where(&revealed, lv(5));
            let lv6_offsets = revealed_offsets_where(&revealed, lv(6));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_LV5.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_LV5_ADD.clone()),
                            eligible: lv5_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_LV6.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_LV6_ADD.clone()),
                            eligible: lv6_offsets,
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
                rest: RevealRemainder::Trash,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-051",
    name: "ドクグモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::INSECTOID],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 level 5 and 1 level 6 Digimon card among them to your hand. Trash the remaining cards.",
            "【登場時】自分のデッキの上から3枚オープンする。その中のLv.5とLv.6のデジモンカード1枚ずつを手札に加える。残ったカードは破棄する。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中Lv.5和Lv.6的數碼寶貝卡各1張加入手牌。廢除其餘卡片。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张Lv.5的数码宝贝卡牌和1张Lv.6的数码宝贝卡牌加入手牌。剩余的卡牌丢弃。",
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

    static D5: CardDef = CardDef {
        number: "T-D5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static D6: CardDef = CardDef {
        number: "T-D6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &D5, &D6, &OPT])
    }

    // Reveal window top→down = D5, D6, OPT: exactly one Lv.5 and one Lv.6 Digimon ⇒ both forced
    // into the hand; the Option is trashed.
    #[test]
    fn on_play_adds_one_lv5_and_one_lv6_trashes_rest() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].hand = vec!["BT3-051".into()];
        // deck index 0 = bottom; top = last. Window top→down = D5, D6, OPT.
        g.players[0].deck = vec!["T-OPT".into(), "T-D6".into(), "T-D5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the Lv.5 role takes D5 (option 0), the Lv.6 role takes D6 (option 1).
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-D5"), "Lv.5 added");
        assert!(c.players[0].hand.iter().any(|x| x == "T-D6"), "Lv.6 added");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "Option trashed"
        );
        assert!(c.players[0].deck.is_empty(), "all 3 revealed were consumed");
    }

    // No Lv.5/Lv.6 among the top 3 ⇒ no add, all 3 trashed, no decision.
    #[test]
    fn on_play_no_match_trashes_all() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].hand = vec!["BT3-051".into()];
        g.players[0].deck = vec!["T-OPT".into(), "T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-OPT").count(),
            3,
            "all 3 trashed"
        );
        assert!(c.players[0].deck.is_empty());
    }
}
