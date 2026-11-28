//! EX1-041 Dinobeemon（ディノビーモン） — Digimon / Green / Lv.5 / DP 7000 / play 8 / Ultimate / Free / [Mutant].
//!   Digivolve: Green/Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] If a Digimon card with [Free] in its traits is in this Digimon's
//!         digivolution cards, suspend 1 of your opponent's Digimon with 5000 DP or less.
//! Inherited: [Your Turn] When one of your Digimon with [Imperialdramon] in its name deletes an
//!            opponent's Digimon in battle and survives, gain 1 memory.
//! Security: (none)
//!
//! - digivolve: the printed "Green/Blue Lv.4 cost 3" cost-area line = TWO single-colour OR lines
//!   (§8-1-2-1: a Green Lv.4 OR a Blue Lv.4 source, each cost 3).
//!
//! References: §14, §4.

use crate::card_query::catalog::ex1_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_041::SUSPEND_PICK;

/// A Digimon card counting as [Free] in its traits — [Free] is an ATTRIBUTE (SCOPE §4), so match
/// the attribute OR an effective "Free" trait.
fn is_free_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex1_041::TRAIT_EXACT_1.matches(&d))
}

/// Whether THIS Digimon has a [Free] Digimon among its digivolution cards (the under-cards).
fn has_free_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| is_free_digimon(d))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_free_in_digivolution(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    // Mandatory suspend of 1 opponent Digimon with effective DP ≤ 5000.
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(5000),
        false,
        &SUSPEND_PICK,
    )? {
        Some(t) => Ok(Outcome::Sequence(vec![Op::Suspend { iid: t }])),
        None => Ok(Outcome::Nothing),
    }
}

fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    // [Your Turn] only.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::WonBattle { winner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "one of YOUR Digimon with [Imperialdramon] in its name" — the NEW-9 sweep already scopes the
    // event to the winner controller's own board, so gate only on the winner's effective name.
    if !ctx.matches_name(winner, &query::NAME_CONTAINS_1) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-041",
    name: "ディノビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Printed Green/Blue Lv.4 cost 3 = two single-colour OR lines (§8-1-2-1).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If a Digimon card with [Free] in its traits is in this Digimon's digivolution cards, suspend 1 of your opponent's Digimon with 5000 DP or less.",
                "【進化時】このデジモンの進化元に、特徴に「フリー」を持つデジモンカードがあるとき、DP5000以下の相手のデジモン1体をレストさせる。",
                "【進化時】此數碼寶貝的進化元中，有擁有「自由種」特徵的數碼寶貝卡時，使對方1隻DP值5000以下的數碼寶貝休息。",
                "【进化时】当此数码宝贝进化源中存在拥有“自由”特征的数码宝贝卡牌时，将对方1只DP不高于5000的数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon with [Imperialdramon] in its name deletes an opponent's Digimon in battle and survives, gain 1 memory.",
                "【自分のターン】名称に「インペリアルドラモン」を含む自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、メモリーを+1する。",
                "【我方回合】我方名稱包含「帝皇龍甲獸」的數碼寶貝在對戰中只消滅對方的數碼寶貝時，記憶體+1。",
                "【我方的回合】当我方名称中包含“帝皇龙甲兽”的数码宝贝通过战斗仅有对方的数码宝贝被消灭时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAllyWinsBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Green Lv.4 [Free]-attribute base the source digivolves from (also satisfies the dvc gate).
    static FREE4: CardDef = CardDef {
        number: "T-FREE4",
        name: "Free4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Green Lv.4 non-[Free] base — the dvc gate is NOT met.
    static VAC4: CardDef = CardDef {
        number: "T-VAC4",
        name: "Vac4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An [Imperialdramon]-named Digimon for the inherited test.
    static IMP: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with a [Free] digivolution card → suspend a ≤5000 opponent.
    #[test]
    fn digivolving_with_free_dvc_suspends_small_opponent() {
        let reg = Registry::new(vec![&CARD, &FREE4, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FREE4"])); // Green Lv.4 [Free] source
        g.players[0].hand = vec!["EX1-041".into()];
        g.players[0].deck = vec!["T-FREE4".into(), "T-FREE4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-SML"])); // 5000 → suspendable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert!(opp.suspended, "the ≤5000 opponent was suspended");
    }

    // [When Digivolving] without a [Free] digivolution card → no suspend offered.
    #[test]
    fn digivolving_without_free_dvc_does_nothing() {
        let reg = Registry::new(vec![&CARD, &VAC4, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VAC4"])); // non-[Free] base
        g.players[0].hand = vec!["EX1-041".into()];
        g.players[0].deck = vec!["T-VAC4".into(), "T-VAC4".into()];
        g.players[1].battle.push(inst(10, &["T-SML"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert!(
            !opp.suspended,
            "no [Free] dvc → the opponent is not suspended"
        );
    }

    // Inherited [Your Turn]: an [Imperialdramon]-named ally winning a battle gains 1 memory.
    #[test]
    fn inherited_imperialdramon_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &IMP, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // p0: attacker = Imperialdramon over Dinobeemon (its inherited box is live).
        let mut atk = inst(1, &["EX1-041", "T-IMP"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        let mut def = inst(5, &["T-WEAK"]);
        def.suspended = true;
        g.players[1].battle.push(def);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 5),
            "weak defender deleted in battle"
        );
        assert_eq!(c.memory, 1, "p0 gained 1 memory from the inherited box");
    }
}
