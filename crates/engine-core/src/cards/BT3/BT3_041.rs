//! BT3-041 Cherubimon（ケルビモン） — Yellow Digimon, Lv.6, DP 11000, play cost 11, Mega,
//! [Cherub/Three Great Angels], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: [When Attacking] If you have 3 or fewer security cards, place 1 yellow Digimon card
//!         from your trash on top of your security stack face down.
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[When Attacking]` (`ActiveAt::Top`, fires for the attacking carrier): gated on the
//! controller having ≤3 security cards, then place 1 yellow Digimon card from trash onto the
//! security TOP face down (`Op::ToSecurityFromTrash{top:true}`, §3-1-3-5). Mandatory when any
//! yellow Digimon exists in the trash (forced when exactly one); skipped when the trash has none.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_041::TRASH_TO_SEC;

fn when_attacking_to_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "If you have 3 or fewer security cards" — gate.
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    let trash = &ctx.game.trash(p);
    let cands: Vec<(usize, CardId)> = trash
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let d = ctx.registry.get(c)?;
            (d.printed_card_type() == CardType::Digimon
                && d.printed_colors().contains(&Color::Yellow))
            .then(|| (i, c.clone()))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let pick = ctx.pick_from_cards_prompt(opts, 1, 1, &TRASH_TO_SEC)?;
    let Some((index, _)) = pick.first().and_then(|&j| cands.get(j).cloned()) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: true,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-041",
    name: "ケルビモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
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
        crate::TypeTrait::CHERUB,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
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
            "[When Attacking] If you have 3 or fewer security cards, place 1 yellow Digimon card from your trash on top of your security stack face down.",
            "【アタック時】自分のセキュリティが3枚以下のとき、自分のトラッシュから、黄のデジモンカード1枚を自分のセキュリティの上に裏向きで置く。",
            "【攻擊時】我方安全區有3張卡片以下時，從我方廢卡區中，將1張黃色的數碼寶貝卡背面朝上放置在我方安全區上。",
            "【攻击时】当我方持有的安防卡牌不多于3张时，从我方废弃区中将1张黄色数码宝贝卡牌正面朝下置于我方安防区的最上方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_to_security(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y_DIGI: CardDef = CardDef {
        number: "T-YD",
        name: "YellowDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // With ≤3 security and a yellow Digimon in trash, attacking the player places it onto the
    // security TOP face down.
    #[test]
    fn when_attacking_places_yellow_from_trash() {
        let reg = Registry::new(vec![&CARD, &Y_DIGI, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT3-041"])); // the attacker
        g.players[0].trash = vec!["T-YD".into()]; // a yellow Digimon to recover
        g.players[0].security = vec!["T-OPT".into()]; // 1 ≤ 3
        g.players[1].security = vec!["T-OPT".into()]; // a non-Digimon so the attack just checks
        let mut e = Engine::new(g, &reg);
        // The trash has exactly one yellow Digimon ⇒ a forced single-option pick.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-YD"),
            "yellow Digimon placed on the security TOP"
        );
        assert!(
            c.players[0].security.last().is_some_and(|s| !s.faceup),
            "placed face down"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-YD"),
            "left the trash"
        );
    }

    // With 4+ security the gate fails — no placement, no decision.
    #[test]
    fn no_placement_with_four_or_more_security() {
        let reg = Registry::new(vec![&CARD, &Y_DIGI, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT3-041"]));
        g.players[0].trash = vec!["T-YD".into()];
        g.players[0].security = vec!["T-OPT".into(); 4]; // 4 > 3
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YD"),
            "stays in trash"
        );
        assert_eq!(c.players[0].security.len(), 4, "no placement");
    }
}
