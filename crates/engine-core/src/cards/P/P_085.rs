//! P-085 Dracmon（ドラクモン） — purple Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Virus / アンデッド型.
//! Digivolve: purple Lv.2, cost 0.
//! Effect: [On Play] If you have a purple Tamer and it's your turn, this Digimon may digivolve into a Digimon card with the [Dark Animal] or [Undead] trait in your trash.
//! 【登場時】紫の自分のテイマーがいるとき、自分のターンなら、このデジモンを自分のトラッシュの特徴に「魔獣型」か「アンデッド型」を持つデジモンカードに進化コストを支払って進化できる。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_085::*;

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Purple))
    })
}
fn evolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller || !has_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::p_085::RESPECT.mode();
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &mode,
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.is_digimon_card()
                && (crate::card_query::catalog::p_085::DARK_ANIMAL.matches(&d)
                    || crate::card_query::catalog::p_085::UNDEAD.matches(&d))
        },
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVOLVE_GATE, |ctx| {
        let opts = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
            .collect();
        let Some(trash_index) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &EVOLVE_PICK)?
            .first()
            .and_then(|&j| cands.get(j))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: me,
            trash_index,
            payment: Payment::FULL,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "P-085",
    name: "ドラクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::UNDEAD],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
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
            "[On Play] If you have a purple Tamer and it's your turn, this Digimon may digivolve into a Digimon card with the [Dark Animal] or [Undead] trait in your trash.",
            "【登場時】紫の自分のテイマーがいるとき、自分のターンなら、このデジモンを自分のトラッシュの特徴に「魔獣型」か「アンデッド型」を持つデジモンカードに進化コストを支払って進化できる。",
            "【登場時】場上存在我方紫色馴獸師時，若是我方回合，此數碼寶貝可以耗費進化消耗值進化成我方廢卡區中擁有「魔獸型」或「不死型」特徵的數碼寶貝卡。",
            "【登场时】当我方的场上存在紫色驯兽师时，若是我方的回合，则可以支付进化费用将此数码宝贝进化成我方废弃区中拥有“魔兽型”或“不死型”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: evolve,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{
        act, answer, board, finish, idle_restore, inst, recolor_own_tamer, registry,
    };
    #[test]
    fn legal_dark_animal_from_trash_evolves_and_pays_cost() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(2, &["BT2-090"]));
        g.players[0].trash = vec!["BT4-082".into()];
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, result);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some("BT4-082"))
                .unwrap()
                .stack(),
            &[CARD.number, "BT4-082"]
        );
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(e.committed().memory, 5);
        assert_eq!(e.committed().players[0].hand.len(), 1);
        idle_restore(&e, &r);
    }
    #[test]
    fn q4178_never_ignores_level_color_or_trait_requirements() {
        let r = registry();
        for trash in ["BT9-077", "ST1-05", "BT6-074"] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(2, &["BT2-090"]));
            g.players[0].trash = vec![trash.into()];
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, result);
            assert_eq!(e.committed().players[0].trash.as_slice(), &[trash]);
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
            );
            assert_eq!(e.committed().memory, 7);
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn purple_tamer_must_be_yours_and_declining_keeps_trash_card() {
        let r = registry();
        for t in [
            None,
            Some((0, "ST1-12")),
            Some((1, "BT2-090")),
            Some((0, "BT2-090")),
        ] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            if let Some((owner, tamer)) = t {
                g.players[owner].battle.push(inst(2, &[tamer]));
            }
            g.players[0].trash = vec!["BT4-082".into()];
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            let result = if t == Some((0, "BT2-090")) {
                answer(&mut e, &r, Answer::Optional(None))
            } else {
                result
            };
            finish(&mut e, &r, result);
            assert_eq!(e.committed().players[0].trash.as_slice(), &["BT4-082"]);
            assert_eq!(e.committed().memory, 7);
            idle_restore(&e, &r);
        }
    }
    static OTHER_TURN_PLAY: CardDef = CardDef {
        number: "T-P085-OTHER-TURN",
        name: "Effect play fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: 0,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn opponent_turn_play_never_activates_trash_evolution() {
        let mut cards = crate::cards::all_cards();
        cards.push(&OTHER_TURN_PLAY);
        let r = Registry::new(cards);
        let mut g = board();
        g.turn = 1;
        g.memory = -3;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec!["BT4-082".into()];
        g.players[0].battle.push(inst(2, &["BT2-090"]));
        g.players[1]
            .battle
            .push(inst(10, &[OTHER_TURN_PLAY.number]));
        let mut e = Engine::new(g, &r);
        let result = act(&mut e, &r, Action::ActivateMain { iid: 10 });
        finish(&mut e, &r, result);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
        );
        assert_eq!(e.committed().players[0].trash.as_slice(), &["BT4-082"]);
        assert_eq!(e.committed().memory, -3);
        idle_restore(&e, &r);
    }
    #[test]
    fn duskmon_current_tamer_color_controls_the_real_on_play_effect() {
        let r = registry();
        for (tamer, color, qualified) in [
            ("BT2-090", Color::Red, false),
            ("P-062", Color::Purple, true),
        ] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(2, &[tamer]));

            g.players[0].trash = vec!["BT4-082".into()];
            let enemy = inst(20, &["ST1-05"]);
            g.players[1].battle.push(enemy);
            g.players[1].hand = vec!["BT18-078".into()];
            let mut e = Engine::new(g, &r);
            recolor_own_tamer(&mut e, &r, color);

            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });

            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|instance| instance.stack_top().map(String::as_str) == Some("BT4-082")),
                qualified
            );
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card.as_str() == "BT4-082"),
                !qualified
            );
            assert_eq!(e.committed().memory, if qualified { -2 } else { 0 });
            idle_restore(&e, &r);
        }
    }
}
