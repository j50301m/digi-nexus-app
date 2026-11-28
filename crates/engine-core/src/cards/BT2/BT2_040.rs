//! BT2-040 Ophanimon（オファニモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega,
//! [Throne/Three Great Angels], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: [On Deletion] Place this card on top of your security stack face down.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn on_deletion_to_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Use the original source; another same-number copy cannot replace it.
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing); // not found (e.g. a token / removed-from-game route) → no-op
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: true,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-040",
    name: "オファニモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
        crate::TypeTrait::THRONE,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Place this card on top of your security stack face down.",
            "【消滅時】このカードを自分のセキュリティの上に裏向きで置く。",
            "【消滅時】將此卡片背面朝上放置在我方安全區上。",
            "【消灭时】将此卡牌正面朝下置于安防区最上方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_to_security(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Ophanimon (11000) attacks a suspended 15000 ⇒ it loses and is deleted; its [On Deletion]
    // moves the trashed Ophanimon onto the security stack TOP, face down (not left in trash).
    #[test]
    fn places_self_on_security_top_when_deleted() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT2-040"], false)); // 11000 attacker (will die)
        g.players[0].security = vec!["T-BIG".into()]; // an existing security card
        g.players[1].battle.push(stack_of(2, &["T-BIG"], true)); // 15000 suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("BT2-040"),
            "Ophanimon went to the security TOP (tail)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT2-040"),
            "it left the trash"
        );
        // Placed face down (§5-2-1-6) — the SecCard is the bare/face-down form.
        assert!(
            c.players[0].security.last().is_some_and(|s| !s.faceup),
            "placed face down"
        );
    }
}
