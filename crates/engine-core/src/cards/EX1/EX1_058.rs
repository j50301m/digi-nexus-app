//! EX1-058 Devimon（デビモン） — Digimon / Purple / Lv.4 / DP 6000 / play cost 5 / Champion / Virus /
//!   [Fallen Angel].
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [On Deletion] Return 1 purple level 4 or lower Digimon card from your trash to your hand.
//! Security: (none)
//! Q&A:
//!   Q3243: the inherited effect CAN return this card (Devimon) itself to hand (it is a purple Lv.4
//!          Digimon sitting in the trash after the deletion).
//!   Q3244: the return is MANDATORY — "you must return a card to your hand" (if an eligible card
//!          exists). Not a "you may".
//!
//! - inherited `[On Deletion]` (`ActiveAt::Inherited`, `When::OnDeletion` self-trigger): a MANDATORY
//!   (Q3244, no yes/no gate) single pick over the controller's TRASH filtered to
//!   `CardFilter::any().card_type(Digimon).color(Purple).max_level(4)` → `Op::MoveToHand { Trash }`.
//!   The just-deleted Devimon is itself in the trash and matches the filter, so it can be chosen
//!   (Q3243) — no self-exclusion. No eligible card ⇒ nothing (mandatory "if able"). BT5-072 pattern,
//!   here mandatory + `CardFilter`-driven (the filter has no run-side predicate, unlike BT5-072's
//!   "printed [On Deletion]" scan).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_058::RETURN_PICK;

fn on_deletion_return(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Q3244: MANDATORY — a forced 1-of pick over the eligible trash cards (no yes/no gate). Q3243:
    // Devimon itself qualifies (purple Lv.4 Digimon now in the trash) → no self-exclusion. Empty
    // candidate set ⇒ the pick offers nothing and the effect does nothing ("if able").
    let picked = ctx.pick_zone_cards_prompt(
        p,
        CardZone::Trash,
        CardFilter::any()
            .card_type(CardType::Digimon)
            .color(Color::Purple)
            .max_level(4),
        1,
        1,
        &RETURN_PICK,
    )?;
    let Some(&index) = picked.first() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![index],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-058",
    name: "デビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
            "[On Deletion] Return 1 purple level 4 or lower Digimon card from your trash to your hand.",
            "【消滅時】自分のトラッシュから、紫のLv.4以下のデジモンカード1枚を手札に戻す。",
            "【消滅時】從我方廢卡區中，將1張紫色Lv.4以下的數碼寶貝卡放回手牌。",
            "【消灭时】从我方的废弃区中，将1张等级不高于Lv.4的紫色数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_return(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Digimon Devimon is buried under (carries the inherited box). Suspended in the test so it
    // is attackable; DP 7000 so a 15000 attacker deletes it in battle.
    static HOST5: CardDef = CardDef {
        number: "T-HOST5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A big attacker that wins the battle and deletes the carrier.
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
    static PURPLE_LV4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PURPLE_LV5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE_LV4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [On Deletion]: the whole stack (HOST5 top, Devimon buried) is deleted in battle → the
    // inherited box fires and MANDATORILY returns 1 eligible purple Lv≤4 Digimon from trash to hand.
    #[test]
    fn on_deletion_returns_eligible_purple_lv4() {
        let reg = Registry::new(vec![
            &CARD,
            &HOST5,
            &PURPLE_LV4,
            &PURPLE_LV5,
            &BLUE_LV4,
            &BIG,
        ]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes p0's stack in battle
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        // HOST5 on top, Devimon (EX1-058) as its digivolution card; suspended ⇒ attackable.
        let mut carrier = inst(1, &["EX1-058", "T-HOST5"]);
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        // Trash: one eligible (purple Lv.4), plus ineligibles (purple Lv.5, blue Lv.4).
        g.players[0].trash = vec!["T-P5".into(), "T-B4".into(), "T-P4".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"])); // 15000 attacker
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier stack was deleted in battle"
        );
        // A purple Lv≤4 Digimon (T-P4 or Devimon itself, Q3243) was mandatorily returned to hand.
        assert!(
            c.players[0].hand.len() > hand_before,
            "a card was returned to hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| reg
                .get(x)
                .is_some_and(|d| d.card_type == CardType::Digimon
                    && d.colors.contains(&Color::Purple)
                    && d.is_level_at_most(4))),
            "the returned card is a purple Lv≤4 Digimon"
        );
    }
}
