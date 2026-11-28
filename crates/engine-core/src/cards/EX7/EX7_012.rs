//! EX7-012 Lavogaritamon（ラヴォガリータモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Rock Dragon].
//! Digivolve: colors red·black; cost 3; level 4.
//! Effect: 【登場時】DP6000以下の相手のデジモン1体を消滅させる。【進化時】DP6000以下の相手のデジモンがいないなら、メモリー+1。
//! Inherited: ≪Sアタック+1≫（このデジモンがチェックする枚数+1）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_012::DELETE_PICK;

/// `[On Play]`: delete 1 opponent Digimon with ≤6000 DP (mandatory; fizzles if no candidate).
fn on_play(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Delete { iid: target }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[When Digivolving]`: if the opponent has NO Digimon with ≤6000 DP, gain 1 memory.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let has_small = !ctx
        .all_digimons(Filter::opponent_digimon().max_dp(6000))
        .is_empty();
    if has_small {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-012",
    name: "ラヴォガリータモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    // §4-24 dual-colour Red/Black Lv.4 cost 3 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ROCK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【登場時】DP6000以下の相手のデジモン1体を消滅させる。",
                "【登場時】消滅對方1隻DP值6000以下的數碼寶貝。",
                "【登场时】消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If your opponent has no Digimon with 6000 DP or less, gain 1 memory.",
                "【進化時】DP6000以下の相手のデジモンがいないなら、メモリー+1。",
                "【進化時】若場上不存在對方DP值6000以下的數碼寶貝，記憶體+1。",
                "【进化时】若对方场上不存在DP不高于6000的数码宝贝，则内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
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
    ],
    // [Inherited] ＜Security A. +1＞ — role-scoped keyword grant (live only while buried under a host).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // A red Lv.4 host to digivolve Lavogaritamon onto (its printed Red Lv.4 line, cost 3).
    static RED4: CardDef = CardDef {
        number: "T-RED4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [On Play]: delete a ≤6000 DP opponent Digimon (the 12000 one is not a candidate).
    #[test]
    fn on_play_deletes_small_opponent() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = base_game();
        g.memory = 10; // above the play cost 7
        g.players[0].hand = vec!["EX7-012".into()];
        g.players[1].battle.push(inst(20, &["T-SMALL"])); // 3000 DP → deletable
        g.players[1].battle.push(inst(21, &["T-BIG"])); // 12000 DP → not a candidate
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20), "deleted");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the 12000 DP Digimon is untouched"
        );
        assert_eq!(c.players[1].trash, vec!["T-SMALL".to_string()]);
    }

    // [When Digivolving]: the opponent has NO ≤6000 DP Digimon → gain 1 memory.
    #[test]
    fn when_digivolving_gains_memory_when_no_small_opponent() {
        let reg = Registry::new(vec![&CARD, &BIG, &RED4, &SMALL]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-RED4"]));
        g.players[0].hand = vec!["EX7-012".into()];
        g.players[0].deck = vec!["T-SMALL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(21, &["T-BIG"])); // only a 12000 DP Digimon
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            10 - 3 + 1,
            "cost 3 paid, then +1 memory from the [When Digivolving]"
        );
    }

    // [When Digivolving]: the opponent HAS a ≤6000 DP Digimon → no memory gain.
    #[test]
    fn when_digivolving_no_memory_when_small_present() {
        let reg = Registry::new(vec![&CARD, &SMALL, &RED4]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-RED4"]));
        g.players[0].hand = vec!["EX7-012".into()];
        g.players[0].deck = vec!["T-SMALL".into()];
        g.players[1].battle.push(inst(20, &["T-SMALL"])); // 3000 DP present
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - 3, "no memory gain");
    }

    // Inherited ＜Security A. +1＞: live only while buried under a host.
    #[test]
    fn inherited_security_attack_when_buried() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-012", "T-HOST"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "the buried Lavogaritamon grants ＜Security A. +1＞ to its host"
        );
    }
}
