//! EX4-054 Wendigomon（ウェンディモン） — Purple/Green Digimon, Lv.4, DP 4000, play cost 4, Champion, [Beastkin], Virus.
//! Digivolve: Purple/Green Lv.3: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! Special Digivolution Condition: [Digivolve] 2 from Lv.3 w/[Terriermon] or [Lopmon] in name.
//! Effect: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon
//!         adds the suspended Digimon's DP and gains ＜Security Attack +1＞ for the attack.)
//! Inherited: [End of Attack][Once Per Turn] If you have another suspended Digimon in play, return 1
//!            green Digimon card from your trash to your hand.
//! Security: (none)
//!
//! - printed ＜Alliance＞ (§16-24): `properties`.
//!
//! - digivolve: printed Purple/Green Lv.3 cost 3 (two OR lines) + two SDC lines "Lv.3 w/[Terriermon]"
//!   and "Lv.3 w/[Lopmon]" (name-contains, cost 2).
//!
//! - inherited `[End of Attack][OPT]`: if you have ANOTHER suspended Digimon in play, return 1 green
//!   Digimon card from your trash to your hand (mandatory when a candidate exists; ST10-09 tutor idiom).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_054::RETURN_PICK;

fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have another suspended Digimon in play" — a friendly Digimon other than self, suspended.
    let has_other_suspended = !ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)).suspended(true))
        .is_empty();
    if !has_other_suspended {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let picks = ctx.pick_zone_cards_prompt(
        p,
        CardZone::Trash,
        CardFilter::any()
            .card_type(CardType::Digimon)
            .color(Color::Green),
        1,
        1,
        &RETURN_PICK,
    )?;
    if picks.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: picks,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-054",
    name: "ウェンディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Terriermon] or [Lopmon] in name: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("テリアモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("ロップモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Attack][Once Per Turn]",
            "【アタック終了時】[ターンに1回]",
            "【攻擊結束時】［每回合1次］",
            "【攻击结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Attack][Once Per Turn] If you have another suspended Digimon in play, return 1 green Digimon card from your trash to your hand.",
            "【アタック終了時】[ターンに1回]他のレスト状態の自分のデジモンがいるなら、自分のトラッシュから緑のデジモンカード1枚を手札に戻す。",
            "【攻擊結束時】［每回合1次］若場上存在我方其他休息狀態的數碼寶貝，從我方廢卡區中，將1張綠色數碼寶貝卡放回手牌。",
            "【攻击结束时】[每回合1次]若我方场上存在其它处于休息状态的数码宝贝，则从我方的废弃区中将1张绿色数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfAttack,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_end_of_attack(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST5: CardDef = CardDef {
        number: "T-HOST5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static GREEN_TRASH: CardDef = CardDef {
        number: "T-GT",
        name: "GreenTrashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Printed ＜Alliance＞.
    #[test]
    fn has_printed_alliance() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX4-054"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Alliance));
    }

    // Inherited [End of Attack]: with another suspended Digimon in play, return a green Digimon
    // from trash to hand.
    #[test]
    fn inherited_returns_green_from_trash_when_other_suspended() {
        let reg = Registry::new(vec![&CARD, &HOST5, &GREEN_TRASH, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // Attacker carrying Wendigomon's inherited box (a Lv.5 host over buried EX4-054).
        g.players[0]
            .battle
            .push(inst(1, &["EX4-054", "T-HOST5"], false));
        // Another friendly Digimon, already SUSPENDED (the "another suspended Digimon" gate).
        g.players[0].battle.push(inst(2, &["T-ALLY"], true));
        g.players[0].trash = vec!["T-GT".into()];
        g.players[1].security = vec![SecCard::down(("T-ALLY".to_string()).into())]; // security so the attack proceeds
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-GT"),
            "the green Digimon was returned from trash to hand at end of attack"
        );
    }
}
