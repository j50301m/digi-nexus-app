//! ST21-01 Tsunomon（ツノモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser][ADVENTURE], rarity C.
//! Effect: (none)
//! Inherited: [On Deletion] You may return 1 Digimon card with the [ADVENTURE] trait from your
//!            trash to the hand.
//! Security: (none)
//! JA inherited: 【消滅時】自分のトラッシュから、特徴に「アドベンチャー」を持つデジモンカード1枚を
//!               手札に戻せる。
//!
//! - Inherited `[On Deletion]` (ST6-01 Pagumon idiom): fires when the Digimon this card sits
//!   UNDER as a digivolution card is deleted (§4-3-3 / §15-3-4 "this card") — `ActiveAt::
//!   Inherited`, so the same card deleted as a battle-area TOP does NOT fire it.
//! - "You may return 1 …" (JA 戻せる): a single optional pick → labeled yes/no gate first, then
//!   the mandatory labeled pick (ST17-09 / ST6-04 pattern); no candidate ⇒ the whole box skips
//!   silently.
//! - "Digimon card with the [ADVENTURE] trait": `CardType::Digimon` (a Digi-Egg card — this card
//!   itself, by then in the trash — is NOT a Digimon card) + the §A7 rule-trait view
//!   (`common::adventure`). The trash is read AFTER the deletion resolved, so the just-deleted
//!   stack (host included) is itself eligible when it matches.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_01::RETURN_GATE;
use crate::decision::prompt::catalog::st21_01::RETURN_PICK;

// Inherited [On Deletion] You may return 1 [ADVENTURE] Digimon card from your trash to the hand.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && adventure(&d, &crate::card_query::catalog::st21_01::TRAIT_EXACT_1)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "you may" gate: ask before the mandatory pick (ST17-09 pattern).
    ctx.activate_selection(&RETURN_GATE, |ctx| {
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
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "ST21-01",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::ADVENTURE],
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
            "[On Deletion] You may return 1 Digimon card with the [ADVENTURE] trait from your trash to the hand.",
            "【消滅時】自分のトラッシュから、特徴に「アドベンチャー」を持つデジモンカード1枚を手札に戻せる。",
            "【消滅時】從我方廢卡區中，可將1張擁有「大冒險」特徵的數碼寶貝卡放回手牌。",
            "【消灭时】可以从我方的废弃区中，将1张拥有“大冒险”特征的数码宝贝卡牌放回到手牌中。",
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
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An [ADVENTURE] Digimon card — the recall candidate.
    static ADV_D: CardDef = CardDef {
        number: "T-ADVD",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A Digimon WITHOUT the trait — never a candidate.
    static PLAIN_D: CardDef = CardDef {
        number: "T-PLND",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [ADVENTURE] TAMER — right trait, wrong card type ("Digimon card").
    static ADV_T: CardDef = CardDef {
        number: "T-ADVT",
        name: "Advtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HOST, &ATTACKER, &ADV_D, &PLAIN_D, &ADV_T])
    }

    /// p1's 5000 attacker deletes p0's host carrying Tsunomon as a digivolution card.
    fn deletion_game(trash: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST21-01", "T-HOST"], true));
        g.players[0].trash = trash
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        g
    }

    #[test]
    fn deletion_recalls_an_adventure_digimon_from_trash() {
        // Candidates filter BOTH axes: the [ADVENTURE] Digimon qualifies; a plain Digimon
        // (no trait) and an [ADVENTURE] Tamer (not a "Digimon card") do not. The deleted
        // ST21-01 itself (a Digi-Egg card, by then in the trash) is also no candidate.
        let reg = registry();
        let g = deletion_game(&["T-PLND", "T-ADVD", "T-ADVT"]);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        // Gate first (labeled), then the mandatory pick (labeled) — order.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(RETURN_GATE.text().clone())
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(RETURN_PICK.text().clone())
        );
        // Options = [T-ADVD] only (forced single candidate still prompts).
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ADVD"),
            "recalled to hand"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-ADVD"));
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLND"),
            "no-trait Digimon stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ADVT"),
            "Tamer stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "ST21-01"),
            "the egg went to trash"
        );
    }

    #[test]
    fn deletion_recall_may_decline() {
        let reg = registry();
        let g = deletion_game(&["T-ADVD"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ADVD"),
            "stayed in trash"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-ADVD"));
    }

    #[test]
    fn no_candidates_asks_nothing() {
        // Trash holds only non-candidates; post-deletion it also gains ST21-01 + the host
        // (a no-trait Digimon) — still no candidate ⇒ no gate, no pick, attack just resolves.
        let reg = registry();
        let g = deletion_game(&["T-PLND"]);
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
        // `ActiveAt::Inherited`: Tsunomon deleted as a battle-area TOP card (not a
        // digivolution card) does NOT fire the box — a candidate sits in the trash and no
        // gate is asked.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["ST21-01"], true)); // the egg IS the top
        g.players[0].trash = vec!["T-ADVD".into()];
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
            "the egg-top instance was deleted (the trigger had its chance)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ADVD"),
            "no recall — the box is inherited-only"
        );
        assert!(c.players[0].hand.is_empty());
    }
}
