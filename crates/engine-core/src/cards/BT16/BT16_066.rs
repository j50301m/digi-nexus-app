//! BT16-066 Syakomon (X Antibody)（シャコモンX抗体） — Digimon / Purple·Blue / Lv.3 / DP 2000 / play 3 / Rookie / Virus /
//!   [Crustacean]/[X Antibody].
//! Digivolve: Purple/Blue Lv.2: Cost 1.
//! Special Digivolution Condition: [Digivolve] [Syakomon]: Cost 0.
//! Effect: [Start of Your Main Phase] [When Digivolving] Your opponent may trash 1 Digimon card in
//!           their hand. If they didn't, gain 1 memory.
//! Inherited: [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! Security: (none)
//! Q&A: Q2656 — the OPPONENT chooses BOTH whether a card is trashed and which card.
//!
//! - "(X Antibody)" is PART OF the printed name, NOT a §2-3-1-4 suffix — that clause covers `ACE`
//!   only, and the JA face prints one unbracketed name 「シャコモンX抗体」. So NO `also_named`.
//! - special digivolve line `[Digivolve] [Syakomon]: Cost 0` → `DigivolveReq{name_exact: Some("シャコモン")}`
//!   (bare-bracket §2-3-1-2 EXACT name line, cost 0) — it wants the plain [Syakomon]; this card does
//!   NOT satisfy its own line (only a §2-3-1-3 "in its name" read would, which is exactly the split).
//! - effect[0]/[1] same body on both timings (`[Start of Your Main Phase]` + `[When Digivolving]`): the
//!   OPPONENT decides whether to trash 1 DIGIMON card from THEIR hand (chooser = opponent, Q2656). If
//!   they DON'T trash a Digimon (declined / picked a non-Digimon / no Digimon in hand), the CONTROLLER
//!   gains 1 memory. The BT15-074 Gesomon idiom (the opponent picks any hand index; we only count it as
//!   "trashed a Digimon" when the chosen card actually is one — `pick_cards_for` has no type filter).
//! - inherited `[When Attacking][OPT]`: ＜Draw 1＞ then trash 1 card in your hand — the shared
//!   `common::draw_one_then_trash_one` helper (which already carries its own PromptText).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_066::OPP_TRASH;

