//! BT20-005 Kapurimon（カプリモン） — Digimon (Digi-Egg) / Black / Lv.2 / In-Training / [Lesser][LIBERATOR].
//! Effect: (none)
//! Inherited: [Your Turn] When this Digimon checks face-up security cards, it gains ＜Jamming＞ for the
//!            turn.
//! Security: (none)
//!
//! References: Q4284, §13-1-8-3.

use crate::cards::prelude::*;

fn inherited_face_up_check_grants_jamming(ctx: &Ctx) -> RunResult {
    let Event::SecurityChecked {
        attacker, face_up, ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] only.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // Self-scoped: this inherited box belongs to the CHECKING carrier.
    if ctx.self_iid.clone() != Some(attacker.clone()) {
        return Ok(Outcome::Nothing);
    }
    // N6: "checks FACE-UP security cards" — only a check that looked at a face-up card grants.
    if !face_up {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![attacker],
        keyword: Kw::Jamming,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-005",
    name: "カプリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon checks face-up security cards, it gains ＜Jamming＞ for the turn.",
            "【自分のターン】このデジモンが表向きのセキュリティをチェックしたとき、ターン終了まで、このデジモンは≪ジャミング≫を得る。",
            "【我方回合】此數碼寶貝確認正面朝上的安全區卡片時，在回合結束前，此數碼寶貝獲得《干擾》。",
            "【我方的回合】当此数码宝贝判定正面朝上的安防卡牌时，直到回合结束为止，此数码宝贝获得《干扰》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::SecurityChecked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_face_up_check_grants_jamming(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (Kapurimon buried) — a Lv.4 black attacker that performs the security check.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A low-DP security Digimon the 6000 attacker WINS against (so the attack continues and we can
    // observe the post-check keyword state without the attacker being deleted).
    static SEC_LOW: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: checking a FACE-UP security card grants ＜Jamming＞ for the turn.
    #[test]
    fn face_up_check_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SEC_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-005", "T-CAR"])); // checker, Kapurimon buried
        // p1's TOP security card is FACE UP → the check looks at a face-up card.
        g.players[1].security = vec![SecCard {
            card: "T-SEC".into(),
            faceup: true,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "checking a face-up security card granted ＜Jamming＞"
        );
    }

    // A check over only FACE-DOWN security does NOT grant ＜Jamming＞.
    #[test]
    fn face_down_check_does_not_grant() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SEC_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-005", "T-CAR"]));
        // FACE-DOWN security (the default).
        g.players[1].security = vec![SecCard {
            card: "T-SEC".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Jamming),
            "a face-down-only check must not grant ＜Jamming＞"
        );
    }
}
