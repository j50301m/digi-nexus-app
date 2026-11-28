//! EX9-002 Tsunomon（ツノモン） — Blue Digi-Egg, In-Training, Lesser/DM/Ver.2.
//! Effect: (none printed)
//! Inherited: [Your Turn] [Once Per Turn] When face-down cards are placed in this Digimon's
//!            digivolution cards, this Digimon may digivolve into a [Ver.2] trait Digimon card in the
//!            hand with the digivolution cost reduced by 1.
//! Security: (none)
//!
//! References: §4-7-9.

use crate::cards::prelude::*;

fn when_facedown_placed(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // Only a FACE-DOWN placement under THIS host (empty `placed` = the §4-7-9 hidden facedown case).
    match &ctx.event {
        Event::UnderPlaced {
            host: h, face_down, ..
        } if *h == host && *face_down > 0 => egg_digivolve_into_hand(
            ctx,
            host,
            &crate::card_query::catalog::ex9_002::TRAIT_EXACT_1,
            &crate::effect_evolution::catalog::ex9_002::RESPECT,
        ),
        _ => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX9-002",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When face-down cards are placed in this Digimon's digivolution cards, this Digimon may digivolve into a [Ver.2] trait Digimon card in the hand with the digivolution cost reduced by 1.",
            "【自分のターン】[ターンに1回]このデジモンの進化元に裏向きのカードが置かれたとき、このデジモンを手札の特徴に「Ver.2」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【我方回合】［每回合1次］背面朝上的卡片放置在此數碼寶貝的進化元時，此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「Ver.2」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当此数码宝贝的进化源中放置正面朝下的卡牌时，可以将此数码宝贝以需支付的进化费用-1进化成手牌中拥有“Ver.2”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_facedown_placed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier: ＜Training＞ is the shipped mechanism that buries a card FACE DOWN under its own
    // host, which is the only way this inherited box is ever reached.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        effects: &[Effect::staged(When::Main, TRAINING_BOX)],
        ..CardDef::EMPTY
    };
    static VER2_TARGET: CardDef = CardDef {
        number: "T-VER2",
        name: "Ver2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DM, crate::TypeTrait::VER_2],
        ..CardDef::EMPTY
    };

    // The face-UP counterpart: a `[Main]` that buries a trash card under itself face up, so the
    // engine raises `UnderPlaced` with a NON-empty `placed` list — the case this card must ignore.
    static FACEUP_HOST: CardDef = CardDef {
        number: "T-UPHOST",
        name: "Upmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: ctx.controller,
                            host: me,
                            indices: vec![0],
                            below_top: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    // ＜Training＞ buries the deck top FACE DOWN under the host → the inherited [Your Turn][OPT] sees
    // the empty-`placed` under-placement and digivolves the host into the [Ver.2] hand card at −1.
    #[test]
    fn facedown_placement_digivolves_host_into_ver2_hand_card_at_minus_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER2_TARGET, &FACEUP_HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-002", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[0].hand = vec!["T-VER2".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 1 },
            &[
                Answer::Bool(true), // accept the ＜Training＞ gate
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-VER2"),
            "digivolved into the [Ver.2] hand card"
        );
        assert_eq!(
            me.facedown_digivolution().len(),
            1,
            "＜Training＞ placed the deck top face down"
        );
        assert_eq!(c.memory, 8 - 1, "printed digivolve cost 2, reduced by 1");
    }

    // A FACE-UP under-placement (non-empty `placed`) leaves this face-down-only effect asleep:
    // the host keeps its own top card and the [Ver.2] card stays in hand.
    #[test]
    fn faceup_placement_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER2_TARGET, &FACEUP_HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-002", "T-UPHOST"]));
        g.players[0].trash = vec!["T-HOST".into()];
        g.players[0].hand = vec!["T-VER2".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 1 }, &[]);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-UPHOST"),
            "no digivolution — the placement was face up"
        );
        assert_eq!(c.players[0].hand, vec!["T-VER2".to_string()]);
        assert_eq!(c.memory, 8);
    }

    // §15-7-4: declining the ＜Training＞ gate suspends nothing and buries nothing, and the
    // declaration is still available the same turn.
    #[test]
    fn declining_the_training_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER2_TARGET, &FACEUP_HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-002", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[0].hand = vec!["T-VER2".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 1 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(!me.suspended, "nothing was suspended");
        assert_eq!(me.facedown_digivolution().len(), 0, "nothing was buried");
        assert_eq!(c.players[0].deck.len(), 2, "the deck is untouched");
        assert_eq!(c.players[0].hand, vec!["T-VER2".to_string()]);
        assert_eq!(c.memory, 8);
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Training＞ is still offered"
        );
    }

    #[test]
    fn training_stays_complete_when_the_ver2_digivolve_is_declined() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER2_TARGET, &FACEUP_HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-002", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[0].hand = vec!["T-VER2".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 1 },
            &[Answer::Bool(true), Answer::Bool(false)],
        );
        let me = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(me.stack_top().map(String::as_str), Some("T-HOST"));
        assert_eq!(me.facedown_digivolution().len(), 1);
        assert_eq!(e.committed().players[0].hand, vec!["T-VER2".to_string()]);
    }
}
