//! BT8-010 Aquilamon（アクィラモン） — digimon / red / Lv.4 / DP 4000 / play 4 / Champion / Free / [Giant Bird].
//! Digivolve: colors red·yellow; cost 2; level 3.
//! Effect: 手札のこのカードを登場させるとき、黄の自分のデジモンがいるなら、支払う登場コスト-1。
//! Inherited: 【アタック時】黄の自分のデジモンがいるとき、DP5000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

fn has_yellow_digimon_persistent(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_digimon() && d.has_color(Color::Yellow))
    })
}

// §7-1-3: -1 play cost while the controller has a yellow Digimon in play (Q1700: capped at 1).
fn yellow_play_discount(ctx: &PersistentCtx) -> i32 {
    if has_yellow_digimon_persistent(ctx) {
        1
    } else {
        0
    }
}

use crate::decision::prompt::catalog::bt8_010::DELETE_PROMPT;

fn inherited_when_attacking_delete(ctx: &Ctx) -> RunResult {
    // "If you have a yellow Digimon in play" — read the controller's board (effective colours, A2).
    if ctx
        .all_digimons(Filter::your_digimon().color(Color::Yellow))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-010",
    name: "アクィラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    play_cost_mods: &[PlayCostMod {
        reduction: yellow_play_discount,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have a yellow Digimon in play, delete 1 of your opponent's Digimon with 5000 DP or less.",
            "【アタック時】黄の自分のデジモンがいるとき、DP5000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】場上存在我方黃色數碼寶貝時，消滅對方1隻DP值5000以下的數碼寶貝。",
            "【攻击时】当我方的场上存在黄色数码宝贝时，消灭对方1只DP不高于5000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking_delete(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier top that buries Aquilamon (its [When Attacking] fires for the carrier).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE5000: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // ≤ 5000 → deletable
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE6000: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000), // > 5000 → not a target
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // play-cost reduction: -1 with a yellow Digimon, full cost without (memory delta).
    fn memory_after_play(yellow_count: usize) -> i32 {
        let reg = Registry::new(vec![&CARD, &YELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        for k in 0..yellow_count {
            g.players[0].battle.push(inst(20 + k as u32, &["T-YEL"]));
        }
        g.players[0].hand = vec!["BT8-010".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        e.committed().memory
    }

    #[test]
    fn play_cost_reduced_by_1_with_a_yellow() {
        assert_eq!(memory_after_play(1), 7, "cost 4 → 3, 10 - 3 = 7");
    }

    #[test]
    fn full_cost_without_a_yellow() {
        assert_eq!(memory_after_play(0), 6, "cost 4, 10 - 4 = 6");
    }

    // Q1700: even TWO yellow Digimon reduce the cost by at most 1 (not 2).
    #[test]
    fn two_yellows_still_reduce_by_only_one() {
        assert_eq!(
            memory_after_play(2),
            7,
            "Q1700: capped at -1 with 2 yellows"
        );
    }

    // Regression: "a yellow Digimon in play" (the play-cost discount's gate) is the
    // Digimon's CURRENT colour. A printed-red Digimon an effect made yellow (§2-2 gained colour,
    // Q1728) IS yellow — the −1 applies. (The printed read answered "red" and charged full cost.)
    #[test]
    fn play_cost_reduced_by_a_digimon_that_is_yellow_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        let mut ally = inst(20, &["T-CAR"]); // printed RED
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        g.players[0].hand = vec!["BT8-010".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().memory,
            7,
            "the ally is yellow NOW ⇒ cost 4 → 3, 10 − 3 = 7"
        );
    }

    // inherited [When Attacking]: with a yellow in play, the carrier deletes a ≤5000 foe.
    #[test]
    fn inherited_deletes_with_a_yellow() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &YELLOW, &FOE5000, &FOE6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-010", "T-CAR"])); // carrier over Aquilamon
        g.players[0].battle.push(inst(2, &["T-YEL"])); // the yellow Digimon
        g.players[1].battle.push(inst(10, &["T-F5"])); // 5000 → deletable
        g.players[1].battle.push(inst(11, &["T-F6"])); // 6000 → not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                    assert_eq!(options, vec![10], "only the ≤5000 foe is a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 5000 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6000 foe survived"
        );
    }

    // inherited [When Attacking] WITHOUT a yellow in play → no delete.
    #[test]
    fn inherited_does_nothing_without_a_yellow() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-010", "T-CAR"]));
        g.players[1].battle.push(inst(10, &["T-F5"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle, "no yellow → no delete pick");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the foe survived"
        );
    }
}
