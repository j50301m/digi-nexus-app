//! ST15-08 Greymon（グレイモン） — Black Digimon, Lv.4, DP 5000, play cost 6, Champion, [Dinosaur], Vaccine.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon] in name: Cost 2
//!         [Security] You may play 1 [Agumon] or 1 Tamer card with [Tai Kamiya] in its name from
//!           your hand or trash without paying the cost.
//!         ＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)
//! Inherited: [All Turns][Once Per Turn] When an attack target is switched, gain 1 memory.
//! Security: (the `[Security]` box above)
//!
//! - digivolve: separate black Lv.3 and colourless Lv.3 w/[Agumon] in name conditions,
//!   both cost 2. If both apply, the player chooses which condition to use.
//! - effect[0] ＜Blocker＞ printed icon (`Property::Blocker`).
//! - effect[1] `[Security]`: optionally play 1 [Agumon] OR a [Tai Kamiya] Tamer from hand/trash for
//!   free (`common::play_one_card_from_zones` over the mixed Digimon/Tamer predicate).
//! - inherited `[All Turns][Once Per Turn]` `When::TargetSwitched` (A0 broadcast): gain 1 memory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st15_08::PLAY_GATE;

fn security_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |argument_0| {
            agumon_or_tai_tamer(
                &argument_0,
                &crate::card_query::catalog::st15_08::NAME_EXACT_1,
                &crate::card_query::catalog::st15_08::NAME_CONTAINS_1,
            )
        },
        &PLAY_GATE,
    )
}

fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST15-08",
    name: "グレイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            // The printed cost-area line "Black 2 from Lv.3" carries NO name
            // requirement; folding [Agumon] into it deleted "any black Lv.3" entirely.
            colors: &[Color::Black],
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
            // The printed [Special Digivolution Condition] names NO colour, so this line
            // must not inherit the cost-area line's one.
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: Some("アグモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn]When an attack target is switched, gain 1 memory.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、メモリー+1。",
                "【雙方回合】［每回合1次］攻擊對象變更時，記憶體+1。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Agumon] or 1 Tamer card with [Tai Kamiya] in its name from your hand or trash without paying the cost.＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)",
                "【セキュリティ】自分の手札かトラッシュから、「アグモン」か名称に「八神太一」を含むテイマーカード1枚をコストを支払わずに登場できる。≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）",
                "【安全區】從我方的手牌或廢卡區中，1張「亞古獸」或名稱包含「八神太一」的馴獸師卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“亚古兽”或名称中包含“八神太一”的驯兽师卡牌。\n《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_target_switched(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "ST15-02",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "ST15-14",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// A Lv.3 that is neither black nor named [Agumon] — the only shape BOTH printed
    /// lines refuse. `OTHER3` (black, unnamed) satisfies the cost-area line and is legal.
    static OFFCOLOUR3: CardDef = CardDef {
        number: "T-OFF3",
        name: "オフモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER3: CardDef = CardDef {
        number: "T-OTH3",
        name: "Other3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolves_from_a_black_lv3_or_any_agumon_named_lv3() {
        // TWO printed lines — "Black 2 from Lv.3" (no name) and the
        // [Special Digivolution Condition] "Lv.3 w/[Agumon] in name: Cost 2" (no colour).
        // This test used to assert the black-but-unnamed source was ILLEGAL, which encoded the
        // folded single line and refused a digivolution the card face allows.
        let reg = Registry::new(vec![&CARD, &AGUMON, &OTHER3, &OFFCOLOUR3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST15-02"])); // Agumon (name matches)
        g.players[0].battle.push(stack_of(2, &["T-OTH3"])); // black Lv.3, not named Agumon
        g.players[0].battle.push(stack_of(3, &["T-OFF3"])); // purple Lv.3, not named Agumon
        g.players[0].hand = vec!["ST15-08".into()];
        g.players[0].deck = vec!["T-OTH3".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
        );
        // The printed cost-area line accepts any black Lv.3.
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 2,
                })
        );
        // Neither line accepts a purple Lv.3 that is not named [Agumon].
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 3,
                })
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. } if labels.len() == 2));
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "cost 2 paid (5 → 3)");
    }

    #[test]
    fn blocker_is_a_printed_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST15-08"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // Box coverage: effect[1], the inherited `[All Turns][OPT]When::TargetSwitched` —
    // a ＜Blocker＞ block on the opponent's turn switches the attack target, and the buried Greymon
    // hands its controller 1 memory.
    #[test]
    fn inherited_target_switched_gains_memory_on_block() {
        static BLOCKER_TOP: CardDef = CardDef {
            number: "T-BLKTOP",
            name: "Blocktopmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER, &OTHER3, &BLOCKER_TOP]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST15-08", "T-BLKTOP"])); // Greymon buried
        g.players[0].security = vec!["T-OTH3".into(), "T-OTH3".into()];
        g.players[1].battle.push(stack_of(10, &["T-ATK"]));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![1])], // §12-1-1: block with the carrier
        );
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            before + 1,
            "the inherited [All Turns] box gained 1 memory when the target was switched"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the block kept the attack off the security stack"
        );
    }

    #[test]
    fn security_plays_an_agumon_from_hand_for_free() {
        // p0 attacks p1; p1's security = Greymon → its [Security] offers playing an Agumon free.
        let reg = Registry::new(vec![&CARD, &AGUMON, &TAI, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ATK"]));
        g.players[1].security = vec!["ST15-08".into()];
        g.players[1].hand = vec!["ST15-02".into(), "ST15-14".into()]; // Agumon + Tai Kamiya
        g.next_iid = 50;
        let mut e = Engine::new(g, &reg);
        // Attack the player → security check reveals Greymon → [Security] offers the free play.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Gate: "play 1 [Agumon] or [Tai Kamiya] for free?" → yes.
        // The [Security] play offers BOTH the Agumon (Digimon) and Tai Kamiya (Tamer); pick Agumon.
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![]));
        }
        let c = e.committed();
        // Agumon entered p1's battle area for free (memory unchanged on p1's account).
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST15-02".to_string()])
        );
        assert!(!c.players[1].hand.iter().any(|x| x == "ST15-02"));
    }

    // box #2 inherited [All Turns][OPT] (real drive): Greymon sits UNDER the attacking top; the
    // opponent blocks, the attack target switches, and the carrier's owner gains 1 memory.
    #[test]
    fn inherited_target_switch_gains_one_memory() {
        // A ＜Blocker＞ for the opponent, so blocking switches the attack target.
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(5),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 50;
        // Greymon is the DIGIVOLUTION card; T-ATK is the active top (the attacker).
        let mut host = stack_of(1, &["ST15-08", "T-ATK"]);
        host.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(host);
        g.players[1].battle.push(stack_of(2, &["T-BLK"]));
        g.players[1].security = vec!["T-BLK".into(), "T-BLK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // block
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the blocked attack never reached the opponent's security"
        );
        assert_eq!(
            c.memory, 2,
            "the inherited box gained 1 memory on the target switch"
        );
    }
}
