//! ST15-02 Agumon（アグモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Reptile], Vaccine.
//! Digivolve: (printed cost area) Black Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve][Koromon]: Cost 0
//!         [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//! Inherited: [All Turns][Once Per Turn] When an attack target is switched, gain 1 memory.
//! Security: (none)
//!
//! - digivolve: TWO lines, and un-fused them — they had been written as one
//!   `DigivolveReq { colors: &[Black], level: Some(2), name: Some("コロモン") }`, which is wrong in
//!   both directions. (a) The printed cost area really does print "Black Lv.2: Cost 0"; ANDing the
//!   name onto it barred every other black Lv.2 source. (b) `[Koromon]` is a BARE bracket
//!   (§2-3-1-2 exact name, not the §2-3-1-3 contains field), and the SDC prints no colour or level
//!   half, so an off-colour [Koromon] satisfies it.
//! - effect[0] `[Start of Your Main Phase]` (A1 `When::StartOf(Phase::Main)`): if the opponent has
//!   a field Digimon, gain 1 memory. Turn-player-only (emitted by `advance_phase`).
//! - inherited `[All Turns][Once Per Turn]` `When::TargetSwitched` (A0 broadcast): gain 1 memory
//!   for the host's controller on any actual target switch.

use crate::cards::prelude::*;

fn start_of_main(ctx: &Ctx) -> RunResult {
    // §11-1: "if your opponent has a Digimon" — any opponent field Digimon (§4-3-1 incl. egg).
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST15-02",
    name: "アグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // The printed cost-area line: Black Lv.2, cost 0.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve][Koromon]: Cost 0 — a SEPARATE line, and a
        // BARE bracket (§2-3-1-2 exact name). It carries no colour or level half.
        DigivolveReq {
            cost: 0,
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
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
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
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

    static KOROMON: CardDef = CardDef {
        number: "ST15-01",
        name: "コロモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    /// A BLACK Lv.2 egg with another name — the PRINTED "Black Lv.2: Cost 0" line accepts it; only
    /// the [Koromon] line does not.
    static OTHEREGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Otheregg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    /// A BLUE Lv.2 egg named [Koromon] — off-colour, so ONLY the SDC (which carries no colour half)
    /// can accept it.
    static BLUE_KOROMON: CardDef = CardDef {
        number: "T-BKORO",
        name: "コロモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    /// A BLUE Lv.2 egg whose name merely CONTAINS [Koromon] — off-colour and not an exact
    /// [Koromon], so no line accepts it.
    static BLUE_KOROMONSTER: CardDef = CardDef {
        number: "T-BKM",
        name: "コロモンster",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A defender <Blocker> (to force a target switch) + a plain host top carrying Agumon inherited.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolves_from_koromon_for_cost_0_but_not_other_egg() {
        let reg = Registry::new(vec![&CARD, &KOROMON, &OTHEREGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST15-01"])); // a BLACK Koromon on the field
        g.players[0].battle.push(stack_of(2, &["T-EGG"])); // a BLACK non-Koromon Lv.2 egg
        g.players[0].hand = vec!["ST15-02".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // for the §8-1-3 draw
        // Both are legal: the Koromon through either line, the other egg through the PRINTED
        // "Black Lv.2: Cost 0" line, which the SDC does not narrow (un-fused the two).
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
        );
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 2,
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
        assert_eq!(e.committed().memory, 5, "cost 0 → memory unchanged");
        let inst = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(inst.stack_top().map(String::as_str), Some("ST15-02"));
    }

    /// The other half of un-fusing, which the tests above cannot see because every
    /// source in them is black. The SDC prints no colour and no level, so an OFF-COLOUR exact
    /// [Koromon] satisfies it — while an off-colour egg that merely CONTAINS "Koromon" in its name
    /// satisfies neither line (§2-3-1-2: a bare bracket is the exact-name read).
    #[test]
    fn off_colour_exact_koromon_passes_the_sdc_but_a_mere_name_match_does_not() {
        let reg = Registry::new(vec![&CARD, &BLUE_KOROMON, &BLUE_KOROMONSTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BKORO"])); // BLUE Lv.2 named [Koromon]
        g.players[0].battle.push(stack_of(2, &["T-BKM"])); // BLUE Lv.2 named [Koromonster]
        g.players[0].hand = vec!["ST15-02".into()];
        g.players[0].deck = vec!["T-BKORO".into()]; // for the §8-1-3 draw
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "the SDC carries no colour half, so an off-colour exact [Koromon] satisfies it"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[Koromon] is a BARE bracket: [Koromonster] merely CONTAINS the name, and the printed \
             Black Lv.2 line does not reach a blue egg either"
        );
    }

    #[test]
    fn start_of_main_gains_memory_when_opponent_has_a_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST15-02"]));
        g.players[1].battle.push(stack_of(2, &["T-OPP"])); // opponent has a Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().phase, Phase::Main);
        assert_eq!(
            e.committed().memory,
            1,
            "[Start of Your Main Phase] gained 1 memory"
        );
    }

    #[test]
    fn start_of_main_no_gain_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST15-02"]));
        // opponent has NO field Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            0,
            "no opponent Digimon ⇒ no memory gain"
        );
    }

    #[test]
    fn inherited_target_switch_gains_1_memory_for_the_host_controller() {
        // p0 attacks p1's player; p1 blocks → the attack target switches → Agumon's inherited
        // [All Turns][Once Per Turn] "when an attack target is switched, gain 1 memory" fires for
        // the controller (p0) of the host carrying Agumon as a digivolution (inherited) card.
        let reg = Registry::new(vec![&CARD, &BLOCKER, &HOST, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2; // p0-signed: +2
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // attacker
        // stack tail = top: Agumon sits UNDER T-HOST → its inherited (under-top) box is live.
        g.players[0]
            .battle
            .push(stack_of(3, &["ST15-02", "T-HOST"])); // host w/ Agumon inherited
        g.players[1].battle.push(stack_of(2, &["T-BLK"])); // <Blocker> (unsuspended)
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // p1 declares the block with the Blocker (iid 2) → the attack target switches.
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().memory,
            before + 1,
            "host's controller gained 1 memory on the target switch"
        );
    }
}
