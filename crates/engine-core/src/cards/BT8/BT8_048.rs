//! BT8-048 Shurimon（シュリモン） — Green/Red Digimon, Lv.4, DP 4000, play cost 4, Armor Form, [Mutant], Free.
//! Digivolve: Green Lv.3: Cost 3 / [Digivolve] 2 from [Hawkmon].
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from [Hawkmon]
//!         ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!         Digimon to prevent that deletion.)
//!         [When Digivolving] 1 of your opponent's Digimon with ＜Blocker＞ can't attack or block
//!         until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! - properties: ＜Armor Purge＞ (§16-19, A2 — would-be-deleted, trash the top card to survive).
//!
//! References: Q1733.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_048::RESTRICT_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon with ＜Blocker＞" — must currently carry the keyword.
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().has_keyword(Property::Blocker),
        false,
        &RESTRICT_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no ＜Blocker＞ Digimon → nothing
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Attack,
            duration: duration.clone(),
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::Block,
            duration,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-048",
    name: "シュリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed generic line (authoritative `digivolve_requirements`): Green Lv.3 cost 3.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [Hawkmon] (name-line, colour-agnostic).
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ホークモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] 1 of your opponent's Digimon with ＜Blocker＞ can't attack or block until the end of your opponent's next turn.",
            "【進化時】次の相手のターン終了時まで、≪ブロッカー≫を持つ相手のデジモン1体はアタックとブロックができない。",
            "【進化時】在下一個對方回合結束前，對方1隻持有《格擋》的數碼寶貝無法攻擊和格擋。",
            "【进化时】直到下个对方的回合结束时为止，对方1只拥有《阻挡者》效果的数码宝贝无法进行攻击和阻挡。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HAWKMON: CardDef = CardDef {
        number: "T-HAWK",
        name: "ホークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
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

    // [Special Digivolution Condition]: digivolves from a [Hawkmon] for 2 (name line, colour-agnostic).
    #[test]
    fn armor_digivolves_from_hawkmon_for_two() {
        let reg = Registry::new(vec![&CARD, &HAWKMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-HAWK"]));
        g.players[0].hand = vec!["BT8-048".into()];
        g.players[0].deck = vec!["T-HAWK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // A Red Hawkmon source matches ONLY the [Hawkmon] name-line (the generic line needs
                // Green), so no mode prompt is expected — but resolve one defensively to the name-line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])), // no ＜Blocker＞ opponent → WhenDigivolving picks nothing
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT8-048")
        );
        assert_eq!(c.memory, 3, "[Digivolve] 2 from [Hawkmon] (5 − 2)");
    }

    // [When Digivolving]: a ＜Blocker＞ opponent is restricted from attacking AND blocking until the
    // end of the opponent's next turn (one-time buff). A non-Blocker opponent is NOT a candidate.
    #[test]
    fn restricts_blocker_opponent() {
        let reg = Registry::new(vec![&CARD, &HAWKMON, &BLOCKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-HAWK"]));
        g.players[0].hand = vec!["BT8-048".into()];
        g.players[0].deck = vec!["T-HAWK".into()];
        g.players[1].battle.push(inst(10, &["T-BLK"])); // ＜Blocker＞ → candidate
        g.players[1].battle.push(inst(11, &["T-PLN"])); // no ＜Blocker＞ → NOT a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "the ＜Blocker＞ opponent is a candidate"
                    );
                    assert!(
                        !options.contains(&11),
                        "the non-Blocker opponent is NOT a candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let mods = crate::collect_modifiers(e.committed(), &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can't block"
        );
    }

    // Q1733: the restriction is a one-time buff that PERSISTS even if the target later loses
    // ＜Blocker＞. Here the target is digivolved-over to a non-Blocker top after being restricted —
    // it must still carry both Restrict modifiers.
    #[test]
    fn restriction_persists_after_losing_blocker() {
        let reg = Registry::new(vec![&CARD, &HAWKMON, &BLOCKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-HAWK"]));
        g.players[0].hand = vec!["BT8-048".into()];
        g.players[0].deck = vec!["T-HAWK".into()];
        g.players[1].battle.push(inst(10, &["T-BLK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // Simulate the target LOSING ＜Blocker＞: replace its top card with a non-Blocker Digimon
        // (e.g. digivolved over / replaced). The restriction buff lives on the instance, not the card.
        let mut c = e.committed().clone();
        if let Some(i) = c.players[1].battle.iter_mut().find(|i| i.iid == 10) {
            *i.stack_mut() = vec!["T-PLN".into()]; // no ＜Blocker＞ now
        }
        assert!(
            !crate::has_keyword(&c, &reg, 10, Property::Blocker),
            "no longer a Blocker"
        );
        let mods = crate::collect_modifiers(&c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack))
                && mods.contains(&Modifier::Restrict(Restriction::Block)),
            "Q1733: the restriction persists after losing ＜Blocker＞"
        );
    }
}
