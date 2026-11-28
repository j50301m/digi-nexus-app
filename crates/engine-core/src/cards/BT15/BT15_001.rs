//! BT15-001 Yokomon（ピョコモン） — Digimon (Digi-Egg) / Red / Lv.2 / In-Training / [Bulb].
//! Effect: (none)
//! Inherited: [On Deletion] Return 1 Digimon card with [Avian], [Bird], [Beast], [Animal] or
//!            [Sovereign], other than [Sea Animal], in one of its traits from your trash to the hand.
//! Security: (none)
//!
//! - Inherited `[On Deletion]` (`ActiveAt::Inherited`, ST21-01 idiom): fires when the Digimon this
//!   card sits UNDER as a digivolution card is deleted (§4-3-3 / §15-3-4 "this card"); deleted as a
//!   battle-area TOP it does NOT fire.
//! - The recall is MANDATORY (no "you may") — when a candidate exists it returns 1; the single
//!   forced candidate still prompts (engine picks it).
//! - Candidate = a `CardType::Digimon` card (a Digi-Egg card — this card itself, by then in the
//!   trash — is NOT a "Digimon card") that is 「特徴に「鳥」/「獣」を含む」. The trash is read AFTER
//!   the deletion resolved, so the just-deleted stack is eligible if it matches.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_001::RETURN_PICK;

/// 「特徴に「鳥」/「獣」を含む」デジモンカード — Q3377: 「鳥」 covers 鳥型/ヒナ鳥型/巨鳥型/鳥竜型…,
/// 「獣」 covers 獣型/獣人型/海獣型/聖獣型/四聖獣…
fn qualifies(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt15_001::TRAIT_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::bt15_001::TRAIT_CONTAINS_2.matches(&d))
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(qualifies))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing); // nothing to return → the box does nothing (mandatory but empty)
    }
    let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
    let chosen = ctx.pick_from_cards_prompt(options, 1, 1, &RETURN_PICK)?;
    let indices: Vec<usize> = chosen
        .iter()
        .filter_map(|&j| matching.get(j).map(|(i, _)| *i))
        .collect();
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-001",
    name: "ピョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Return 1 Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in one of its traits from your trash to the hand.",
            "【消滅時】自分のトラッシュから、特徴に「鳥」/「獣」を含むデジモンカード1枚を手札に戻す。",
            "【消滅時】從我方廢卡區中，將1張含有「鳥」/「獸」特徵的數碼寶貝卡放回手牌。",
            "【消灭时】从我方的废弃区中，将1张特征中包含“鸟”/“兽”的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Digimon with [Avian] → eligible.
    static AVIAN_D: CardDef = CardDef {
        number: "T-AVI",
        name: "Avianmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    // A Digimon whose traits contain neither 「鳥」 nor 「獣」 → not a candidate.
    static AQUA_D: CardDef = CardDef {
        number: "T-AQUA",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    // A Digimon with no traits at all → never a candidate.
    static PLAIN_D: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 四聖獣 TAMER — right trait, wrong card type ("Digimon card").
    static SOV_T: CardDef = CardDef {
        number: "T-SOVT",
        name: "Sovtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &HOST, &ATTACKER, &AVIAN_D, &AQUA_D, &PLAIN_D, &SOV_T,
        ])
    }

    /// p1's 5000 attacker deletes p0's host carrying Yokomon as a digivolution card.
    fn deletion_game(trash: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-001", "T-HOST"], true));
        g.players[0].trash = trash
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        g
    }

    #[test]
    fn deletion_recalls_a_matching_trait_digimon() {
        // Of the trash: the 鳥型 Digimon qualifies; the 水棲型 one and the no-trait Digimon carry no
        // 「鳥」/「獣」, and the 四聖獣 Tamer is not a Digimon card. The deleted egg/host (球根型) are
        // likewise no candidates.
        let reg = registry();
        let g = deletion_game(&["T-AQUA", "T-AVI", "T-PLN", "T-SOVT"]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        // Mandatory pick (the single candidate still prompts), labeled.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(RETURN_PICK.text().clone())
        );
        r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AVI"),
            "[Avian] Digimon recalled"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-AQUA"),
            "no 「鳥」/「獣」 in its traits, stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLN"),
            "no-trait Digimon stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SOVT"),
            "Tamer stays (not a Digimon card)"
        );
    }

    #[test]
    fn no_candidate_asks_nothing() {
        // Trash holds only excluded / non-matching cards → no pick, attack resolves silently.
        let reg = registry();
        let g = deletion_game(&["T-AQUA", "T-PLN", "T-SOVT"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted"
        );
        assert!(c.players[0].hand.is_empty(), "nothing recalled");
    }

    #[test]
    fn does_not_fire_when_deleted_as_the_top_card() {
        // `ActiveAt::Inherited`: Yokomon deleted as a battle-area TOP (not a digivolution card)
        // does NOT fire the box even though a matching candidate sits in the trash.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["BT15-001"], true)); // the egg IS the top
        g.players[0].trash = vec!["T-AVI".into()];
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the egg-top was deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-AVI"),
            "no recall — inherited-only"
        );
        assert!(c.players[0].hand.is_empty());
    }
}