fn opponent_trash_or_gain(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    let chosen = ctx.optional_hand_trash_pick(opp, &[CardType::Digimon], &OPP_TRASH)?;
    if let Some(idx) = chosen {
        Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: opp,
                indices: vec![idx],
            }],
            move |_ctx, applied| {
                Ok(if applied.count(0) == 0 {
                    Outcome::Sequence(vec![Op::GainMemory {
                        player: me,
                        delta: 1,
                    }])
                } else {
                    Outcome::Nothing
                })
            },
        ))
    } else {
        // "If they didn't, gain 1 memory." (the controller benefits)
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: me,
            delta: 1,
        }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT16-066",
    name: "シャコモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Syakomon]: Cost 0 (bare-bracket §2-3-1-2 name
        // line — `name_exact`, alias-aware via `name_is`).
        DigivolveReq {
            cost: 0,
            name_exact: Some("シャコモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CRUSTACEAN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターンに1回]≪1ドロー≫し、自分の手札を1枚破棄する。",
                "【攻擊時】［每回合1次］《1抽》，並廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [When Digivolving]",
                "【自分のメインフェイズ開始時】【進化時】",
                "【我方主要階段開始時】【進化時】",
                "【我方的主要阶段开始时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [When Digivolving] Your opponent may trash 1 Digimon card in their hand. If they didn't, gain 1 memory.",
                "【自分のメインフェイズ開始時】【進化時】相手は相手の手札のデジモンカード1枚を破棄できる。破棄しなかったなら、メモリー+1。",
                "【我方主要階段開始時】【進化時】對方可以廢除對方手牌中1張數碼寶貝卡。若沒有廢除，則記憶體+1。",
                "【我方的主要阶段开始时】【进化时】对方可以丢弃其手牌中的1张数码宝贝卡牌。若对方没有丢弃，则内存值+1。",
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
                run: |ctx| opponent_trash_or_gain(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| opponent_trash_or_gain(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_DIGI: CardDef = CardDef {
        number: "T-OD",
        name: "OppDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_OPTION: CardDef = CardDef {
        number: "T-OO",
        name: "OppOption",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CHAMP: CardDef = CardDef {
        number: "T-CH",
        name: "Champmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: opponent trashes a Digimon → controller gains NO memory. (Triggered
    // via Breeding→Main `AdvancePhase` so no digivolve cost muddies the memory assertion; the
    // [Start of Your Main Phase] and [When Digivolving] halves share `opponent_trash_or_gain`.)
    #[test]
    fn opponent_trashes_digimon_no_gain() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &CHAMP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main, firing [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-066"]));
        g.players[0].deck = vec!["T-OD".into()]; // draw fodder
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // opponent trashes their Digimon
        }
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OD"),
            "opponent's Digimon trashed"
        );
        assert_eq!(c.memory, 5, "no memory gained (opponent trashed a Digimon)");
    }

    // Opponent has no Digimon to trash (only an Option) → controller gains 1 memory.
    #[test]
    fn no_digimon_to_trash_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &OPP_OPTION, &CHAMP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main, firing [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-066"]));
        g.players[0].deck = vec!["T-OD".into()];
        g.players[1].hand = vec!["T-OO".into()]; // only an Option → can't trash a Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![])); // can't / declines
        }
        let c = e.committed();
        assert_eq!(c.memory, 6, "gained 1 memory (no Digimon trashed)");
    }

    // X-Antibody trait + the two name reads stay SPLIT: "(X Antibody)" is part of the printed name
    // (§2-3-1-4 covers `ACE` only), so a bare [Syakomon] bracket does not see this card while a
    // "w/[Syakomon] in its name" read still does.
    #[test]
    fn trait_and_name_reads_stay_split() {
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        assert!(
            !crate::test_name_is(&CARD, "シャコモン"),
            "no §2-3-1-4 alias: the exact-name read must NOT match"
        );
        assert!(
            crate::test_name_contains(&CARD, "シャコモン"),
            "the §2-3-1-3 name-contains read still matches"
        );
        assert!(crate::test_name_is(&CARD, "シャコモンX抗体"));
    }

    // box1 [When Digivolving]: digivolving into Syakomon X also offers the opponent trash-or-gain.
    #[test]
    fn when_digivolving_opponent_trashes_digimon_no_gain() {
        static PURPLE2: CardDef = CardDef {
            number: "T-P2",
            name: "Purple2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(2),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &PURPLE2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 1; // digivolve cost 1
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P2"]));
        g.players[0].hand = vec!["BT16-066".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // opponent trashes their Digimon
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OD"),
            "opponent's Digimon trashed"
        );
        assert_eq!(c.memory, 0, "no memory gained (opponent trashed a Digimon)");
    }

    // box2 [Inherited][When Attacking][OPT]: the carrier attacking draws 1 then trashes 1.
    #[test]
    fn inherited_attack_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &CHAMP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-066", "T-CH"])); // Syakomon X buried, attacks
        g.players[0].deck = vec!["T-OD".into()];
        g.players[0].hand = vec!["T-OD".into()]; // a hand card to trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].trash.is_empty(),
            "a hand card was trashed by the inherited ＜Draw 1＞ box"
        );
    }

    // The discriminating branch: the opponent picks a NON-Digimon out of a hand that also holds a
    // Digimon. The effect reads what they NAMED (§3-1-2-2-1 — their hand is not readable), so
    // nothing is trashed and the controller still gains.
    #[test]
    fn a_wrong_type_pick_trashes_nothing_and_still_gains() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &OPP_OPTION, &CHAMP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main, firing [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-066"]));
        g.players[0].deck = vec!["T-OD".into()];
        g.players[1].hand = vec!["T-OO".into(), "T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // the Option, not the Digimon
        }
        let c = e.committed();
        assert!(c.players[1].trash.is_empty(), "nothing was trashed");
        assert_eq!(c.memory, 6, "gained 1 memory (no Digimon trashed)");
    }
}
