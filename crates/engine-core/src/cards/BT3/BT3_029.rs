//! BT3-029 Goldramon（ゴッドドラモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega,
//! [Holy Dragon]/[Four Great Dragons], Vaccine.
//! Digivolve: Lv.5 Blue: Cost 3.
//! Effect: [Your Turn][Once Per Turn] When you play another Digimon, unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn on_another_played_unsuspend_self(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    if !ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "When YOU play …"
        }
        if *iid == me {
            return false; // "ANOTHER Digimon" — not this one's own play
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-029",
    name: "ゴッドドラモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】[每回合1次]",
            "【我方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play another Digimon, unsuspend this Digimon.",
            "【自分のターン】[ターンに1回]他の自分のデジモンが登場したとき、このデジモンをアクティブにする。",
            "【我方回合】[每回合1次]我方其他數碼寶貝登場時，此數碼寶貝を置為活動狀態。",
            "【我方的回合】［每回合1次］当我方的其它数码宝贝登场时，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_another_played_unsuspend_self(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0), // cost 0 keeps memory on p0's side (no turn pass)
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Playing another Digimon on your turn unsuspends the suspended Goldramon, once per turn.
    #[test]
    fn another_play_unsuspends_goldramon_once() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT3-029"], true)); // suspended Goldramon
        g.players[0].hand = vec!["T-OTHER".into(), "T-OTHER".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Goldramon unsuspended on the first other-play"
        );
        // Re-suspend; a second play this turn does NOT unsuspend again ([Once Per Turn]).
        let mut g2 = e.committed().clone();
        if let Some(i) = g2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            i.suspended = true;
        }
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e2.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the OPT was already spent this turn"
        );
    }
}
