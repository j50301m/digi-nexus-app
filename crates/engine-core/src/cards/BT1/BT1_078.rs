//! BT1-078 Jagamon（ジャガモン） — Green Lv.5 Digimon, DP 7000, play cost 7, [Vegetation], Vaccine.
//! Digivolve: Lv.4 green, cost 3.
//! Effect: [When Attacking] Reveal 3 cards from the top of your deck. You can digivolve this
//!         card into 1 level 6 green Digimon card among them without paying its memory cost.
//!         Place the remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! Q1588/Q1589: finish digivolution and its draw from unrevealed cards before returning the rest.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_078::DIGIVOLVE_PROMPT;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let selected = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |d| {
                    d.is_digimon_card()
                        && d.is_level(6)
                        && d.printed_colors().contains(&Color::Green)
                        && ctx.revealed_digivolution_available(&target, d)
                },
                0,
                1,
                &DIGIVOLVE_PROMPT,
            )?;
            let rest = Op::ReturnRevealed {
                batch: batch.clone(),
                to_top_offsets: vec![],
            };
            let Some(offset) = selected.first().copied() else {
                return Ok(Outcome::Sequence(vec![rest]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::DigivolveRevealed {
                    batch,
                    offset,
                    target,
                }],
                move |_, _| Ok(Outcome::Sequence(vec![rest.clone()])),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-078",
    name: "ジャガモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Reveal 3 cards from the top of your deck. You can digivolve this card into 1 level 6 green Digimon card among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
            "【アタック時】自分のデッキの上から3枚オープンする。その中の緑のLv.6のデジモンカード1枚に、このデジモンからコストを支払わずに進化できる。残ったカードは好きな順番でデッキの下に戻す。",
            "【攻擊時】從我方卡組最上面翻開3張卡片。可將其中1張綠色Lv.6的數碼寶貝卡，以此數碼寶貝為基底進行進化不耗費消耗值。其餘卡片依任意順序放回卡組下面。",
            "【攻击时】翻开我方卡组最上方的3张卡牌。可以将此数码宝贝不支付费用进化成其中的1张Lv.6绿色数码宝贝卡牌，剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A level-6 green Mega that digivolves from a Lv.5 green source (accepts Jagamon).
    static MEGA: CardDef = CardDef {
        number: "T-MEGA",
        name: "Megamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Attacking reveals 3, the player picks the Lv.6 green, and Jagamon digivolves into it free.
    // (Revert the digivolve in the op handler → the top stays Jagamon.)
    #[test]
    fn reveal_then_free_digivolve_into_level6_green() {
        let reg = Registry::new(vec![&CARD, &MEGA, &FILLER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-078"], false));
        // Deck tail = top: MEGA is the very top (offset 0), then two fillers.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-MEGA".into()];
        g.players[1].battle.push(inst(2, &["T-FOE"], true)); // suspended → legal target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(2),
                }
            ),
            StepResult::AwaitDecision
        );
        assert!(e.events().iter().any(|event| matches!(event,
            ClientEvent::Revealed { player: 0, cards } if cards.len() == 3)));
        assert!(
            e.game().players[0].deck.is_empty(),
            "the choice follows actual disclosure"
        );
        // The only candidate is offset 0 (the MEGA) — pick it.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        // Jagamon (iid 1) is now MEGA on top, with Jagamon as its digivolution card underneath.
        let top = c.players[0].battle[0].stack_top().cloned();
        assert_eq!(
            top.as_deref(),
            Some("T-MEGA"),
            "digivolved into the revealed Mega"
        );
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            2,
            "Jagamon now a digivolution card"
        );
        // Q1588: all three were public, so no unrevealed card remains for the bonus draw.
        let in_deck = c.players[0].deck.iter().filter(|x| *x == "T-FILL").count();
        let in_hand = c.players[0].hand.iter().filter(|x| *x == "T-FILL").count();
        assert_eq!(in_deck, 2);
        assert_eq!(in_hand, 0);
    }
}
