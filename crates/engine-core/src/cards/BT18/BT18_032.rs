//! BT18-032 Luxmon（ルクスモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / digivolve Yellow 0 from Lv.2 /
//!   Rookie / Vaccine / [Angel].
//! [Effect] [Your Turn] [Once Per Turn] When any of your other Digimon with the [Angel], [Archangel]
//!   or [Three Great Angels] trait are played, gain 1 memory.
//! [Inherited] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! References: §15-14-1, §15-8-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_032::DEBUFF_PICK;

/// "[Angel], [Archangel] or [Three Great Angels] trait" on the played card's top.
fn angel_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt18_032::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_032::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt18_032::TRAIT_EXACT_3.matches(&d)
}

fn your_turn_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "your … Digimon"
        }
        // "one of your OTHER Digimon" — not this carrier.
        if *iid == me {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| angel_trait(&d)) {
            return false;
        }
        true
    })
}

fn your_turn_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT18-032",
    name: "ルクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your other Digimon with the [Angel], [Archangel] or [Three Great Angels] trait are played, gain 1 memory.",
                "【自分のターン】[ターンに1回]特徴に「天使型」/「大天使型」/「三大天使」を持つ他の自分のデジモンが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方其他擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方其它拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝登场时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(your_turn_played_trigger)),
                run: |ctx| your_turn_played(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL_D: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host on top of Luxmon → Luxmon's INHERITED [When Attacking] box is live. 5000 DP so it cleanly
    // beats the 6000 opponent once that opponent is debuffed to 4000.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6000: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn][OPT]: playing another [Archangel]-trait Digimon gains 1 memory.
    #[test]
    fn playing_angel_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ANGEL_D, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-032"])); // Luxmon on top → [Your Turn] box live
        g.players[0].hand = vec!["T-ANG".into()]; // play cost 3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        // 5 - 3 (play) + 1 (gain) = 3.
        assert_eq!(
            e.committed().memory,
            3,
            "gained 1 memory off the [Archangel] play"
        );
    }

    // [Your Turn][OPT] negative: a non-Angel Digimon play gains nothing.
    #[test]
    fn non_angel_play_no_gain() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-032"]));
        g.players[0].hand = vec!["T-PLN".into()]; // play cost 3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 2, "no gain: 5 - 3 = 2");
    }

    // Inherited [When Attacking]: opp Digimon gets -2000 DP for the turn (6000 → 4000).
    #[test]
    fn inherited_debuffs_opponent_2000() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-032", "T-HOST"])); // Luxmon buried → inherited live
        let mut opp = inst(10, &["T-O6"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The 6000 opp was debuffed to 4000 → loses to the 5000-DP host attacker, which survives.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the -2000'd opp lost the battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 5000-DP attacker survives"
        );
    }
}
